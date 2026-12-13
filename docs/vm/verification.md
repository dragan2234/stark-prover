# 036 · Independent verification

Call `vm_verify(&program, &inputs, &proof, &config)` with independently
chosen public values. The verifier checks the exact claim and recomputes
the padded height and [transcript](proving.md). It verifies each coordinate
FRI path, fold and terminal evaluation, checks both wide rows and the shifted
row against the first root and their projections, then evaluates every
quotient at the sampled point and checks the authenticated sum. The initial,
final, halt and clock constraints participate in this sum. Verification
neither constructs a trace nor invokes the interpreter.

For P instructions, T executed steps, q queries and m extended points,
work is O(P + q(P + log² m)) at fixed final size. Each FRI round authenticates
paths of decreasing depth. Proof storage is O(q(P + log² m)). With fixed
blowup, m is O(T).

This is educational research. Random projections, weighted constraints and
sampling give probabilistic checks under Fiat–Shamir and Merkle assumptions.
Base-field challenges, possible repeated queries and small domains limit
confidence. There is no formal soundness estimate, extension field or
zero-knowledge masking. Openings disclose witness information.
