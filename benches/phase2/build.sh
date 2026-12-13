set -eu
mkdir -p target
xcrun swiftc -O comparisons/metal/Study.swift -o target/phase-metal
sh benches/build-study.sh phase pool,metal
