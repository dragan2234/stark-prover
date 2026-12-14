# 056 · Backward FRI induction

**Question.** Do the sampled equalities carry agreement back through all folds on the same selected sites, even if a later message depends on earlier draws?

**Result.** Yes in the finite schedule model. [The proof and worked example](../phase5/backward-induction.md) include all 17 new theorem signatures. The deterministic implication uses the complement of explicitly defined scalar events. A separate finite counting proof bounds their union under the external affine agreement premise, with a prefix-dependent strategy.

At M₀=16,384, M_r=16 the folding contribution alone is ≤16,368/Q. Neither the initial trace projection nor the optional quotient is included in this number. The induction makes no assumption of independent queries at successive levels.

**Validation.** In formal/ run `lake build` and `bash verify.sh`. Both passed with 55 declarations after 056. The [schedule](../../formal/Stark/Schedule.lean) and [backward proof](../../formal/Stark/Backward.lean) reuse the original recovery and counting lemmas. No Rust or benchmark changes. The interface still needs the actual AIR argument and outer interactive accounting.
