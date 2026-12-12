# Fibonacci STARK v1

The verifier supplies a power-of-two length $n \ge 2$ and two ordered
pairs of BabyBear elements (initial and final). The witness has $n$ rows
$(A,B)$, starts at the initial pair (default $(1,1)$), ends at the final
pair and advances by $(B,A+B)$. The verifier also chooses version 1, a
power-of-two blowup $b \ge 2$, a query count $1 \le q \le 256$, a
power-of-two final evaluation cap $t \ge b$ and a maximum domain size $M$.
Require $N=nb \le M \le 2^{27}$ and $t \le \min(M,1024)$.

## Polynomials

Use $p=2013265921$, $g=31$, $r=g^{(p-1)/N}$ and $\omega=r^b$. Interpolate
each column on $H=(\omega^i)$ in natural order, giving degree at most
$n-1$. Evaluate on $D=(g r^i)$. Since $g^N \ne 1$, the coset misses $H$.
Moving forward one trace step adds $b$ modulo $N$ to the index.

Write $\ell=\omega^{n-1}$. The trace vanishing polynomial is $Z_H=x^n-1$.
Dividing by the last linear factor gives $Z_T=Z_H/(x-\ell)$, which
excludes the last transition. The six quotients in transcript weight order are

| Index | Numerator | Denominator | Degree bound |
| --- | --- | --- | --- |
| 1 | $A(\omega x)-B(x)$ | $Z_T$ | 0 |
| 2 | $B(\omega x)-A(x)-B(x)$ | $Z_T$ | 0 |
| 3 | $A(x)-a_0$ | $x-1$ | $n-2$ |
| 4 | $B(x)-b_0$ | $x-1$ | $n-2$ |
| 5 | $A(x)-a_f$ | $x-\ell$ | $n-2$ |
| 6 | $B(x)-b_f$ | $x-\ell$ | $n-2$ |

Here $(a_0,b_0)$ and $(a_f,b_f)$ are the initial and final public pairs.
For a valid witness each numerator has degree at most $n-1$ and vanishes
at every distinct root of its denominator. For each quotient $Q_i$ of
bound $d_i$, add $(a_i+c_i x^{n-1-d_i})Q_i$ to $C$. Independent random
weights retain the unshifted terms and test the tighter bounds. The resulting
composition has degree at most $n-1$. Compute its evaluations pointwise on $D$.

## Commitments and transcript

Use binary BLAKE3 trees, 32-byte digests. Hash leaves as byte 0, u32 LE
index, then fixed-width canonical u32 LE residues. Hash nodes as byte 1,
left digest, right digest. Paths run bottom up with orientation from index
bits. The verifier fixes depth and width.

Transcript state starts at 32 zero bytes. Each update hashes the old state,
one tag byte, u64 LE payload length and payload with BLAKE3. In order:

* Tag 0 ASCII `fibonacci-stark`, tag 1 `version,b,q,t,M,n` as u32 LE, tag 2
  initial then final residues.
* Tag 3 trace row root (A,B). Draw twelve fields in pairs (a_i,c_i).
* Tag 4 composition root (C). Together these trees are FRI layer zero.
* Draw one beta per round, folding all three coordinates individually.
  Absorb each nonterminal folded row root (A',B',C') with tag 5 before
  drawing again. Absorb terminal coefficient triples in ascending order
  with tag 6, including zero padding to exactly the derived count.
* Draw q indices independently with replacement in [0,N). Each draw updates
  with empty payload (tag 7 for fields, 8 for indices) and reads the first
  u32 LE of the new state. Retry fields until below p. Mask indices by N−1.

## FRI and verification

Always fold once, then until size ≤ t. At size m pair j=i mod (m/2)
with j+m/2. At x=D[j] these are x and −x. For each coordinate P compute
(P(x)+P(−x))/2 + beta (P(x)−P(−x))/(2x). This evaluates E+beta O at
x² where P(x)=E(x²)+x O(x²). Square offset and generator, halve m,
set i=j, and floor-divide the inclusive degree bound by two. After k
rounds reveal floor((n−1)/2^k)+1 coefficients per coordinate via inverse
coset FFT. All three coordinate checks use the same folding challenge.

Reject invalid parameters, version, counts, field encodings, dimensions
or paths. Replay the transcript. For each query authenticate both initial
rows in both trees and the trace at i+b modulo N. Recompute C at i from
the opened values and statement. Authenticate both siblings at every
later nonterminal layer, check the selected row equals the previous fold,
and check the last fold against terminal Horner evaluations at the squared
point. Accept only if every check succeeds.

This educational proximity test has no formal soundness estimate. Small
base-field challenges, possible cancellations, repeated queries and
Fiat–Shamir grinding limit confidence. Hash binding and random-oracle
heuristics are assumptions. Openings leak witness information. No masking,
zero knowledge or production security is claimed.

## Wire format

All integers and field elements occupy four bytes, least significant byte first.
Residues must be less than p. Digests are raw 32-byte strings. In order:

1. Six integers give version, initial tree depth, intermediate root count,
   terminal coefficient triple count, query count and next-opening count.
2. Trace root, composition root, intermediate roots from largest to smallest
   layer, then the coefficient triples as in transcript tag 6.
3. For each query in draw order encode two trace openings, two composition
   openings and a pair of triple openings per intermediate root. Within a
   pair the lower index comes first. An opening consists of the row followed
   by exactly the current tree depth in sibling digests. Reduce depth by one
   per fold. No index or orientation bits are sent.
4. Finally encode one next trace opening per query at the initial depth.
   For n=2 this section is empty because the opposite sibling is the next row.

The decoder caps input at 8 MiB, checks dimensions before allocating and
rejects trailing data. With at most 27 levels and 256 queries even the
largest supported proof fits this cap. The verifier derives dimensions from
its own config and public inputs. They are deliberately external to the file.
The final cap is at least b so the terminal code retains redundancy. If s
evaluations remain, each coordinate supplies exactly s/b coefficients.
