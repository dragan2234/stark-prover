# Four coordinates, one field

Over F₅ the squares are 0,1,4. Adjoin u with u⁴=2. Multiplying
(1+u³)(1+u) gives 3+u+u³ after reduction. To obtain a field we need
the polynomial to be irreducible, since a factorization would give zero divisors.

## Proof before adoption

For p=2013265921, repeated squaring gives 11^((p−1)/2) = p−1 and
11^((p−1)/4) = 1728404513 modulo p. For any root u in an algebraic
closure, uᵖ = λu with λ equal to the second residue. Its square is −1
and its fourth power is 1. Frobenius fixes λ, so the four distinct
conjugates u, λu, −u, −λu must all be roots of any base polynomial
vanishing at u. Thus the monic quartic is minimal. The same argument
works for 2 over F₅. Use the basis (1,u,u²,u³) and four canonical
little-endian residues. Invert by multiplying the three other conjugates
and dividing by the base-field norm. The zero input has no inverse.

## Can you explain this yourself?

1. Why four coordinates?
2. Where does 11 enter multiplication?
3. Why can the norm be inverted in the base field?

### Answers

1. Unique remainders have degree below four.
2. Each term u^(4+i) reduces to 11u^i.
3. Frobenius permutes all four factors, fixing their nonzero product.
