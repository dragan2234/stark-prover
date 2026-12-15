//! Main rows are the legacy CPU prefix followed by the memory columns.
//! Only the product depends on challenges. Its four coordinates are appended last.
use super::{CpuAir, Instruction, Interpreter, Row, polynomial::Scope};
use stark_core::{BabyBear as F, BabyBearExt4 as E, Result};

const LOAD: usize = 0;
const STORE: usize = 1;
const CPU: usize = 2; // masked clock, address, value
const CLOCK: usize = 5;
const ADDR: usize = 6;
const VALUE: usize = 7;
const WRITE: usize = 8;
const ACTIVE: usize = 9;
const SAME: usize = 10;
const KEEP: usize = 11;
const TABLE: usize = 12; // masked clock, address, value
const ADDRESS_BITS: usize = 15;
const DELTA_BITS: usize = ADDRESS_BITS + 8;

pub(super) fn bits(n: usize) -> usize {
    n.ilog2().max(8) as usize
}
fn decompose(out: &mut [F], v: u32) {
    for (i, x) in out.iter_mut().enumerate() {
        *x = F::new((v >> i) & 1);
    }
}
fn compose(bits: &[F]) -> F {
    bits.iter().rev().fold(F::ZERO, |v, &b| v + v + b)
}

pub(super) fn generate(air: &CpuAir, n: usize) -> Result<Vec<Vec<F>>> {
    let mut vm =
        Interpreter::new(air.program, air.initial, air.limit).map_err(|_| "invalid VM limit")?;
    let width = Row::width(air.program);
    let mut rows = Vec::with_capacity(n);
    for _ in 0..n {
        let s = vm.state();
        let next = if s.halted {
            s
        } else {
            vm.step().map_err(|_| "memory execution failed")?
        };
        let mut row = Row::witness(air.program, s, next).pack();
        row.resize(width + DELTA_BITS + bits(n), F::ZERO);
        let m = &mut row[width..];
        let op = air.program.instructions()[s.pc];
        if matches!(op, Instruction::Load(..) | Instruction::Store(..)) {
            let a = vm.accesses().last().unwrap();
            m[if a.write { STORE } else { LOAD }] = F::ONE;
            m[CPU..CPU + 3].copy_from_slice(&[F::new(a.clock), F::new(a.address.into()), a.value]);
        }
        rows.push(row);
    }
    let end = vm.state();
    if !end.halted || end.clock != air.limit || end.registers != air.final_registers {
        return Err("wrong memory execution statement");
    }
    let mut sorted = vm.accesses().to_vec();
    sorted.sort_unstable_by_key(|a| (a.address, a.clock));
    let mut last = (0, 0, F::ZERO);
    for (i, row) in rows.iter_mut().enumerate() {
        let m = &mut row[width..];
        let (clock, address, v) = if let Some(a) = sorted.get(i) {
            m[ACTIVE] = F::ONE;
            m[WRITE] = F::new(a.write as u32);
            (a.clock, u32::from(a.address), a.value)
        } else {
            (last.0 + 1, last.1, last.2)
        };
        last = (clock, address, v);
        m[CLOCK] = F::new(clock);
        m[ADDR] = F::new(address);
        m[VALUE] = v;
        if i < sorted.len() {
            m.copy_within(CLOCK..CLOCK + 3, TABLE);
        }
        decompose(&mut m[ADDRESS_BITS..DELTA_BITS], address);
        if i + 1 < n {
            let (same, keep, delta) = if let Some(next) = sorted.get(i + 1) {
                let diff = u32::from(next.address) - address;
                (
                    diff == 0,
                    diff == 0 && !next.write,
                    if diff == 0 {
                        next.clock - clock - 1
                    } else {
                        diff - 1
                    },
                )
            } else {
                (true, true, 0)
            };
            m[SAME] = F::new(same as u32);
            m[KEEP] = F::new(keep as u32);
            decompose(&mut m[DELTA_BITS..], delta);
        }
    }
    Ok(rows)
}

#[derive(Clone, Copy)]
pub(super) struct Coins {
    pub alpha: E,
    pub gamma: E,
}
impl Coins {
    fn factors(self, m: &[F]) -> (E, E) {
        let a = self.alpha;
        let factor = |on: F, j: usize, w: F| {
            let key = ((a * w + E::from(m[j + 2])) * a + E::from(m[j + 1])) * a + E::from(m[j]);
            E::ONE + (self.gamma - E::ONE) * on - key
        };
        (
            factor(m[LOAD] + m[STORE], CPU, m[STORE]),
            factor(m[ACTIVE], TABLE, m[WRITE]),
        )
    }
    pub(super) fn product(self, rows: &[Vec<F>], width: usize) -> Result<Vec<[F; 4]>> {
        let mut z = E::ONE;
        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(z.0);
            let (u, v) = self.factors(&r[width..]);
            z *= u * v.inverse().ok_or("zero memory denominator")?;
        }
        if z != E::ONE {
            return Err("memory product mismatch");
        }
        Ok(out)
    }
}

pub(super) fn relations(
    air: &CpuAir,
    coins: Coins,
    row: &[F],
    next: &[F],
    mut emit: impl FnMut(Scope, F),
) {
    use Scope::*;
    let width = Row::width(air.program);
    let unpack = |r: &[F]| Row::unpack(&r[..width]);
    let cpu = unpack(row);
    let (m, z) = row[width..].split_at(row.len() - width - 4);
    let (t, zn) = next[width..].split_at(next.len() - width - 4);
    air.identities_with_flags(&cpu, &unpack(next), Some([m[LOAD], m[STORE]]), &mut emit);
    let access = m[LOAD] + m[STORE];
    emit(All, m[CPU] - access * cpu.clock);
    emit(All, m[CPU + 1] - access * cpu.a);
    emit(All, m[CPU + 2] - m[LOAD] * cpu.result - m[STORE] * cpu.b);
    for &b in m[WRITE..=SAME].iter().chain(&m[ADDRESS_BITS..]) {
        emit(All, b * (b - F::ONE));
    }
    emit(All, (F::ONE - m[ACTIVE]) * m[WRITE]);
    emit(All, m[ADDR] - compose(&m[ADDRESS_BITS..DELTA_BITS]));
    for j in 0..3 {
        emit(All, m[TABLE + j] - m[ACTIVE] * m[CLOCK + j]);
    }
    let da = t[ADDR] - m[ADDR];
    emit(Step, m[SAME] * da);
    emit(
        Step,
        compose(&m[DELTA_BITS..])
            - m[SAME] * (t[CLOCK] - m[CLOCK] - F::ONE)
            - (F::ONE - m[SAME]) * (da - F::ONE),
    );
    emit(Step, m[KEEP] - m[SAME] * (F::ONE - t[WRITE]));
    emit(Step, m[KEEP] * (t[VALUE] - m[VALUE]));
    emit(Step, (F::ONE - m[ACTIVE]) * t[ACTIVE]);
    // The wrap edge of T5 checks the first read. A linear boundary fixes
    // KEEP there to zero, avoiding a quadratic single-point quotient.
    emit(Last, m[KEEP]);
    emit(All, (F::ONE - t[WRITE] - m[KEEP]) * t[VALUE]);
    let (u, v) = coins.factors(m);
    let z = E::new(z.try_into().unwrap());
    let zn = E::new(zn.try_into().unwrap());
    // On the wrap edge Z' = Z(1) = 1, so this also closes the product.
    for x in (zn * v - z * u).0 {
        emit(All, x);
    }
    for x in (z - E::ONE).0 {
        emit(First, x);
    }
}

// Evaluate on the subgroup itself, independently of quotient construction.
fn check(air: &CpuAir, coins: Coins, rows: &[Vec<F>], z: &[[F; 4]]) -> Result<()> {
    let n = rows.len();
    let joined = |i: usize| [rows[i].as_slice(), &z[i]].concat();
    let mut row = joined(0);
    for i in 0..n {
        let next = joined((i + 1) % n);
        let mut valid = true;
        relations(air, coins, &row, &next, |scope, v| {
            let applies = match scope {
                Scope::First => i == 0,
                Scope::Last => i + 1 == n,
                Scope::Deadline => i == air.limit as usize,
                Scope::All => true,
                Scope::Step => i + 1 < n,
            };
            valid &= !applies || v == F::ZERO;
        });
        if !valid {
            return Err("memory constraint failed");
        }
        row = next;
    }
    Ok(())
}

impl CpuAir<'_> {
    /// Diagnostic replay only. Caller-selected coins are never used to prove or verify.
    pub fn check_memory(&self, alpha: E, gamma: E) -> Result<()> {
        if !(1..1 << 20).contains(&self.limit) {
            return Err("invalid memory length");
        }
        let rows = generate(self, (self.limit as usize + 1).next_power_of_two())?;
        let coins = Coins { alpha, gamma };
        let z = coins.product(&rows, Row::width(self.program))?;
        check(self, coins, &rows, &z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Error, Program, Trace};
    fn coins() -> Coins {
        Coins {
            alpha: E::new([F::ONE, F::ONE, F::ZERO, F::ZERO]),
            gamma: E::from(F::new(71)),
        }
    }
    #[test]
    fn execution() {
        for (source, steps, result) in [
            (
                include_str!("../../../examples/programs/array_sum.asm"),
                28,
                [0, 0, 1, 6],
            ),
            ("LOAD R0, [255]\nHALT", 2, [0; 4]),
            ("HALT", 1, [0; 4]),
            (
                "SET R1, 4\nSTORE [R1], R1\nSET R1, 5\nSTORE [4], R1\nSET R0, 4\nLOAD R0, [R0]\nHALT",
                7,
                [5, 5, 0, 0],
            ),
        ] {
            let p = source.parse().unwrap();
            let mut expected = [F::ZERO; 8];
            expected[..4].copy_from_slice(&result.map(F::new));
            let air = CpuAir {
                program: &p,
                initial: [F::ZERO; 8],
                final_registers: expected,
                limit: steps,
            };
            air.check_memory(coins().alpha, coins().gamma).unwrap();
        }
    }
    #[test]
    fn atomic_and_legacy() {
        for bad in [
            "STORE [2], 1",
            "STORE R0, R1",
            "LOAD R0, [256]",
            "LOAD R0, [-1]",
        ] {
            assert!(bad.parse::<Program>().is_err());
        }
        for source in [
            "STORE [R1], R0\nHALT",
            "LOAD R1, [R1]\nHALT",
            "STORE [0], R0",
        ] {
            let p = source.parse().unwrap();
            let mut vm = Interpreter::new(&p, [F::new(256); 8], 3).unwrap();
            let before = vm.state();
            assert!(vm.step().is_err());
            assert_eq!(vm.state(), before);
            assert!(vm.accesses().is_empty());
            assert_eq!(
                Trace::generate(&p, [F::ZERO; 8], 3),
                Err(Error::MemoryProgram)
            );
        }
    }
    #[test]
    fn reject_false_rows() {
        let p = "SET R0, 7\nSTORE [5], R0\nLOAD R0, [5]\nHALT"
            .parse()
            .unwrap();
        let mut end = [F::ZERO; 8];
        end[0] = F::new(7);
        let air = CpuAir {
            program: &p,
            initial: [F::ZERO; 8],
            final_registers: end,
            limit: 4,
        };
        let w = Row::width(&p);
        let rows = generate(&air, 8).unwrap();
        let c = coins();
        let mut z = c.product(&rows, w).unwrap();
        check(&air, c, &rows, &z).unwrap();
        for (i, j) in [
            (0, ADDRESS_BITS),
            (0, DELTA_BITS),
            (0, ADDR),
            (0, VALUE),
            (1, TABLE + 2),
            (1, ACTIVE),
            (2, ACTIVE),
            (2, CPU + 2),
            (7, KEEP),
        ] {
            let mut bad = rows.clone();
            bad[i][w + j] += F::new(2);
            assert!(check(&air, c, &bad, &z).is_err());
        }
        // Recompute the product after reversing the two accesses. Permutation
        // alone still holds, but the descending clock and first read cannot pass.
        let mut bad = rows.clone();
        let (a, b) = bad.split_at_mut(1);
        a[0][w + CLOCK..].swap_with_slice(&mut b[0][w + CLOCK..]);
        let reversed = c.product(&bad, w).unwrap();
        assert!(check(&air, c, &bad, &reversed).is_err());
        z[2][1] += F::ONE;
        assert!(check(&air, c, &rows, &z).is_err());
    }
}
