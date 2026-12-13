# Combining AIR quotients

In F₁₇, X²−1 vanishes at 1 and −1. Dividing by X−1 gives X+1,
a linear polynomial. This is the idea behind each AIR relation. Divide
by a polynomial with exactly the required roots. A degree d numerator
loses the number of distinct roots in the divisor.

For n rows with generator w, use Xⁿ−1 for all rows, remove X−w⁻¹
from that divisor for transitions, and use X−wⁱ for boundary i.
Each trace column has degree at most n−1. Fibonacci transitions are
linear, so their quotient is constant. VM transitions are at most
quadratic, giving degree at most n−1. All-row and endpoint quotients
have degree at most n−2. Weight these three budgets by a+bXⁿ⁻¹,
a and a+bX respectively with independent quartic draws per residual.
All products have degree below n. Base operands remain canonical.
The CPU evaluator batches four denominators per point across
1024 points, tabulates Xⁿ−1 for one blowup period and advances Xⁿ⁻¹
geometrically. Direct verification uses ordinary powers and inverses.

After the composition commitment, independently weight every trace
column and add the composition. This defines the scalar FRI input
implicitly at every sampled point. The proof binds the full program,
including dead code, exact T and row count before drawing weights.

## Can you explain this yourself?

1. Why remove the last transition root?
2. Why shift constant quotients?
3. Why can denominators stay in BabyBear?

### Answers

1. There is no wraparound edge.
2. The extra random monomial tests the smaller degree budget.
3. All sampled domain points and divisor roots are base elements.
