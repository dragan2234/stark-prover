set -eu
mkdir -p target
tmp=$(mktemp -d "$PWD/target/phase-proof.XXXXXX")
git archive 94d245f | tar xf - -C "$tmp"
cargo run --locked --release --manifest-path "$tmp/Cargo.toml" --example fibonacci -- --rows 1048576 --save "$tmp/reference.bin"
export P2_SMALL=1 P2_DIRECT=1 P2_REUSE=1 P2_CHUNK=262144 P2_FUSE=4
export P2_LOG=20 P2_PLAN=64,128,64,64,32,32,16,16,8,8,1,1,1,1,1,1,1,1,1
export STARK_METAL_HELPER="$PWD/target/phase-metal"
for STUDY in gpu m8pool; do
    export STUDY
    if [ "$STUDY" = m8pool ]; then unset P2_LOG P2_PLAN; fi
    cargo run --locked --release --features parallel,metal,research --example parallel -- 8 "$tmp/$STUDY.bin"
    cmp "$tmp/reference.bin" "$tmp/$STUDY.bin"
done
echo "Phase 2 primary CPU and GPU encodings match 94d245f."
