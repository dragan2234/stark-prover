#!/bin/sh
# Experiment 068: build baseline and candidate binaries. Usage: scripts/068_build.sh OUTDIR
# Variants: base (no feature), c (merkle-oneshot), b (merkle-stream), d (both). Serial release builds.
set -e
out=${1:?output directory}
mkdir -p "$out"
for v in base:"" c:merkle-oneshot b:merkle-stream d:merkle-oneshot,merkle-stream; do
  name=${v%%:*}; feats=${v#*:}
  mkdir -p "$out/$name"
  if [ -n "$feats" ]; then f="--features $feats"; else f=""; fi
  cargo build --release --locked --bin stark4 --bin vm --example phase4 --example merkle_profile $f
  for b in stark4 vm; do cp "target/release/$b" "$out/$name/$b"; done
  for e in phase4 merkle_profile; do cp "target/release/examples/$e" "$out/$name/$e"; done
done
