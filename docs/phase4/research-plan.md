# Research plan · baseline 26f4956

Legacy Fibonacci and VM use BabyBear, BLAKE3, binary FRI, 4× blowup,
32 independent indices, final size 16 and domain cap 2²². Keep their APIs,
bytes and defaults. Reserve distinct wire identifiers for experimental
extension and DEEP variants. Select the variant externally. Retain CPU
portability and the existing nine packages.

| Study | Question and acceptance test |
|---|---|
|040|Is 11 suitable? Prove irreducibility and compare an independent product oracle.|
|041|Can every random draw be replayed? Pin vectors and distinguish labels and rounds.|
|042|Do both AIRs compose over the extension? Compare coefficients, scalar and batched values.|
|043|Can the verifier link all columns and the sum? Test folds, authenticated samples and separate processes.|
|044|Which errors can we bound? Separate field size, conditional calculations and unresolved hypotheses.|
|045|Can out-of-domain claims improve the test? Specify the reduction before coding and check its identities.|
|046|Can shared paths shrink proofs? Reconstruct the same roots at unchanged indices.|
|047|What does this cost? Pilot first, then paired release processes within memory limits.|

Record negative results. A passing test suite does not provide a soundness proof.
