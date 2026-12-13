# 040 · BabyBear quartic field

## Motivation

Expand the challenge space while retaining base-field evaluations.

## Research question

Does u⁴=11 define a field?

## Mathematical background

The [Frobenius orbit proof](../phase4/extension-fields.md) gives degree four.

## Implementation approach

Four canonical limbs, direct reduced products and norm inversion in stark-field.

## Worked example

u³ times u² equals 11u.

## Correctness validation

16 field tests passed including 512 seeded cases with a separate convolution oracle.

## Benchmark methodology

100,000 dependent operations per batch. Discard the first block and take three medians in release.

## Raw results

[Observations](../results/phase4/040.csv). Base and quartic ns per operation were 5.33 / 25.74 multiply, 5.34 / 25.86 square, 73.19 / 437.16 power 65537, 133.78 / 222.56 inverse.

## Interpretation

Norm inversion shares the expensive base inverse. General products require several base products.

## Limitations

Single process and dependent chains. Field size alone gives no protocol bound.

## Reproduction commands

`cargo test -p stark-field --release` and `cargo run --release --example ext_arithmetic`

## Final decision

Adopt the polynomial basis for experimental proofs only.
