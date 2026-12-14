# 057 · Single-point quotient recovery

**Result.** For a fixed word, off-domain point and claim, the [Lean development](../phase5/deep-formalization.md) verifies the quotient identities and one-point reconstruction. Given enough passing paths and no mask or fold exception, protocolThree produces a degree-<n polynomial matching those exact starts and taking the claimed value at z.

For independent uniform mask and fold coins, the conditional exceptional fraction is at most (m+(m−M_r))/Q. This covers that suffix of the conversation only. It costs m/Q more than ordinary folding and gives no demonstrated improvement in query error. The argument uses the explicit imageGap premises, without a new logical axiom.

**Checks.** Run `cd formal && lake build && bash verify.sh`. Thirteen new theorems bring the total to 68. [Deep](../../formal/Stark/Deep.lean) handles algebra. [Recovery](../../formal/Stark/Recovery.lean) handles the mask, protocol 3 and product counts. See [056](056-backward-fri-induction.md) for protocol 2. The construction does not repeat off-domain queries at successive layers or prove complete STARK soundness.
