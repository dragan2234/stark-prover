set -eu
for v in control mont barrett; do
 f=$v
 if [ "$v" = control ]; then f=""; fi
 cargo test --release --features "$f"
 RUSTFLAGS="-C target-cpu=native" cargo rustc --release --features "$f" --lib -- --emit=asm
 sh benches/build-study.sh "$v" "$f"
done
cases='combined:control:1 mont:mont:1 barrett:barrett:1'
OPS=chain,throughput,inv,fft python3 benches/study.py 008-micro 0 20 $cases
python3 benches/study.py 008-pilot 0 12,16,18,20 $cases
