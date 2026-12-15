# Soundness, from first principles

This is a companion to [Experiment 061](../experiments/061-security-transcript.md), written for Dragan. It assumes you know finite fields, interpolation, FFT and low-degree extension, Merkle trees, execution traces and basic FRI folding. It builds the probability, coding theory and algebra that 061 relies on, one concept at a time.

Every concept follows the same pattern:
- **Intuition:** the idea in plain words.
- **Example:** small numbers you can check by hand.
- **Definition:** the precise statement.
- **Notation:** the symbols 061 uses.
- **In our prover:** where the concept shows up in this repository.
- **Misunderstandings:** what people commonly get wrong.

Every numerical example was checked by computer.

**Notation used throughout:**

| Symbol | Meaning |
|---|---|
| p | BabyBear modulus 2013265921, about 2^30.9 |
| F, E | The base field F_p and the quartic extension F_{p⁴}, about 2^123.6 elements |
| n | Trace height (rows), a power of two |
| b, ρ | Blowup and rate ρ = 1/b |
| D | Evaluation domain, \|D\| = b·n points |
| q | Number of FRI queries |
| ε | Soundness error, a probability |
| λ | Bits of security, λ = −log₂ ε |

---

## 1. Completeness and soundness

**Intuition.** A proof system makes two promises:
- **Completeness:** an honest prover with a true statement always convinces the verifier.
- **Soundness:** a cheating prover with a false statement almost never does.

Completeness is easy to test: you run the honest prover. Soundness is about the best possible cheater, and testing the cheaters you thought of cannot establish it.

**Example.** A prover claims that the polynomials f(X) = X² + 1 and g(X) = (X + 1)² are equal over F₉₇. They are not. The verifier picks a random r ∈ F₉₇ and accepts if f(r) = g(r).
- **Where the check passes.** f − g = −2X, so the check passes only at r = 0: probability 1/97.
- **In general.** Two different polynomials of degree ≤ d agree on at most d points, so the check passes with probability at most d/97. For d = 2 that is 2/97 ≈ 2.1%.
- **Repetition.** Three independent repetitions give (2/97)³ ≈ 8.8·10⁻⁶.

**Definition.** A protocol for statements x has:
- **perfect completeness** if every true x with a valid witness is accepted with probability 1;
- **soundness error ε** if, for every false x and every prover strategy P\*, Pr[verifier accepts] ≤ ε.

The probability is over the verifier's random choices only. The cheater may be arbitrarily clever.

**Notation.** ε is the soundness error, and λ = −log₂ ε is the number of bits (section 3).

**In our prover.**
- **Completeness is tested.** Honest proofs verify in every mode.
- **Soundness is not established for any mode.** That is what 061 is about.
- **What 061 found.** Experiment 061 found a cheater (T1) that makes a false Fibonacci statement pass each query of ext with probability about 0.625 at b = 4. So for every analysis, ε ≥ 0.625^q ≈ 2^−21.7 at q = 32.

**Misunderstandings.**
- **"All the tampering tests are rejected, so it is sound."** Those tests show that particular cheats fail. 061's attack is a cheat nobody had tested.
- **"Soundness is about forged proofs of true statements."** Soundness only concerns false statements. Accepting a second proof of a true statement does not break soundness.
- **"ε is the chance that an honest proof fails."** No. That is a completeness error, and ours is zero.

---

## 2. Statistical and computational security

**Intuition.** There are two kinds of protection:
- **Statistical security** holds against a cheater with unlimited computing power. The cheater simply cannot predict the verifier's coins.
- **Computational security** holds only against cheaters with limited computing power. A hash collision exists, but finding one is assumed to take an enormous amount of work.

**Example.**
- **Statistical.** In the interactive protocol, the verifier picks q query positions only after the prover commits. If each query passes with probability 0.75, all q pass with probability 0.75^q, however powerful the prover.
- **Computational.** A Merkle tree with a 256-bit hash is binding only because finding a collision takes about 2^128 work. That is the birthday bound: with k random tries among N outputs, a collision appears with probability about 1 − e^(−k²/(2N)).
  - With a toy 16-bit hash, N = 65,536, and k = 300 tries already collide with probability 1 − e^(−0.687) ≈ 0.50.
  - That is why a 256-bit hash gives "only" 128 bits.

**Fiat–Shamir turns statistical into computational.** In the non-interactive proof the "verifier's coins" are hash outputs, so a cheater can retry offline. Suppose a cheat succeeds with probability 2^−30 per attempt and each attempt costs one BLAKE3 call. At the 85 ns per call measured in 061 Stage 3d, 2^30 attempts take 2^30 × 85 ns ≈ 91 seconds on one core.

**Definition.**
- **Statistical:** ε bounds the success of all provers, with no limit on their computation.
- **Computational (here):** the success of any prover running in time t is at most about t·ε plus the chance of breaking the hash.

**In our prover.**
- **Interactive.** The calculator's "interactive" figure is statistical: one execution with ideal commitments.
- **Non-interactive.** The real proofs use BLAKE3 Fiat–Shamir, so their security is computational. The calculator adds a 128-bit hash-collision term and prints a separate "Fiat–Shamir" figure.
- **Grinding.** No mode uses proof-of-work, which would make each retry more expensive.

**Misunderstandings.**
- **"A 256-bit hash gives 256-bit security."** Collisions cost about 2^128.
- **"30 bits is a one-in-a-billion chance, so it is safe."** Interactively, perhaps. Non-interactively, the cheater retries a billion times on a laptop.
- **"Computational security is weaker, so avoid it."** Every practical STARK is non-interactive, so every one of them relies on it.

---

## 3. What bits of security mean

**Intuition.** λ bits means that the best attack succeeds with probability about 2^−λ per attempt. Equivalently, it needs about 2^λ work to succeed with constant probability. Each extra bit halves the cheater's chance.

**Example.**

| λ | One attempt succeeds with probability | Where it appears in 061 |
|---:|---|---|
| 8.42 | 1 in 342 | Headline lower bound, ext at q = 32, b = 4 |
| 21.71 | 1 in 3.4 million | T1 attack ceiling, same parameters |
| 64 | 1 in 1.8·10¹⁹ | Legacy figure q·log₂ b, which does not hold here |
| 100 | 1 in 1.3·10³⁰ | Target in Stage 3d |

**Definition.** For a soundness error ε, λ = −log₂ ε. If a protocol has several error terms ε₁, …, ε_m (one per bad event), two totals are common:
- **The union bound:** ε ≤ ε₁ + … + ε_m, so λ_sum = −log₂ Σ εᵢ. The calculator calls this *interactive*.
- **The minimum:** λ_min = minᵢ(−log₂ εᵢ). This is the round-by-round convention of section 10, which the calculator calls *Fiat–Shamir*.

When one term dominates, the two agree. With two equal terms the sum loses one bit: 2^−20 + 2^−20 = 2^−19.

**Notation.** "bits" always means −log₂ of an error. soundcalc prints ⌊bits⌋, so 21.70 bits appears as 21.

**In our prover.** Every number that `stark4 security` prints comes with its term, formula, source and basis: published, derived or assumption.

**Misunderstandings.**
- **"Bits from different terms add up."** No. Errors add, so bits behave like a minimum.
- **"The proof has 64 bits of security."** A number means nothing without its model: interactive or Fiat–Shamir, unique decoding or Johnson, proven or conjectured. 061 prints the model next to every number.
- **"More queries always add bits."** Only until another term binds. In the Stage 3d chart the headline and the path bound flatten at about 107.7 bits, where the BabyBear⁴ field terms take over. DEEP-ALI with Johnson flattens earlier, at 84.4 bits.

---

## 4. Reed–Solomon codes

**Intuition.** Take a short message, view it as a low-degree polynomial and evaluate it at many more points. The extra values are redundancy. Changing even one input changes most of the outputs, which is what makes errors detectable.

**Example.** Work in F₁₇ with domain D = {1, 2, 4, 8, 16, 15, 13, 9}, the powers of 2 (2 has order 8 modulo 17). Messages are lines, that is polynomials of degree < 2. The line A(x) = 3 + 5x gives the codeword

    x:     1   2   4   8  16  15  13   9
    A(x):  8  13   6   9  15  10   0  14

Eight numbers encode two (3 and 5). Any two positions determine the line again by interpolation.

**Definition.** RS[F, D, k] = { (f(x))_{x∈D} : f ∈ F[X], deg f < k }. Its length is N = |D|, its dimension k and its rate ρ = k/N.

**Notation.** For a trace column of height n, the code is RS[F, D, n] with |D| = b·n and ρ = 1/b.

**In our prover.** The low-degree extension is exactly Reed–Solomon encoding. The prover interpolates n trace values into a polynomial of degree < n and evaluates it on b·n points. Every committed column is meant to be a codeword. FRI tests whether it is close to one.

**Misunderstandings.**
- **"The message is the coefficients."** Either view works: interpolation is a bijection between n values and n coefficients.
- **"Every table of values is a codeword."** Almost none are. A random word in F^D is far from the code, and that is what lets FRI catch cheating.

---

## 5. Code rate and minimum distance

**Intuition.** Two different polynomials of degree < k can agree on at most k − 1 points. So two different codewords differ in at least N − k + 1 positions: they look different almost everywhere.

**Example.** The line B(x) = 1 + x gives

    x:     1   2   4   8  16  15  13   9
    A(x):  8  13   6   9  15  10   0  14
    B(x):  2   3   5   9   0  16  14  10

A and B agree only at x = 8. They differ in 7 = N − k + 1 of the 8 positions.

**Definition.**
- **Minimum distance:** d_min = min over distinct codewords of the number of positions where they differ.
- **For Reed–Solomon codes:** d_min = N − k + 1, the best possible (the Singleton bound).
- **Relative distance:** d_min/N ≈ 1 − ρ.

**Notation.** Δ(u, v) is the fraction of positions where u and v differ. Δ(u, code) is the smallest such fraction over all codewords.

**In our prover.**
- **Distance.** At b = 4, two different trace polynomials differ on at least 3/4 of D. A few random queries therefore find a mismatch quickly.
- **Cost.** A larger blowup buys distance with prover time: Stage 3d measured 17, 33, 67, 132 and 265 ms at b = 4, 8, 16, 32 and 64 for Fibonacci with 4,096 rows.

**Misunderstandings.**
- **"Distance is a numeric difference."** It is a count of positions (Hamming distance). The values 9 and 10 are as different as 9 and 0.
- **"Rate 1/4 means 25% overhead."** It means 4× the data: rate is information over length.

---

## 6. Unique decoding

**Intuition.** Draw a ball around every codeword. If the radius is less than half the minimum distance, the balls cannot overlap. A word inside a ball then has exactly one nearest codeword.

    unique decoding:   ( A )      ( B )      balls of radius < d_min/2 never touch
    list decoding:     (  A  (  B  )  )      larger balls overlap, so a word can be near both

**Example.** Continue with N = 8 and k = 2, so d_min = 7. Up to 3 errors, fewer than 7/2, are uniquely correctable.
- Take A's codeword and change 3 positions.
- Checking all 289 lines over F₁₇ by computer: the nearest is A, at distance 3. The next nearest is at distance 5.

**Definition.** The unique-decoding radius is δ_U = (1 − ρ)/2, in relative terms (up to rounding). If Δ(u, code) < δ_U, exactly one codeword lies within that distance.

**Notation.** δ_U. A word is *δ-far* if Δ(u, code) > δ, and *δ-close* otherwise.

**In our prover.**
- **The headline analysis works in unique decoding.** At b = 4, δ_U = 3/8.
- **The elementary bound uses δ = (1 − κ)/3 ≈ 1/6.** That is well inside δ_U, so every committed column that FRI accepts has a unique "intended" polynomial.
- **Field terms.** BCHKS25 Cor. 1.4 bounds the folding and batching errors: at most δ·|D| + 1 bad challenges out of |F|.

**Misunderstandings.**
- **"The verifier decodes."** It never does. Decoding happens inside the soundness proof, which reasons about "the polynomial this word is close to".
- **"Unique decoding is an algorithm."** Here it is a radius, a property of the code. No decoder ever runs.

---

## 7. List decoding

**Intuition.** Beyond δ_U the balls overlap, so a word can be close to several codewords. For radii that are not too large, the number of nearby codewords stays small: a short *list*. Analyses that allow larger radii must then handle every codeword on the list.

**Example.** Build a word w from A on the first four points and B on the last four:

    x:     1   2   4   8  16  15  13   9
    w:     8  13   6   9   0  16  14  10      (A on the left, B on the right)

- **Distances.** Since A(8) = B(8), w is at distance 3 from B and 4 from A.
- **Within radius 3** (unique decoding) only B is close.
- **Within radius 4** (relative 1/2) both A and B are: a list of size 2.

The search over all 289 lines confirms that no other line is within distance 4.

**Definition.** A code is (δ, L)-list-decodable if every ball of relative radius δ contains at most L codewords.

**Notation.** L, the list size. soundcalc writes L = 1/(2η√ρ) for its Johnson regime (section 8).

**In our prover.**
- **Where list sizes appear.** Johnson-regime analyses multiply some error terms by L. In soundcalc's DEEP-ALI terms, the ALI term is L·C/|F| and the DEEP term is L·(…)/|F|.
- **Where 061 uses them.** The calculator uses list decoding only for the DEEP-ALI projection. In section 8 you will see why it cannot help the implemented protocols.

**Misunderstandings.**
- **"List decoding means the verifier gets a list."** No. The list exists only in the proof.
- **"A larger radius is free."** A larger radius improves the query term, but every list-dependent term grows by L.

---

## 8. The Johnson radius

**Intuition.** For any code with a given minimum distance there is a radius up to which lists stay small, whatever the code: the Johnson radius J = 1 − √ρ. Beyond it, no general guarantee exists.

**Example.**
- **In the toy code.** ρ = 2/8 = 1/4, so J = 1 − 1/2 = 1/2, which is 4 of 8 positions. Section 7's word sits exactly at J and has a list of 2.
- **At our rate.** ρ = 1/4 as well. Unique decoding allows δ up to 3/8 and Johnson up to 1/2.

  | Regime | δ | Query error (1 − δ)³² | Bits |
  |---|---:|---|---:|
  | Unique decoding | 0.375 | 0.625³² | 21.70 |
  | Johnson with soundcalc's gap η = ρ/20 | 0.4875 | 0.5125³² | 30.86 |
  | Johnson limit | 0.5 | 0.5³² | 32 |

**Definition.** J(ρ) = 1 − √ρ. For δ = J − η, the list size is O(1/(η√ρ)), and correlated agreement holds with error O(|D|/η⁵)/|F| (BCHKS25 Thm 4.2).

**Notation.** η is the gap below J. soundcalc fixes η = max(ρ/20, √ρ/100); `p3-security` searches over the multiplicity m instead. This is one reason their numbers differ (061 Stage 3c).

**In our prover.**
- **It does not help the implemented protocols.** The elementary bound's best δ ≈ 1/6 lies deep inside unique decoding. The bottleneck is the AIR check (T1), not FRI's radius.
- **It helps DEEP-ALI.** At q = 32 the query term rises from 21.7 to 30.9 bits.
- **It costs field bits.** Johnson batching with BabyBear⁴ caps the DEEP-ALI projection at 76 to 85 bits (H4).

**Misunderstandings.**
- **"Up to capacity (1 − ρ) is safe too."** That was a conjecture. Its stated form was disproved in 2025 (DG25 and CS25 in 061's citations).
- **"Johnson always gives more bits."** Not when field terms bind: Johnson's batching term is much weaker.

---

## 9. Polynomial proximity

**Intuition.** FRI never proves "this word is a polynomial". It proves "this word is close to a polynomial": a word with a few corrupted positions passes most queries. Soundness proofs must handle the difference. Proximity gaps say that a random combination of words is either far from the code for almost every choice of coefficients, or close for all of them, in which case the words share a common agreement set.

**Example.**
- **Few corruptions survive.** Corrupt 1 of 8 positions of a codeword. One query catches it with probability 1/8, and 32 queries all miss with probability (7/8)³² ≈ 0.014.
- **The proximity gap.** Consider the line u₀ + z·u₁ over a field of size |F|. In unique decoding, if more than δ|D| + 1 values of z make it δ-close, then u₀ and u₁ are δ-close on one common set (BCHKS25 Cor. 1.4).
  - At |D| = 2¹⁴ and δ = 3/8 that is 6,145 values out of p⁴ ≈ 2^123.6, which is where the 111-bit batching term comes from.
  - Over BabyBear alone (2^30.9) the same count leaves only 18.3 bits. That is H3.

**Definition.**
- **δ-close:** Δ(u, code) ≤ δ.
- **Correlated agreement:** for words u₀, …, u_w there is a set S with |S| ≥ (1 − δ)|D| on which every uⱼ agrees with a codeword.

**Notation.** S is the common agreement set. κ = (2n − 1)/|D| is the largest fraction of D on which a false AIR identity can agree with the committed composition (061 degree lemma).

**In our prover.** This is the heart of the elementary bound.
- **The quartic case.** FRI's input is C + Σγⱼ Tⱼ with random γⱼ. If it is close, correlated agreement gives one S where the composition and every trace column equal their decoded polynomials.
- **A query at x passes only if** x ∉ S, or ωx ∉ S, or x lies in the at most κ|D| points where a false identity happens to hold. That has probability at most 2δ + κ.
- **Balancing.** Balancing this against FRI's 1 − δ gives (2 + κ)/3 ≈ 0.833 per query at b = 4: 8.42 bits at q = 32.

**Misunderstandings.**
- **"FRI passed, so the trace is a polynomial."** Only close to one.
- **"Close to a polynomial means the AIR holds."** No. Proximity says nothing about the constraints. A word can be close to a polynomial that violates the AIR, and checking that is the job of ALI and DEEP-ALI.

---

## 10. Round-by-round soundness

**Intuition.** A STARK has several rounds of challenges: batching weights, fold challenges β, query positions. With Fiat–Shamir the cheater can re-roll the challenge of any round by changing an earlier message and rehashing. So the cheater attacks the weakest round. Round-by-round soundness formalizes this: from a "doomed" state (a false statement not yet rescued), each round i has only a small chance εᵢ of reaching a non-doomed state.

**Example.** Two rounds, with ε₁ = 2^−40 (batching) and ε₂ = 2^−20 (queries).
- **Interactive:** the cheater gets one try, with success ≤ 2^−40 + 2^−20 ≈ 2^−20.
- **Fiat–Shamir:** the cheater re-rolls round 2 by rehashing. About 2^20 hash calls (0.1 s at 85 ns) succeed, so the security is about 20 bits. That is the weakest round, not a combination of the two.

**Definition** (Canetti et al., ePrint 2019/1261). A protocol has round-by-round error (ε₁, …, ε_r) if some state function makes every false statement's initial state doomed, every rejecting final state doomed, and each round leave a doomed state only with probability ≤ εᵢ. A Fiat–Shamir adversary making t hash calls then succeeds with probability at most about t·maxᵢ εᵢ (plus the hash term).

**Notation.** The calculator's "Fiat–Shamir" figure is minᵢ(−log₂ εᵢ), soundcalc's convention.

**In our prover.**
- **Both figures are printed.** `stark4 security` prints the interactive (sum) and Fiat–Shamir (minimum) figures.
- **The Fiat–Shamir figure is conditional.** It assumes round-by-round soundness, which no one has proven for these modes.
- **The transcript audit is evidence, not a proof.** 061 Stage 2 checked that every message is hashed before the challenges that depend on it. That is necessary for round-by-round soundness but does not prove it.

**Misunderstandings.**
- **"Interactive 100 bits means 100 bits after Fiat–Shamir."** Only for round-by-round sound protocols. Weak Fiat–Shamir bugs, where some input is not hashed, break this completely (the "Frozen Heart" attacks).
- **"Grinding is free security."** It adds g bits to one round of the Fiat–Shamir figure and costs the honest prover 2^g hashes: about 90 ms for g = 20 (Stage 3d estimate). It does not change the soundness of one interactive run at all, because no acceptance probability changes.

---

## 11. The role of extension fields

**Intuition.** Random challenges are only useful if the cheater cannot guess them. Each error term has the form (number of bad challenges)/(field size). In a 31-bit field, even a few thousand bad challenges leave fewer than 20 bits. Drawing challenges from a larger field, an extension, fixes this without making the trace bigger.

**Example.**
- **A small extension field.** F₄₉ = F₇[u]/(u² − 3). The squares mod 7 are {0, 1, 2, 4}, so 3 is not a square and u² − 3 is irreducible. Elements are a + bu, and u² = 3. For example, (1 + 2u)(3 + u) = 3 + 7u + 2u² = 3 + 0·u + 6 = 2.
- **Our numbers.** The first fold of v1 over BabyBear, at |D| = 2¹⁴, has (3/8 · 2¹³ + 1)/p ≈ 2^−19.3. With three columns folded together, that is 17.7 bits, whatever the number of queries. The same count over E = F_{p⁴} gives about 111 bits.

**Definition.** E = F_p[u]/(u⁴ − 11) has p⁴ elements. The trace stays in F_p, while challenges (and the FRI layers after batching) live in E.

**Notation.** F_ch is the challenge field: F_p in v1, E in the stark4 modes. k is its degree over F_p.

**In our prover.**
- **v1 draws everything from F_p.** H3: at b = 4 its fold terms together cap it at 16.7 bits at 4,096 rows and 8.7 bits at 2²⁰ rows.
- **stark4 uses E.** H4: BabyBear⁴ caps any estimate at about 102 to 110 bits under unique decoding.
- **Reaching 128 bits needs k = 5.** That is a format change.

**Misunderstandings.**
- **"An extension makes everything 4× bigger."** Only challenges and post-batching values are in E. Trace columns, the LDE and the trace commitments stay in F_p.
- **"BabyBear⁴ has 124 bits, so the proof has 124-bit security."** The field bounds the field terms only. The query term (8.42 bits) is independent of it.

---

## 12. DEEP-FRI versus DEEP-ALI

**Intuition.** DEEP means "domain extension for eliminating pretenders": sample a point z outside the evaluation domain, where the cheater has committed nothing tailored. There are two different uses:
- **DEEP-FRI** uses z to strengthen FRI itself. It tests the input word's consistency at z.
- **DEEP-ALI** uses z to check the AIR. The prover sends T(z), T(ωz) and C(z), and the verifier checks the constraint identity at z. FRI then tests the quotients (T − T(z))/(X − z), (T − T(ωz))/(X − ωz) and (C − C(z))/(X − z). This ties the next-row value T(ωz) to the same polynomial T.

**Example: why our modes fall to T1, and how DEEP-ALI closes it.**

    our modes:  query x ──► open T(x), T(−x)  ──► FRI checks these
                        └─► open T(ωx)        ──► Merkle path only; no low-degree test reads it
                        AIR checked at x only, on in-domain values

    DEEP-ALI:   draw z ∉ D ──► prover sends T(z), T(ωz), C(z) ──► AIR checked at z
                FRI tests (T − T(z))/(X − z), (T − T(ωz))/(X − ωz), (C − C(z))/(X − z)

- **The T1 cheater** stores the true successor row at odd positions of each ωx-orbit. The AIR check passes there, and FRI catches the mismatch only at those odd positions. That is half the queries, so the cheat passes each query with probability 1/2.
- **With DEEP-ALI,** a false identity survives only if z hits one of O(n) roots. soundcalc's DEEP term at n = 4,096 and d = 2 is about 2^−110.

**Definition.** DEEP-ALI: ALI (random linear combination of constraints) plus an out-of-domain evaluation point at which the combined constraint identity is checked, with FRI on the DEEP quotients.

**In our prover.**
- **Our `deep` mode is not DEEP-ALI.** It uses one DEEP point on the FRI input (050 §3), and "no AIR evaluation at z occurs". So T1 affects it too.
- **Adding DEEP-ALI changes the proof format.** Dragan decided to do it in a separate experiment.

**Misunderstandings.**
- **"The deep mode already fixes this."** It does not.
- **"DEEP makes proofs much bigger."** It adds a few extension elements and the quotient openings. The large costs are q and b (Stage 3d).

---

## 13. The limits of security calculators

**Intuition.** A calculator evaluates formulas exactly. If the formulas' premises do not hold for the protocol, the output is a precise-looking wrong answer.

**Example.** Give soundcalc, `p3-security` and `winter-air` the parameters of our ext mode at b = 4 and q = 32. They report 21 bits (unique decoding), 30 to 32 bits (Johnson) and 63 to 64 bits (conjectured). They model DEEP-ALI protocols. T1's attack is predicted to succeed with probability 2^−21.7 against our ext mode, so their Johnson and conjectured figures are false for it. 061's derived lower bound is 8.42 bits.

**What a calculator cannot establish:**
- That the code implements the protocol the formulas describe. T1 is exactly this mismatch.
- That the transcript binds everything. Stage 2 checked this by reading the code and by replay tests.
- Round-by-round soundness, conjectures (capacity, random words) or the hash's collision resistance. These are premises, not outputs.
- That derived bounds are correct. The 061 elementary bound and the 050 path bound are derivations with limited review.

**What 061's calculator does about it:**
- Every term carries a source and a basis: published, derived or assumption.
- Premise checks print "no applicable proven estimate" rather than substitute another bound.
- Numbers from other tools are reproduced or explained term by term (Stage 3c).

**Misunderstandings.**
- **"Two tools disagree, so one is wrong."** Usually they made different, valid choices: integer field bits, a different theorem or a different Johnson multiplicity. Stage 3c explains every difference above 1 bit.
- **"Formal verification would settle it."** The Lean project in `formal/` checks some FRI lemmas in the abstract. It does not model this implementation, the transcript or the AIR check, so it could not have found T1.

---

## Where to go next

- **Run the calculator.** `cargo run --release --bin stark4 -- security ext fib 4096`, then try `--blowup 16 --queries 202`.
- **Read the record.** The record is [061](../experiments/061-security-transcript.md): the attack in H2, the calculator in Stage 3b, and the sweep and chart in Stage 3d.
- **The open question.** Closing the gap between the attack, (1 + ρ)/2 per query, and the best lower bound, 1/2 + ρ (050) or (2 + κ)/3 (061), is open (061, Stage 4). DEEP-ALI makes the question moot for a new format.
