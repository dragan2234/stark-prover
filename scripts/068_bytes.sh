#!/bin/sh
# Experiment 068: proof bytes of every quartic mode and v1, as BLAKE3 hashes. Usage: scripts/068_bytes.sh BINDIR
# Run once per variant directory and diff the outputs: they must be identical.
set -e
bin=${1:?binary directory}
tmp=$(mktemp -d)
h() { "$bin/../hash.py" "$1" 2>/dev/null || python3 -c "import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],'rb').read()).hexdigest())" "$1"; }
prog=examples/programs
for mode in ext extmp deep deepmp; do
  "$bin/stark4" prove $mode $tmp/p.bin fib 4096 1 1 269186017 253024456
  echo "fib4096 $mode $(h $tmp/p.bin) $(wc -c < $tmp/p.bin)"
  "$bin/stark4" prove $mode $tmp/p.bin vm $prog/fibonacci.asm 54 0,0,0,0,0,0,0,0 89,144,0,144,0,0,0,0
  echo "vm-fibonacci $mode $(h $tmp/p.bin) $(wc -c < $tmp/p.bin)"
done
"$bin/stark4" prove mem $tmp/m.bin vm $prog/array_sum.asm 28 0,0,0,0,0,0,0,0 0,0,1,6,0,0,0,0
echo "vm-array_sum mem $(h $tmp/m.bin) $(wc -c < $tmp/m.bin)"
"$bin/vm" prove $prog/fibonacci.asm --output $tmp/v1.bin >/dev/null
echo "vm-v1 fibonacci $(h $tmp/v1.bin) $(wc -c < $tmp/v1.bin)"
rm -rf $tmp
