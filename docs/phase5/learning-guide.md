# From arrays to correlated agreement

Read the [Rust map](protocol-model.md) for the source links. The definitions and examples below are **direct derivations**. The gap theorem is labeled separately. All small-field arithmetic is modulo the stated prime.

## 1. Reed–Solomon codes

Think of a short coefficient array expanded into a longer evaluation array. RS(D,K) consists of (P(x)) for x in D with deg P<K. On D=(0,1,2,3) over F₅, P=1+2X produces (1,3,0,2). The honest trace LDE in Rust evaluates a polynomial after interpolation. Exercise 1. What vector does 2+X produce?

## 2. Rate

Rate counts independent symbols per stored symbol. It is K/M for M distinct points. Two coefficients at eight points give 1/4. StarkConfig::blowup=4 makes the same ratio because M=4K. Exercise 2. What is the rate at K=8 and M=64?

## 3. Minimum distance

Ask how few entries must differ between two valid arrays. It is the minimum mismatch count over distinct codewords. A nonzero difference has at most K−1 roots, and a product with K−1 chosen roots attains the limit. At M=4,K=2 the distance is 3. Rust's terminal coefficient count fixes K. Exercise 3. What is the distance at M=8,K=3?

## 4. Relative Hamming distance

Normalize the mismatch count by length. Changing (1,3,0,2) to (1,3,4,2) costs 1/4. This is also the chance a uniform position sees that specific difference. Challenges::query samples indices. Exercise 4. What fraction differs if three of sixteen cells change?

## 5. Unique decoding

A received array is uniquely decodable within e errors when at most one codeword lies in that ball. If 2e is less than the minimum distance, two witnesses would contradict the triangle inequality. At distance 3, one error is safe. The Rust verifier never runs this conceptual decoder. It fixes witnesses in the proof of soundness. Exercise 5. What is the largest guaranteed integer e at distance 8?

## 6. List decoding

Keep every polynomial whose distance is at most d. For constants of length four, (0,0,1,1) at radius 1/2 has both 0 and 1 in its list. A later prover message could favor one candidate. This is why a list result alone cannot select a trace before Weights::draw. Exercise 6. How many constants are within one mismatch of that array?

## 7. Polynomial proximity

Minimize relative distance over all allowed polynomials. The distance of (1,3,4,2) to degree <2 on the first domain is 1/4. The first two positions determine 1+2X and it misses one entry. The Rust FRI loop tests evidence of proximity without reading all cells. Exercise 7. What is the distance to constants of (2,2,2,3)?

## 8. Proximity gaps

In an affine family, let G be the fraction of words at distance ≤d. A gap with error ε means G=1 or G≤ε. Over F₅ the line (0,z,0,0) is entirely within one error of constants, while (0,0,z,z) is that close only at z=0. **Published theorem.** [BCIKS 1.2](literature-map.md) supplies a gap for the affine family in mix. Exercise 8. What is G for the second line?

## 9. Correlated agreement

Require a single set S where every input word equals its own polynomial. Joint distance minimizes the fraction outside such a set. Constants approximating (1,1,1,2) and (3,3,3,4) share three positions. Rust's row commitments bind the columns at each common index. Exercise 9. Move the second error to the first site. How many sites match both original constants?

## 10. Batched FRI

Test one random combination of many arrays, then repeatedly map an even/odd pair A,B to A+βB on squared points. Over F₁₇, f=3+2X+X² takes values 11 and 3 at ±2. The even part is 7 and the odd coefficient is 2, so β=5 gives 0. Rust mix does the initial combination and fold handles each pair. Exercise 10. What does β=3 give?

## 11. Trace width

Width w counts trace columns per row. Inverting w+1 independent mixtures can lose the union of w+1 different error sets. Three eight-entry arrays with one error each can lose three positions. In Rust air.width() counts columns even when the VM leaf is a fixed digest. Exercise 11. How many positions survive if all three errors occur at the same site?

## 12. Limits of extension fields

A field of size Q bounds the chance that one nonzero affine constraint vanishes under independent uniform weights by 1/Q. The query set has a different size. With one bad position among eight, two independent queries miss it with probability (7/8)² even over a huge field. Challenges::draw uses four limbs while query masks an index. Exercise 12. What is the miss probability for three queries?

## Answers

1. (2,3,4,0).
2. 1/8.
3. 8−3+1=6.
4. 3/16.
5. 3, because 2·4=8 would allow ties.
6. Zero. Both best constants have two mismatches.
7. 1/4, attained by 2.
8. 1/5.
9. Two, the middle positions.
10. 7+3·2=13.
11. Seven.
12. 343/512, by independent sampling with replacement.
