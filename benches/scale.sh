set -eu
sh benches/build-study.sh multi parallel
sh benches/build-study.sh pool pool
cargo test --release --features parallel pool_preserves_proof
python3 benches/study.py 010-pilot 0 12,16,18 serial:pool:1 columns:pool:8 stages:pool:8 leaves:pool:8 parents:pool:8 trees:pool:8 air:pool:8 fold:pool:8 all:pool:8 m8pool:pool:8 m256pool:pool:8
set --
for t in 1 2 3 4 5 6 7 8; do set -- "$@" "all:pool:$t" "p3:multi:$t"; done
python3 benches/study.py 010-scan 0 20 serial:pool:1 "$@" m8pool:pool:8 m256pool:pool:8
