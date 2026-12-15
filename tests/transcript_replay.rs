#![forbid(unsafe_code)]
//! Experiment 061, Stage 2. Each mode's Fiat–Shamir schedule is replayed from
//! the event list in docs/experiments/061-security-transcript.md. The replay
//! uses its own BLAKE3 framing, not the library's transcript code.
//!
//! A replay is right only if it reproduces the verifier's query indices.
//! The test checks this by authenticating the proof's own openings at the
//! replayed positions. Each fault drops or moves one event, and then the
//! openings must fail to authenticate.
use stark_prover::{
    BabyBear as F, FibonacciTrace, PublicInputs, StarkConfig, StarkProof,
    experimental::{Mode, prove},
    merkle::{Digest, Opening, shared},
    quartic::Air,
    vm::{
        CpuAir, Instruction, Interpreter, MemoryAir, Opcode, Operand, Program, VmInputs, vm_prove,
    },
};

type R<T> = stark_prover::Result<T>;
const P: u32 = 2013265921;

/// state ← BLAKE3(state ‖ tag ‖ LE64(len) ‖ data), starting from 32 zero bytes.
struct Sponge([u8; 32]);
impl Sponge {
    fn new(label: &[u8]) -> Self {
        let mut s = Self([0; 32]);
        s.absorb(0, label);
        s
    }
    fn absorb(&mut self, tag: u8, data: &[u8]) {
        let mut h = blake3::Hasher::new();
        h.update(&self.0);
        h.update(&[tag]);
        h.update(&(data.len() as u64).to_le_bytes());
        h.update(data);
        self.0 = *h.finalize().as_bytes();
    }
    fn word(&mut self, tag: u8) -> u32 {
        self.absorb(tag, &[]);
        u32::from_le_bytes(self.0[..4].try_into().unwrap())
    }
    /// Rejection sampling: uniform in [0, p).
    fn field(&mut self) -> u32 {
        loop {
            let x = self.word(7);
            if x < P {
                return x;
            }
        }
    }
    /// Masking: uniform for power-of-two sizes.
    fn index(&mut self, size: usize) -> usize {
        self.word(8) as usize & (size - 1)
    }
    fn bind(&mut self, label: &[u8], round: usize, data: &[u8]) {
        self.absorb(3, label);
        self.absorb(4, &(round as u64).to_le_bytes());
        self.absorb(5, data);
    }
    /// Four independent limbs of a quartic element.
    fn draw(&mut self, label: &[u8], round: usize) -> [u32; 4] {
        self.bind(label, round, &[]);
        [self.field(), self.field(), self.field(), self.field()]
    }
}

/// One event dropped, shortened or moved.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fault {
    None,
    Parameters,
    Statement,
    Trace,
    /// Memory challenges drawn before the trace root is bound.
    MemoryFirst,
    Memory,
    /// One constraint weight pair fewer.
    Weights,
    Composition,
    /// One projection weight fewer.
    Column,
    Claim,
    /// First folding challenge not drawn.
    Fold,
    /// First layer root not bound.
    Layer,
    Terminal,
    /// Query indices drawn over half the domain.
    Size,
}
const FAULTS: [Fault; 13] = [
    Fault::Parameters,
    Fault::Statement,
    Fault::Trace,
    Fault::MemoryFirst,
    Fault::Memory,
    Fault::Weights,
    Fault::Composition,
    Fault::Column,
    Fault::Claim,
    Fault::Fold,
    Fault::Layer,
    Fault::Terminal,
    Fault::Size,
];

fn le(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|x| x.to_le_bytes()).collect()
}

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> R<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n).ok_or("short proof")?;
        self.0 = b;
        Ok(a)
    }
    fn word(&mut self) -> R<usize> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()) as usize)
    }
    fn digest(&mut self) -> R<Digest> {
        Ok(self.take(32)?.try_into().unwrap())
    }
    fn row(&mut self, width: usize) -> R<Vec<F>> {
        (0..width)
            .map(|_| F::from_bytes(self.take(4)?.try_into().unwrap()).ok_or("noncanonical"))
            .collect()
    }
    fn path(&mut self, size: usize) -> R<Vec<Digest>> {
        (0..size.ilog2()).map(|_| self.digest()).collect()
    }
}

/// The wide-row leaf of the VM modes: BLAKE3 of the row, read as 16 u16 values.
fn digest(row: &[F]) -> [F; 16] {
    let bytes: Vec<u8> = row.iter().flat_map(|x| x.to_bytes()).collect();
    let h = blake3::hash(&bytes);
    let h = h.as_bytes();
    std::array::from_fn(|i| F::new(u16::from_le_bytes([h[2 * i], h[2 * i + 1]]) as u32))
}
fn quad(v: &[F]) -> [F; 4] {
    v.try_into().unwrap()
}

fn positions(indices: &[usize], size: usize) -> Vec<usize> {
    let h = size / 2;
    indices.iter().flat_map(|&i| [i % h, i % h + h]).collect()
}
/// Both folding siblings, then the next row ωx of every query.
fn trace_positions(indices: &[usize], size: usize, blowup: usize) -> Vec<usize> {
    let mut pos = positions(indices, size);
    pos.extend(indices.iter().map(|&i| (i + blowup) % size));
    pos
}

/// Authenticates rows at `pos`, as independent paths or as one shared frontier.
fn openings<const W: usize>(
    r: &mut Reader,
    compact: bool,
    root: Digest,
    size: usize,
    pos: &[usize],
    width: usize,
    leaf: impl Fn(&[F]) -> [F; W],
) -> R<()> {
    if compact {
        let keys = shared::canonical(size, pos)?;
        let leaves = keys
            .iter()
            .map(|_| Ok(leaf(&r.row(width)?)))
            .collect::<R<Vec<_>>>()?;
        let count = r.word()?;
        if count > keys.len() * size.ilog2() as usize {
            return Err("oversized frontier");
        }
        let hashes = (0..count).map(|_| r.digest()).collect::<R<Vec<_>>>()?;
        return shared::verify(root, size, &keys, &leaves, &hashes);
    }
    for &i in pos {
        let row = leaf(&r.row(width)?);
        let path = r.path(size)?;
        Opening { row, path }.verify(root, size, i)?;
    }
    Ok(())
}

/// A quartic-mode proof and the statement the verifier would be given.
struct Quartic<'a> {
    kind: &'static [u8],
    mode: Mode,
    c: StarkConfig,
    n: usize,
    /// Projection width. In mem mode it includes the four product columns.
    width: usize,
    count: usize,
    statement: Vec<u8>,
    proof: &'a [u8],
}
impl Quartic<'_> {
    fn memory(&self) -> bool {
        self.mode == Mode::Mem
    }
    fn deep(&self) -> bool {
        matches!(self.mode, Mode::Deep | Mode::Deepmp)
    }
    fn folds(&self) -> usize {
        let mut d = self.n * self.c.blowup;
        let mut folds = 0;
        loop {
            folds += 1;
            d /= 2;
            if d <= self.c.final_size {
                return folds;
            }
        }
    }
    fn applies(&self, fault: Fault) -> bool {
        match fault {
            Fault::MemoryFirst | Fault::Memory => self.memory(),
            Fault::Claim => self.deep(),
            Fault::Layer => self.folds() > 1,
            _ => true,
        }
    }
}

/// The quartic schedule (ext, extmp, deep, deepmp, mem), event by event.
fn quartic(s: &Quartic, fault: Fault) -> R<()> {
    let (version, prefix): (u8, &[u8]) = match s.mode {
        Mode::Ext => (2, b"STK4"),
        Mode::Extmp => (2, b"STK5"),
        Mode::Deep => (3, b"STK4"),
        Mode::Deepmp => (3, b"STK5"),
        Mode::Mem => (4, b"STK6"),
    };
    let compact = matches!(s.mode, Mode::Extmp | Mode::Deepmp);
    let header = [prefix, &[version], s.kind].concat();
    let mut r = Reader(s.proof.strip_prefix(header.as_slice()).ok_or("header")?);
    let size = s.n * s.c.blowup;
    let c = s.c;

    // Domain separation, then parameters and statement before any challenge.
    let mut t = Sponge::new(b"stark-prover/phase4/quartic");
    t.absorb(1, s.kind);
    t.absorb(2, &[version]);
    let params = [
        c.version,
        c.blowup as u32,
        c.queries as u32,
        c.final_size as u32,
        c.max_domain as u32,
        s.n as u32,
        s.width as u32,
        s.count as u32,
    ];
    if fault != Fault::Parameters {
        t.bind(b"parameters", 0, &le(&params));
    }
    if fault != Fault::Statement {
        t.bind(b"statement", 0, &s.statement);
    }

    // Trace root, then the memory challenges and product root that depend on it.
    let trace = r.digest()?;
    if s.memory() && fault == Fault::MemoryFirst {
        t.draw(b"memory-alpha", 0);
        t.draw(b"memory-gamma", 0);
    }
    if fault != Fault::Trace {
        t.bind(b"trace", 0, &trace);
    }
    let product = if s.memory() {
        if fault != Fault::MemoryFirst {
            t.draw(b"memory-alpha", 0);
            t.draw(b"memory-gamma", 0);
        }
        let root = r.digest()?;
        if fault != Fault::Memory {
            t.bind(b"memory", 0, &root);
        }
        Some(root)
    } else {
        None
    };

    // Constraint weights, composition root, projection weights.
    for i in 0..s.count - usize::from(fault == Fault::Weights) {
        t.draw(b"air", i);
        t.draw(b"shift", i);
    }
    let composition = r.digest()?;
    if fault != Fault::Composition {
        t.bind(b"composition", 0, &composition);
    }
    for i in 0..s.width - usize::from(fault == Fault::Column) {
        t.draw(b"column", i);
    }

    // deep, deepmp: out-of-domain point, bound claim, then the mask.
    if s.deep() {
        while t.draw(b"outside", 0)[1..] == [0; 3] {}
        let claim = r.take(16)?;
        if fault != Fault::Claim {
            t.bind(b"claim", 0, claim);
        }
        t.draw(b"mask", 0);
    }

    // FRI: fold i, then bind layer i unless the next domain is terminal.
    let folds = s.folds();
    let mut layers = vec![];
    for i in 0..folds {
        if !(fault == Fault::Fold && i == 0) {
            t.draw(b"fold", i);
        }
        if i + 1 < folds {
            let root = r.digest()?;
            if !(fault == Fault::Layer && i == 0) {
                t.bind(b"layer", i, &root);
            }
            layers.push(root);
        }
    }
    let terminal = r.take((size >> folds) / c.blowup * 16)?;
    if fault != Fault::Terminal {
        t.bind(b"terminal", 0, terminal);
    }
    let m = if fault == Fault::Size { size / 2 } else { size };
    let indices: Vec<usize> = (0..c.queries)
        .map(|i| {
            t.bind(b"query", i, &(m as u64).to_le_bytes());
            t.index(m)
        })
        .collect();

    // Openings at the replayed positions, in proof order.
    let tp = trace_positions(&indices, size, c.blowup);
    let main = s.width - if s.memory() { 4 } else { 0 };
    if s.kind == b"fib" {
        openings(&mut r, compact, trace, size, &tp, main, |v| [v[0], v[1]])?;
    } else {
        openings(&mut r, compact, trace, size, &tp, main, digest)?;
    }
    if let Some(root) = product {
        openings(&mut r, false, root, size, &tp, 4, quad)?;
    }
    for (k, root) in std::iter::once(composition).chain(layers).enumerate() {
        let len = size >> k;
        openings(
            &mut r,
            compact,
            root,
            len,
            &positions(&indices, len),
            4,
            quad,
        )?;
    }
    if r.0.is_empty() {
        Ok(())
    } else {
        Err("trailing bytes")
    }
}

/// v1 FRI: β₀, then (layer root, β) per layer, terminal, query indices.
fn v1_fri(
    t: &mut Sponge,
    c: StarkConfig,
    size: usize,
    proof: &StarkProof,
    fault: Fault,
) -> Vec<usize> {
    if fault != Fault::Fold {
        t.field();
    }
    for (i, root) in proof.fri.roots.iter().enumerate() {
        if !(fault == Fault::Layer && i == 0) {
            t.absorb(5, root);
        }
        t.field();
    }
    let terminal: Vec<u8> = proof
        .fri
        .terminal
        .iter()
        .flatten()
        .flat_map(|x| x.to_bytes())
        .collect();
    if fault != Fault::Terminal {
        t.absorb(6, &terminal);
    }
    let m = if fault == Fault::Size { size / 2 } else { size };
    (0..c.queries).map(|_| t.index(m)).collect()
}

fn v1_openings(c: StarkConfig, size: usize, proof: &StarkProof, indices: &[usize]) -> R<()> {
    let h = size / 2;
    for (k, &i) in indices.iter().enumerate() {
        let q = &proof.fri.queries[k];
        for side in 0..2 {
            q.trace[side].verify(proof.trace_root, size, i % h + side * h)?;
            q.composition[side].verify(proof.composition_root, size, i % h + side * h)?;
        }
        if let Some(next) = proof.next.get(k) {
            next.verify(proof.trace_root, size, (i + c.blowup) % size)?;
        }
    }
    Ok(())
}

/// v1 Fibonacci: label, settings, statement, trace root, six weight pairs,
/// composition root, then FRI.
fn fibonacci_v1(c: StarkConfig, p: &PublicInputs, proof: &StarkProof, fault: Fault) -> R<()> {
    let size = p.length * c.blowup;
    let mut t = Sponge::new(b"fibonacci-stark");
    let settings = [
        c.version,
        c.blowup as u32,
        c.queries as u32,
        c.final_size as u32,
        c.max_domain as u32,
        p.length as u32,
    ];
    if fault != Fault::Parameters {
        t.absorb(1, &le(&settings));
    }
    let statement: Vec<u8> = p
        .initial
        .iter()
        .chain(&p.final_state)
        .flat_map(|x| x.to_bytes())
        .collect();
    if fault != Fault::Statement {
        t.absorb(2, &statement);
    }
    if fault != Fault::Trace {
        t.absorb(3, &proof.trace_root);
    }
    for _ in 0..2 * (6 - usize::from(fault == Fault::Weights)) {
        t.field();
    }
    if fault != Fault::Composition {
        t.absorb(4, &proof.composition_root);
    }
    let indices = v1_fri(&mut t, c, size, proof, fault);
    v1_openings(c, size, proof, &indices)
}

/// v1 VM: label, settings, program, registers, wide root, constraint and
/// projection weight pairs, projected root, composition root, then FRI.
fn vm_v1(c: StarkConfig, air: &CpuAir, bytes: &[u8], fault: Fault) -> R<()> {
    let mut r = Reader(bytes);
    r.take(8 + 4 + 64)?; // magic, steps, initial and final registers
    let wide = r.digest()?;
    let width = r.word()?;
    let len = r.word()?;
    let inner = StarkProof::from_bytes(r.take(len)?)?;
    let n = <CpuAir as Air<16>>::height(air);
    let size = n * c.blowup;
    let statement = <CpuAir as Air<16>>::statement(air);
    let (code, registers) = statement[4..].split_at(statement.len() - 4 - 64);
    let mut t = Sponge::new(b"stark-prover/vm/v1");
    let settings = [
        c.version,
        c.blowup as u32,
        c.queries as u32,
        c.final_size as u32,
        c.max_domain as u32,
        air.limit,
        n as u32,
        width as u32,
    ];
    if fault != Fault::Parameters {
        t.absorb(1, &le(&settings));
    }
    if fault != Fault::Statement {
        t.absorb(2, code);
        t.absorb(3, registers);
    }
    if fault != Fault::Trace {
        t.absorb(4, &wide);
    }
    let weights = <CpuAir as Air<16>>::count(air) - usize::from(fault == Fault::Weights);
    let columns = width - usize::from(fault == Fault::Column);
    for _ in 0..2 * (weights + columns) {
        t.field();
    }
    t.absorb(9, &inner.trace_root);
    if fault != Fault::Composition {
        t.absorb(10, &inner.composition_root);
    }
    let indices = v1_fri(&mut t, c, size, &inner, fault);
    v1_openings(c, size, &inner, &indices)?;
    // Wide rows at j, j + half and the next row, under the wide root.
    let half = size / 2;
    for &i in &indices {
        for index in [i % half, i % half + half, (i + c.blowup) % size] {
            let row = digest(&r.row(width)?);
            let path = r.path(size)?;
            Opening { row, path }.verify(wide, size, index)?;
        }
    }
    if r.0.is_empty() {
        Ok(())
    } else {
        Err("trailing bytes")
    }
}

/// Independent statement encoding: limit, 13 bytes per instruction, registers.
fn vm_statement(program: &Program, initial: &[F; 8], end: &[F; 8], limit: u32) -> Vec<u8> {
    let mut out = limit.to_le_bytes().to_vec();
    let zero = Operand::Imm(F::ZERO);
    for &ins in program.instructions() {
        use Instruction::*;
        let (op, dst, target, a, b) = match ins {
            Nop => (Opcode::Nop, None, 0, zero, zero),
            Set(d, k) => (Opcode::Set, Some(d), 0, Operand::Imm(k), zero),
            Mov(d, x) => (Opcode::Mov, Some(d), 0, Operand::Reg(x), zero),
            Add(d, x, y) => (Opcode::Add, Some(d), 0, Operand::Reg(x), y),
            Sub(d, x, y) => (Opcode::Sub, Some(d), 0, Operand::Reg(x), y),
            Mul(d, x, y) => (Opcode::Mul, Some(d), 0, Operand::Reg(x), y),
            Jmp(pc) => (Opcode::Jmp, None, pc, zero, zero),
            Jz(x, pc) => (Opcode::Jz, None, pc, Operand::Reg(x), zero),
            Jnz(x, pc) => (Opcode::Jnz, None, pc, Operand::Reg(x), zero),
            Load(d, a) => (Opcode::Load, Some(d), 0, a, zero),
            Store(a, r) => (Opcode::Store, None, 0, a, Operand::Reg(r)),
            Halt => (Opcode::Halt, None, 0, zero, zero),
        };
        // Targets fit a byte: programs hold at most 256 instructions.
        out.extend([
            op as u8,
            dst.map_or(255, |r| r as u8),
            u8::try_from(target).unwrap(),
        ]);
        for operand in [a, b] {
            match operand {
                Operand::Reg(r) => {
                    out.push(0);
                    out.extend((r as u32).to_le_bytes());
                }
                Operand::Imm(x) => {
                    out.push(1);
                    out.extend(x.to_bytes());
                }
            }
        }
    }
    for x in initial.iter().chain(end) {
        out.extend(x.to_bytes());
    }
    out
}

fn run(source: &str, initial: [F; 8]) -> (Program, [F; 8], u32) {
    let program: Program = source.parse().unwrap();
    let end = Interpreter::new(&program, initial, 1000)
        .unwrap()
        .run()
        .unwrap();
    (program, end.registers, end.clock)
}

fn check(s: &Quartic) {
    quartic(s, Fault::None).unwrap_or_else(|e| panic!("{:?}: replay failed: {e}", s.mode));
    for fault in FAULTS {
        if s.applies(fault) {
            assert!(
                quartic(s, fault).is_err(),
                "{:?} {:?} replayed",
                s.mode,
                fault
            );
        }
    }
}

#[test]
fn quartic_fibonacci_replay() {
    let c = StarkConfig::default();
    let p = FibonacciTrace::generate(F::ONE, F::ONE, 256)
        .unwrap()
        .public_inputs();
    let statement: Vec<u8> = p
        .initial
        .iter()
        .chain(&p.final_state)
        .flat_map(|x| x.to_bytes())
        .collect();
    assert_eq!(statement, <PublicInputs as Air<2>>::statement(&p));
    for mode in [Mode::Ext, Mode::Deep, Mode::Extmp, Mode::Deepmp] {
        let (proof, _) = prove(&p, c, mode).unwrap();
        check(&Quartic {
            kind: b"fib",
            mode,
            c,
            n: 256,
            width: 2,
            count: 6,
            statement: statement.clone(),
            proof: &proof,
        });
    }
}

#[test]
fn quartic_vm_replay() {
    let c = StarkConfig::default();
    let initial = [F::ZERO; 8];
    let (program, end, clock) = run(include_str!("../examples/programs/fibonacci.asm"), initial);
    let air = CpuAir {
        program: &program,
        initial,
        final_registers: end,
        limit: clock,
    };
    let statement = vm_statement(&program, &initial, &end, clock);
    assert_eq!(statement, <CpuAir as Air<16>>::statement(&air));
    for mode in [Mode::Ext, Mode::Deep, Mode::Extmp, Mode::Deepmp] {
        let (proof, _) = prove(&air, c, mode).unwrap();
        check(&Quartic {
            kind: b"vm",
            mode,
            c,
            n: <CpuAir as Air<16>>::height(&air),
            width: <CpuAir as Air<16>>::width(&air),
            count: <CpuAir as Air<16>>::count(&air),
            statement: statement.clone(),
            proof: &proof,
        });
    }
}

#[test]
fn quartic_memory_replay() {
    let c = StarkConfig::default();
    let mut initial = [F::ZERO; 8];
    initial[0] = F::new(7);
    initial[1] = F::new(9);
    let (program, end, clock) = run(include_str!("../examples/programs/swap.asm"), initial);
    assert!(program.uses_memory());
    let air = MemoryAir::new(CpuAir {
        program: &program,
        initial,
        final_registers: end,
        limit: clock,
    });
    let statement = vm_statement(&program, &initial, &end, clock);
    assert_eq!(statement, <MemoryAir as Air<16>>::statement(&air));
    let (proof, _) = prove(&air, c, Mode::Mem).unwrap();
    check(&Quartic {
        kind: b"vmmem",
        mode: Mode::Mem,
        c,
        n: <MemoryAir as Air<16>>::height(&air),
        width: <MemoryAir as Air<16>>::width(&air),
        count: <MemoryAir as Air<16>>::count(&air),
        statement,
        proof: &proof,
    });
}

#[test]
fn v1_fibonacci_replay() {
    let c = StarkConfig::default();
    let trace = FibonacciTrace::generate(F::ONE, F::ONE, 256).unwrap();
    let p = trace.public_inputs();
    let proof = stark_prover::prove(&trace, &p, &c).unwrap();
    assert!(!proof.fri.roots.is_empty());
    fibonacci_v1(c, &p, &proof, Fault::None).unwrap();
    for fault in FAULTS {
        if !matches!(
            fault,
            Fault::MemoryFirst | Fault::Memory | Fault::Column | Fault::Claim
        ) {
            assert!(
                fibonacci_v1(c, &p, &proof, fault).is_err(),
                "{fault:?} replayed"
            );
        }
    }
}

#[test]
fn v1_vm_replay() {
    let c = StarkConfig::default();
    let initial = [F::ZERO; 8];
    let (program, end, clock) = run(include_str!("../examples/programs/fibonacci.asm"), initial);
    let inputs = VmInputs {
        initial,
        final_registers: end,
        steps: clock,
    };
    let air = CpuAir {
        program: &program,
        initial,
        final_registers: end,
        limit: clock,
    };
    let bytes = vm_prove(&program, &inputs, &c).unwrap().to_bytes();
    vm_v1(c, &air, &bytes, Fault::None).unwrap();
    for fault in FAULTS {
        if !matches!(fault, Fault::MemoryFirst | Fault::Memory | Fault::Claim) {
            assert!(vm_v1(c, &air, &bytes, fault).is_err(), "{fault:?} replayed");
        }
    }
}

/// The three labels, three kinds and three quartic versions give distinct
/// starting states, so no two schedules share a prefix.
#[test]
fn domain_separation() {
    let mut starts = vec![
        Sponge::new(b"fibonacci-stark").0,
        Sponge::new(b"stark-prover/vm/v1").0,
    ];
    for kind in [b"fib".as_slice(), b"vm", b"vmmem"] {
        for version in [2u8, 3, 4] {
            let mut t = Sponge::new(b"stark-prover/phase4/quartic");
            t.absorb(1, kind);
            t.absorb(2, &[version]);
            starts.push(t.0);
        }
    }
    let count = starts.len();
    starts.sort();
    starts.dedup();
    assert_eq!(starts.len(), count);
}
