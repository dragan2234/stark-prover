# Experiment index

Every numbered study in the repository, in order. Experiments from 060 on follow the [research protocol](../../RESEARCH_PROTOCOL.md) and start from the [template](TEMPLATE.md). Results that appear in public text are registered with their evidence in the [claims register](../claims.md).

## Phase 1 · Protocol and first optimization cycle

| Study | Question or outcome |
|---|---|
| [001 · Montgomery batch inversion](001-batch-inversion.md) | One inversion per 1,024 denominators |
| [002 · Domain exponentiation](002-domain-exponentiation.md) | Reuse periodic values and powers |
| [003 · Iterative in-place FFT](003-in-place-fft.md) | Reuse plans and transform storage |
| [004 · Plonky3 comparison](004-plonky3-comparison.md) | Match the public statement across proof systems |
| [005 · Merkle construction](005-merkle-optimization.md) | Use one-shot hashing and contiguous levels |
| [006 · FRI profiling](006-fri-optimization.md) | Retain geometric folding |
| [007 · Memory-efficient proving](007-memory-efficient-proving.md) | Recompute omitted siblings |
| [008 · Field arithmetic](008-field-arithmetic.md) | Use Barrett reduction on AArch64 |
| [009 · Advanced FFT](009-advanced-fft.md) | Blocking showed no clear full-proof gain |
| [010 · Multicore scaling](010-multicore.md) | Use bounded Rayon pools |
| [011 · ARM SIMD](011-arm-simd.md) | Keep compiler vectorization |
| [012 · Apple Metal](012-metal-gpu.md) | Offload commitments and keep FFTs on CPU |
| [013 · Final comparison](013-final-comparison.md) | Compare ten configurations in fresh blocks |
| [014 · Research opportunities](014-research-opportunities.md) | Measure sensitivity to Plonky3 backend selection |

## Phase 2 · Adaptive commitments and wider AIRs

| Study | Question or outcome |
|---|---|
| [015 · Metal Merkle fusion](015-metal-merkle-fusion.md) | Fuse four leaves |
| [016 · Persistent Metal execution](016-persistent-metal.md) | Direct reads and reusable buffers |
| [017 · Adaptive checkpointing](017-adaptive-checkpointing.md) | Per-tree cut without cache |
| [018 · Small-batch FFT](018-small-batch-fft.md) | Inverse DIF to forward DIT |
| [019 · Backend selection](019-backend-autotuning.md) | Keep external selector experimental |
| [020 · Memory movement](020-memory-movement.md) | Bounded encoding and direct replies |
| [021 · FRI commitments](021-fri-commitments.md) | Keep original threshold |
| [022 · Generic AIR framework](022-generic-air.md) | Separate typed AIR2 |
| [023 · Wide AIR scaling](023-wide-air-scalability.md) | Shape-dependent hybrid use |
| [024 · Competitive benchmarking](024-competitive-benchmarking.md) | Narrow hardware-specific claim |
| [025 · Research transfer](025-research-transfer.md) | Test joint cost policy |

## Phase 3 · Provable register machine

| Study | Implementation or evidence |
|---|---|
| [026 · Architecture](../vm/architecture.md) | Bounded field machine |
| [027 · Interpreter](../../crates/vm/src/interpreter.rs) | [Assembly parser](../../crates/vm/src/program.rs) and deterministic steps |
| [028 · Trace](../../crates/vm/src/trace.rs) | Pre-states and halted padding |
| [029 · CPU AIR](../../crates/vm/src/air.rs) | Direct constraint checks |
| [030 · Program binding](../vm/constraints.md#public-program-binding) | One-hot fetch |
| [031 · Control flow](../vm/constraints.md#control-flow) | Branch decisions and loops |
| [032 · Polynomial AIR](../vm/polynomial-air.md) | [Coefficient oracle](../../crates/vm/src/reference.rs) |
| [033 · Quotients](../../crates/vm/src/polynomial.rs) | Scope-specific division |
| [034 · Composition](../../crates/vm/src/composition.rs) | Random weights and projections |
| [035 · Prover](../vm/proving.md) | Wide commitments and FRI |
| [036 · Verifier](../vm/verification.md) | Authenticated samples |
| [037 · Proof codec and CLI](../vm/examples.md) | Separate processes |
| [038 · Performance](../vm/benchmarks.md) | Matched Fibonacci workloads |

## Phase 4A · Engineering

| Study | Scope |
|---|---|
| [039 · Cargo workspace modularization](039-workspace-modularization.md) | Crate boundaries, proof compatibility and paired regression checks |

## Phase 4 · Experimental protocol research

| Study | Scope |
|---|---|
| [040 · Quartic field](040-extension-fields.md) | Frobenius and norm inversion |
| [041 · Transcript](041-transcript.md) | Framing and canonical sampling |
| [042 · Composition](042-composition.md) | Degree-adjusted extension weights |
| [043 · Extension FRI](043-extension-fri.md) | Mixed trace and composition test |
| [044 · Soundness](044-soundness.md) | Conditional bounds and unresolved assumptions |
| [045 · DEEP preconditioning](045-deep.md) | One off-domain quotient |
| [046 · Multiproofs](046-multiproofs.md) | Canonical authentication frontiers |
| [047 · Final comparison](047-benchmarks.md) | Serial and accelerated measurements |

## Phase 5 · Soundness research and Lean

| Experiment | Focus |
|---|---|
| [048 · Literature](048-proximity-literature.md) | Affine agreement and proximity gaps |
| [049 · Theorem transfer](049-theorem-transfer.md) | Hypotheses and implementation correspondence |
| [050 · Joint proximity](050-joint-proximity.md) | Conditional bounds along correlated paths |
| [051 · Mathematical review](051-independent-review.md) | AI-assisted second derivation |
| [052 · Lean pilot](052-lean-formalization.md) | Ten kernel-checked lemmas |
| [053 · Affine cancellation](053-affine-cancellation.md) | Uniform fibers and exceptional-coordinate counts |
| [054 · Actual-coordinate recovery](054-actual-coordinate.md) | Conditional recovery under affine agreement |
| [055 · Binary FRI](055-fri-folding.md) | Paired domains and single-step recovery |
| [056 · Backward FRI](056-backward-fri-induction.md) | All levels and adaptive tape counts |
| [057 · Single-point recovery](057-deep-recovery.md) | Claim recovery and mask exceptions |
| [058 · Comparative verification](058-comparative-verification.md) | Overlap with ArkLib and other Lean work |
| [059 · ArkLib axiom check](059-arklib-axioms.md) | Kernel axioms of the cited ArkLib results |
| [060 · VM memory](060-vm-memory.md) | Sorted read/write records and a quartic permutation argument |
| [061 · Security estimate](061-security-transcript.md) | Transcript audit, an attack on the in-domain AIR check and a conditional calculator |
| [062 · Canonical trace decoding](062-canonical-trace-decoding.md) | Uniqueness across successful recoveries of fixed trace columns |
| [063 · Projection recovery](063-projection-recovery.md) | Simultaneous agreement on the original accepting set given a good draw |
| [064 · Base-field descent](064-base-field-descent.md) | Interpolation of successfully decoded trace columns over the base field |
| [065 · AIR cancellation and shifted identity](065-air-cancellation-shifted-identity.md) | A fixed AIR exception set for all later qualifying recoveries and a conditional projection theorem |
| [066 · Out-of-domain AIR check](066-ood-air-check.md) | An `ood` mode that checks the AIR at a random point outside the domain, and the 061 attack run against it |
| [067 · Seed the 061 VM control](067-vm-control-seed.md) | A control that was one proof repeated, now 100 distinct transcripts |
| [068 · Merkle profiling](068-merkle-profiling.md) | Merkle steps timed apart from FRI, a one-shot four-limb leaf path and a streaming frontier (claims K1–K4) |
| [069 · Honest `ood` degree bounds](069-deep-ali-formalization.md) | Lean: degree bounds for honest DEEP quotients and the out-of-domain identity (claim F20). The soundness of the one-degree slack stays open (L9) |
