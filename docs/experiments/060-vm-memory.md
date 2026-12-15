# 060 · Read/write memory for the VM

**Status:** in progress (Stage 3 implemented, awaiting critic) · **Started:** 2026-12-15 · **Branch:** research/060-vm-memory · **Agents:** Claude Code (design), Codex (implementation)

<!-- Status moves through: in progress → awaiting critic → awaiting Dragan → done (check questions passed YYYY-MM-DD). It can also end as stopped (prior art or stop criterion). -->

Follow [RESEARCH_PROTOCOL.md](../../RESEARCH_PROTOCOL.md). Commit the first four sections before collecting any results.

## Question

Can the VM prove programs that read and write memory, using a sorted memory table and a grand-product permutation argument with challenges from our quartic extension? It must be added as a new proof mode that leaves every existing mode and proof format unchanged. And what does memory cost compared with the memory-free VM?

- **If yes:** the VM gains a small RAM (256 cells) in one experimental mode. Array programs such as sums and swaps become provable, and limitation L7 ("no general-purpose RAM") narrows.
- **If no:** we record the blocker and keep the register-only VM.

This is a learning and engineering experiment. It makes no novelty claim.

## Prior art

Searched on 2026-12-15:
- a web search covering IACR ePrint and arXiv
- project documentation and source for Cairo, RISC Zero, SP1, Miden VM and Plonky3
- the BrainSTARK tutorial
- the local ArkLib clone at deda469, grepped for lookup, LogUp, grand product, multiset and memory checking

Search terms: "continuous read-only memory permutation argument", "memory argument permutation sorted memory transactions", "memory consistency offline memory checking LogUp timestamps", "memory chiplet sorted context address clock", "LogUp lookup p3-lookup", "BrainSTARK memory table permutation argument".

| Source | What it already shows | How our question differs |
|---|---|---|
| Cairo ([ePrint 2021/1063](https://eprint.iacr.org/2021/1063); constraints as given in the [LambdaClass explainer](https://blog.lambdaclass.com/continuous-read-only-memory-constraints-an-implementation-using-lambdaworks/)) | Read-only memory: each address holds one value for the whole run. A sorted copy of the accesses satisfies continuity, (a′−a)(a′−a−1) = 0, and single value, (v′−v)(a′−a−1) = 0. A grand product with challenges z and α proves it is a permutation of the accesses. | We need read/write memory, so each access carries a clock and the sort key is (address, clock). Addresses need not be continuous. |
| BrainSTARK tutorial ([engine](https://aszepieniec.github.io/stark-brainfuck/engine), [attack](https://aszepieniec.github.io/stark-brainfuck/attack)) | A toy VM's memory table (clk, mp, mv) is sorted by pointer, then clock. A new cell starts at 0. Dummy rows make the clock step by exactly 1 within a cell. A running product uses challenges from F_{p³}. The attack page shows a forged run when the clock could jump backwards inside a cell's group. | Our accesses are sparse and at arbitrary addresses, so instead of dummy rows we bound the clock and address steps with bit decompositions. We keep the "new address reads 0" rule, and their attack becomes one of our negative tests. |
| RISC Zero ([proof system in detail, draft](https://dev.risczero.com/proof-system-in-detail.pdf)) | A PLONK-style permutation argument between memory transactions in time order and in address order, inside a randomized AIR proven with DEEP-ALI and FRI. | Same pattern at toy scale. Current RISC Zero releases were not checked. |
| SP1 ([core-machine 3.0.0-rc4 memory AIR](https://docs.rs/crate/sp1-core-machine/3.0.0-rc4/source/src/air/memory.rs); [audit appendix](https://hackmd.io/wztOd455QKWf-K8LXh_Fqw)) | Offline memory checking. Each access records the previous access's timestamp, and a constraint checks that the timestamp increased. Accesses are accumulated through cross-table interactions; SP1's tables are linked by LogUp ([arXiv 2605.25493](https://arxiv.org/pdf/2605.25493)). | We use a sorted table instead of previous-timestamp records, in a single table with no sharding. |
| Miden VM ([memory AIR discussion, PR #404](https://github.com/0xPolygonMiden/miden-vm/pull/404), [user docs](http://docs.miden.xyz/0.13/reference/miden-vm/user_docs/assembly/io_operations/), [miden-air source](https://docs.rs/crate/miden-air/0.23.3/source/src/trace/chiplets/mod.rs)) | A memory chiplet sorted by (context, address, clock). Deltas are split into 16-bit limbs d0 and d1 and range-checked, and d_inv detects changes. Memory is zero-initialized, so a read from a new address returns 0. A chiplet bus links memory to the stack. | One context, 8-bit addresses, and bit columns instead of a range-checker chiplet. The current design page returned 404, so these sources are older. |
| Plonky3 [`p3-lookup`](https://docs.rs/crate/p3-lookup/0.4.0); LogUp ([Haböck, ePrint 2022/1530](https://eprint.iacr.org/2022/1530.pdf)) | LogUp with multiplicities, for local and cross-table lookups. | Our multiset is one-to-one with no multiplicities, so a grand product is simpler (see Plan). |
| ArkLib deda469, local clone | `Lookup.LogUp.relation_iff_exists_logDerivSum_eq` in `ProofSystem/ConstraintSystem/LogUp.lean`. The PLONK copy-constraint grand product in `ProofSystem/Plonk/Fingerprint.lean` (`copyFingerprint_outLanguage`). | Formal treatments of both building blocks exist. We implement in Rust and add no Lean proof. |
| Other designs: [ePrint 2023/1555](https://eprint.iacr.org/2023/1555) (zkVM memory-consistency checks; Permem avoids full sorting), [ePrint 2025/105](https://eprint.iacr.org/2025/105.pdf) (Twist and Shout: one-hot addressing with increments) | Alternatives to sorting. | Not used. A sorted table is the simplest design to state and test. |

**Verdict: equivalent work exists.** Sorted-table memory checking with a grand-product argument is standard (Cairo, BrainSTARK, RISC Zero, Miden). Rule 1 requires a stop and a report to Dragan, which happens at the end of Stage 1. The experiment continues only as the learning and engineering experiment Dragan scoped, with no novelty claim.

## Stop criteria

Committed before any code or result.

- **Stop (soundness):**
  - **Trigger:** the verifier accepts any planned negative test, or the critic shows an accepted false statement. The negative tests are: wrong LOAD value, reordered or forged sorted table, tampered memory value, out-of-range address, and challenges drawn before the trace commitment.
  - **Action:** report it as a soundness bug. Change no claim or README text until it is fixed.
- **Stop (degree):**
  - **Trigger:** the argument cannot be written with constraints of degree ≤ 2 in the existing quotient machinery without changing an existing mode.
  - **Action:** report before building a workaround.
- **Stop (compatibility):**
  - **Trigger:** the proof bytes or tests of any existing mode change.
  - **Action:** fix it before continuing. Baseline proof hashes for ext, extmp, deep and deepmp are recorded at the start of Stage 2, before any code changes.
- **Redirect (cost):**
  - **Trigger:** on a memory-free program at the same trace height, mem mode takes more than 3× the ext mode's proving time or proof size.
  - **Action:** redirect before Stage 4 toward fewer columns, for example a LogUp range check against the clock column or a separate memory segment.
- **Stop (wraparound):**
  - **Trigger:** the ordering argument needs a bound that fails at a supported trace height. Integer steps of at most 2^k, plus the trace height, must stay below p.
  - **Action:** report.

## Plan

### Approach: sorted table and grand product

Each memory access is a tuple (clock, address, value, is_write) and is recorded twice:
- **In time order**, on the CPU rows.
- **In a second table sorted by (address, clock).** In the sorted copy, consistency is local: a read must equal the row just above it if that row has the same address, and must be 0 if the address is new.

A grand-product permutation argument proves that the two lists hold the same tuples.

We chose the grand product over LogUp for three reasons:
1. Each access appears exactly once on each side. LogUp's main advantage, multiplicities, does not apply.
2. The grand product needs one auxiliary column Z in F_{p⁴} (4 base columns). LogUp needs a running sum plus an inverse helper column per side to stay at degree 2, which is 3 extension columns (12 base columns).
3. It is the construction used by Cairo, BrainSTARK and RISC Zero, and ArkLib formalizes it for PLONK. That makes it the easiest to explain and check.

Range checks use bit decomposition, so no second argument is needed.

### Instructions, addresses and initial memory

| Syntax | Effect |
|---|---|
| `LOAD rd, [x]` | rd ← M[x] |
| `STORE [x], rs` | M[x] ← rs |

x is a register (R0–R7) or an immediate (0–255).

- **Size:** memory has A = 256 cells, addresses 0–255, each holding one BabyBear element.
- **Initial state:** every cell starts at 0. Memory is not part of the public statement, so outputs still come from the final registers.
- **Out-of-range addresses:** an address ≥ 256 is an execution error, and the verifier rejects any trace that uses one (address bits, A3).
- **Compatibility:** the other ten instructions are unchanged. The v1, ext, extmp, deep and deepmp modes, `vm prove` and `vm trace` reject programs that contain LOAD or STORE. `vm run` executes them.

### Mode and format

- **Command:** a new `stark4` mode, `stark4 prove|verify mem FILE vm SOURCE STEPS INPUTS OUTPUTS`.
- **Format:** header `STK6`, version 4, transcript kind `vmmem`. Independent Merkle paths as in ext, with no DEEP step.
- **Existing modes:** their code paths, headers, transcripts and bytes stay as they are.

### Trace columns

The legacy VM row (37 + P columns) keeps its meaning, and mem mode appends the columns below. For trace height n, k = max(8, log₂ n).

| Group | Columns | Count |
|---|---|---:|
| CPU memory flags | `load`, `store`, bound to the public program like the other opcode flags | 2 |
| CPU access, masked | `mem_clk` = (load+store)·clock, `mem_addr` = (load+store)·a, `mem_val` = load·result + store·b | 3 |
| Sorted table | `t_clk`, `t_addr`, `t_val`, `t_write`, `t_active`, `t_same`, `t_keep` | 7 |
| Address bits | `t_addr` = Σ 2^i·abit_i | 8 |
| Difference bits | Σ 2^i·dbit_i equals the clock or address step (T2) | k |
| Table access, masked | `a_clk`, `a_addr`, `a_val` = t_active times the plain column | 3 |
| Auxiliary, committed after the challenge | Z ∈ F_{p⁴}, in its own Merkle tree | 4 |

Example: a 6-instruction program at n = 2¹² has 43 columns today. Mem mode adds 35 main columns and 4 auxiliary ones.

Table row i is unrelated to CPU row i; the two only share the trace height. Inactive rows (t_active = 0) come only at the end. They repeat the last active address and value as reads, with the clock rising by 1.

### Constraints

All constraints have degree ≤ 2, and primes denote the next row. LOAD uses `a` as its address operand. Its `result` is written to rd by the existing register transition. STORE uses `a` as its address and `b` as its value.

| Id | Scope | Constraint | Purpose |
|---|---|---|---|
| C1 | All | load and store are boolean, bound to the program, and included in "one opcode" | Decode |
| C2 | All | result − ALU(a, b) − load·result = 0 | Replaces the ALU check. A LOAD result is left free, to be fixed by memory, and a STORE result is 0 |
| C3 | All | mem_clk, mem_addr and mem_val equal their masked definitions | Zero tuple on non-memory rows |
| A1 | All | t_write, t_active, t_same and all bits are boolean | |
| A2 | All | (1 − t_active)·t_write = 0 | Padding rows are reads |
| A3 | All | t_addr − Σ 2^i·abit_i = 0 | Address in [0, 256) |
| A4 | All | a_x − t_active·t_x = 0, for x = clk, addr, val | Masking |
| T1 | Step | t_same·(t_addr′ − t_addr) = 0 | Same flag implies an equal address |
| T2 | Step | Σ 2^i·dbit_i − [t_same·(t_clk′ − t_clk − 1) + (1 − t_same)·(t_addr′ − t_addr − 1)] = 0 | Same address: the clock rises. New address: the address rises |
| T3 | Step | t_keep − t_same·(1 − t_write′) = 0 | Helper for degree 2 |
| T4 | Step | t_keep·(t_val′ − t_val) = 0 | A read of the same address keeps the value |
| T5 | Step | (1 − t_write′ − t_keep)·t_val′ = 0 | A read of a new address returns 0 |
| T6 | Step | (1 − t_active)·t_active′ = 0 | Inactive rows only at the end |
| T7 | Step | Z′·v − Z·u = 0 | Running product |
| B1 | First | (1 − t_write)·t_val = 0 | If the first table row is a read, it returns 0 |
| B2 | First | Z − 1 = 0 | Product starts at 1 |
| B3 | Last | Z·u − v = 0 | The product closes to 1 |

The running-product factors are linear in the main columns. With s = load + store:
- u = s·γ − (mem_clk + α·mem_addr + α²·mem_val + α³·store) + (1 − s)
- v = t_active·γ − (a_clk + α·a_addr + α²·a_val + α³·t_write) + (1 − t_active)

So T7 and B3 stay at degree 2 and fit the existing quotient step, whose residual degree is at most 2(n − 1). Mem mode adds 33 + k constraints.

### Why the ordering cannot wrap around the field

Active rows form one block at the top (T6). Their clocks are CPU clocks, integers in [0, n), and their addresses lie in [0, 256) by A3. A step checked to lie in [0, 2^k) is therefore a real integer increase of the clock or address, because p > 2^k + n + 1.

Without T6, inactive rows could sit between active rows and climb the clock by up to 2^k per row. After about p/2^k ≈ 2^13 rows the clock would wrap around the field, and a read could be placed before the write it depends on. That is the BrainSTARK attack in another form, and the negative tests cover it.

### Fiat–Shamir order

1. Bind the parameters and the statement: program, steps, initial registers and final registers.
2. Commit the main trace (CPU and sorted table) and bind its root.
3. **Only then** draw α and γ ∈ F_{p⁴}, with labels `memory-alpha` and `memory-gamma`.
4. Build Z, commit its LDE and bind the root (`memory`).
5. Draw the composition weights and commit the composition. Draw projection weights over the main columns and Z's four coordinates. Then run FRI and the queries as in ext.

The verifier replays the same order. At every query it checks T7, B2 and B3 from the opened main rows and Z rows at x and ωx.

### Soundness of the added argument

Consider the polynomial

∏(γ − Σ_j t_{i,j}·α^j) − ∏(γ − Σ_j s_{i,j}·α^j)

in α and γ, where t and s are the two lists. It is nonzero whenever the two multisets differ, and its total degree is at most 3n. By the Schwartz–Zippel lemma, a fixed pair of different lists passes with probability at most 3n/p⁴, which is below 2^−100 for n ≤ 2^20. This is an interactive bound. Fiat–Shamir and the rest of the protocol keep their existing status (limitations L2 and L3).

### Implementation and tests (Stages 2–3)

- **crates/vm:**
  - `Load` and `Store` instructions, and parsing of `[x]`
  - interpreter memory with an access log
  - a clear error when a legacy path receives a memory program
  - a new `memory` module for the layout, the sorted-table builder and the constraints
- **crates/core:** a two-phase variant of the experimental pipeline, which commits an auxiliary column after drawing a challenge. Existing functions keep their behavior. At most a few private helpers become `pub(crate)`.
- **CLI:** the `mem` mode.
- **Tests:**
  - **Honest:** array sum, swap through memory, a read of never-written memory, repeated writes, and a memory-free program in mem mode.
  - **Negative:** wrong LOAD value, sorted table reordered with clock order reversed within an address (the BrainSTARK attack), forged table row, tampered memory value, out-of-range address, challenges drawn before the trace commitment, and a flipped proof byte.
  - **Compatibility:** existing tests, plus byte-identical ext, extmp, deep and deepmp proofs against the Stage 2 baseline.
- **Cost note:** prove time, verify time and proof size, ext vs mem, on one memory-free program and one memory program. This is a few runs, not a benchmark suite.

## Results

### Stage 2 · execution and constraints

Stage 1 was approved after the prior-art stop. The repository groups Stages 2 and 3 together. We split at the trace interface. Stage 2 adds execution, the access log, sorted rows, direct grid checks and legacy rejection. Stage 3 owns the two commitments, CLI and cost check.

**Degree correction to the plan.** A quadratic numerator divided by one boundary factor can still have degree 2n−3, above the degree-below-n target. Evaluate T7 on all rows cyclically. Its last edge uses Z(1)=1 (B2), giving B3. Likewise use T5 cyclically and constrain the last keep flag to zero with a linear boundary. The wrap edge gives B1. T3 and T4 remain step-only. All-row quadratic quotients have degree at most n−2 before the existing linear shift, step quotients at most n−1 without a shift. The four coordinates of each extension equality get separate weights. See [memory.rs](../../crates/vm/src/memory.rs). The honest prover aborts on a zero denominator.

**Compatibility fixture.** SHA-256 of the release CLI output on the pre-change commit `3c613a3`, using `examples/programs/fibonacci.asm`, 54 steps, eight zero initial registers and output `89,144,0,144,0,0,0,0`. Stage 2 reproduced each byte and verified the results.

| Mode | SHA-256 |
|---|---|
| ext | `e16c0f285ebc90eb93006b84c587efdb24977fd186475ccc2e7837689fb22a95` |
| extmp | `1216c8159175caea1f6ace6aa4b90ab3e15cdd937d0e032c0d815813646550fa` |
| deep | `869399c37d3a28e309c53b66d55ae2be4e3e110a678b3f441ce3a20bc14cead3` |
| deepmp | `6cd07f93dc97ba7d998560466ac2fd9955f1d3fc2588dff4bb139c598fc19320` |

### Stage 3 · two commitments and cost

The [pipeline](../../crates/core/src/experimental.rs) binds the statement and main root, draws α and γ, then binds the separate four-coordinate product tree before drawing composition weights. The parameters use the combined width. The main tree opens the prefix and the auxiliary tree opens the suffix at exactly the same positions. Both feed the existing quotient and FRI projection. The extra scalar residual count is **38+k**, superseding the logical count in the design. There are four additional opcode checks, three CPU masks, 13+k table bit, address and padding checks, three table masks, seven ordering and value checks including the linear boundary, and eight product coordinates.

```sh
cargo build --release --bin vm --bin stark4
target/release/vm run examples/programs/array_sum.asm
for op in prove verify; do
  target/release/stark4 "$op" mem target/array.bin vm examples/programs/array_sum.asm 28 0,0,0,0,0,0,0,0 0,0,1,6,0,0,0,0
done
cargo test -p stark-vm
cargo test --test memory
cargo run --release --example memory_cost
```

[Grid tests](../../crates/vm/src/memory.rs) exercise wrong reads with recomputed matching products, clock reversal, nonbinary differences, altered rows, invalid addresses and product changes. [Proof tests](../../tests/memory.rs) exercise deterministic encoding, truncation, trailing data, altered roots, public output and mode binding. Independent replay computes the expected product root and checks that substituting the root from challenges drawn too early fails. A grid test checks polynomial identities directly. It does not measure a cheating prover's success probability.

**Measured cost.** [Raw CSV](../results/060-memory.csv) from the [release example](../../examples/memory_cost.rs) on Apple M1 Pro, 16 GiB, Rust 1.98.1, default features and configuration. One warmup then four timed executions per case, alternating the two register-only modes in each pair. Each program has six instructions, 4,002 executed steps and 4,096 padded rows. Times are medians of in-process prove (including encoding) and verify (from bytes), excluding parsing and file I/O.

| Program | Mode | Prove ms | Verify ms | Bytes |
|---|---|---:|---:|---:|
| Register copies | ext | 65.023 | 1.937 | 264,743 |
| Register copies | mem | 107.542 | 2.378 | 322,762 |
| 1,000 stores and 1,000 loads | mem | 107.290 | 2.371 | 322,762 |

For the same register program the ratios of medians are **1.654×** proving time and **1.219×** proof size. Neither meets the 3× redirect criterion. No ext measurement exists for LOAD/STORE because that mode rejects the program. The small sample supports this stop decision only. The near equality between the two mem cases is consistent with fixed-height padding. No throughput or scaling claim follows.

## Critic review

Pending (Stage 4).

## Claims added/changed

Pending (Stage 4).

## Explained for Dragan

**The problem.** Until now the VM only had eight registers. Memory lets a program store a value at an address and read it back later. The proof must show that every read returns the last value written to that address, or 0 if nothing was ever written there.

**Two lists of the same accesses.** Every LOAD or STORE becomes a small record: (clock, address, value, read or write).
- The CPU rows hold these records in time order.
- We add a second copy, sorted by address and then by clock.

In the sorted copy, all accesses to one address sit together in time order. Checking a read then needs only the row directly above it: if it has the same address, the value must match; if the address is new, the value must be 0.

**Example.** Four accesses:

| Clock | Instruction | Record (clk, addr, val, W/R) |
|---|---|---|
| 1 | STORE [5], R1 with R1 = 7 | (1, 5, 7, W) |
| 2 | STORE [2], R2 with R2 = 4 | (2, 2, 4, W) |
| 3 | LOAD R3, [5] | (3, 5, 7, R) |
| 4 | LOAD R4, [2] | (4, 2, 4, R) |

Sorted by (address, clock), the list is (2, 2, 4, W), (4, 2, 4, R), (1, 5, 7, W), (3, 5, 7, R). It passes every local check:
- The read of address 2 comes right after the write of 4 and returns 4. ✓
- The read of address 5 comes right after the write of 7 and returns 7. ✓
- The address rises from 2 to 5, and within each address the clock rises. ✓

**A wrong read fails in one of two ways.** Suppose the prover claims LOAD R3, [5] returned 9.
- If the sorted copy also says 9, the local check fails: 9 is not the 7 written just above it.
- If the sorted copy keeps the honest 7, the two lists no longer contain the same records, and the product check catches the difference.

**The product check.** Each record becomes one number, its fingerprint: clk + α·addr + α²·val + α³·w, with a random α. For each list, we multiply (γ − fingerprint) over all its records, with a random γ. Equal lists give equal products in any order. Different lists give different products, except with tiny probability.

A toy version uses the field with 97 elements, α = 3 and γ = 50:
- The honest fingerprints are 9, 71, 81 and 46.
- Both honest lists give the product 64.
- The list with the wrong read 9 gives 73, so the proof fails.

The real system uses F_{p⁴}, which has about 2^124 elements, so the chance of an accidental match is below 2^−100.

**Why the challenge comes after the commitment.** Suppose the prover knew γ = 50 before fixing the lists. It could keep a perfectly consistent sorted list, make both reads wrong (9 and 20 instead of 7 and 4), and choose the second wrong value so that the time-order product is 64 again. The forgery would pass.

Committing first fixes the lists before γ is drawn. Then only 3 of the 97 possible values of γ (9, 50 and 71) let this forgery through. That is why the transcript draws α and γ only after the trace root is bound.

**Bits instead of comparisons.** A field has no "less than". To show that the clock or address really went up, we write the step size minus 1 in binary, one 0/1 column per bit. A number built from k bits lies in [0, 2^k), so it cannot be a negative number that wrapped around. Addresses get 8 bits, which fixes the range 0–255.

**What this does not show:**
- no zero-knowledge
- no certified security level
- no Fiat–Shamir analysis, which stays open
- only a small memory (256 cells), and only in the new experimental mode

## Check questions

Pending (Stage 4).

## External validation step

Due: Experiments 058 and 059 predate the protocol and drafted none. To be drafted in Stage 4.
