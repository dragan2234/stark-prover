# Radix-two extension FRI

Over F₁₇ let f(X)=3+2X+X². At ±2 the values are 11 and 3.
Their average 7 is the even part at 4. Their difference divided by
4 is 2, the odd part. With challenge 5 the fold at 4 is 7+5·2=0 mod 17.

Write f(X)=A(X²)+XB(X²). A binary fold at y=x² is

    (f(x)+f(−x))/2 + β(f(x)−f(−x))/(2x) = A(y)+βB(y).

The base coset excludes zero and squaring halves its size. β and f values
live in the quartic field. Degree below k becomes below k/2 for even k.
After at least one fold, stop at size ≤ final_size and interpolate all
four limbs by coset IFFT. Only size/blowup quartic coefficients are sent.
The verifier checks Horner evaluations against the last fold.

## Protocol 2

[Transcript](transcript.md) parameters are legacy config version, blowup,
queries, final size, cap, n, width and relation count as LE32. Fibonacci
binds both pairs. VM binds T, decoded code and both register arrays.
Trace commitment precedes all [AIR weights](composition.md). After the
composition root, mix C plus independent quartic multiples of every
trace column. No third initial tree is needed. Authenticate both signs
of trace and composition and the shifted trace. Check C at the sampled
sign. Reconstruct the mixed pair and follow its folds through all layers.
All values after the initial mix are extension elements.

Wire order is ASCII STK4, byte 2, fib or vm, trace and composition roots,
each intermediate root, then terminal coefficients and tree openings.
Roots and siblings are 32 bytes. Rows use canonical little-endian limbs.
Widths and counts derive from the supplied statement and configuration.
Trace order is all sign pairs (lower index first), then successors.
Composition and each intermediate tree use sign pairs. Each row precedes
its path, leaf to root. Refuse trailing bytes or a mismatched protocol.

## Can you explain this yourself?

1. Why can the domain stay in the base field?
2. Why sample mixing weights after commitments?
3. Why send coefficients?

### Answers

1. Base points embed in the extension and retain their orders.
2. The words being batched must be fixed before random projection.
3. The verifier can enforce a small degree budget by limiting their count.
