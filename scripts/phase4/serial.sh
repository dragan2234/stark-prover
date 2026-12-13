#!/bin/sh
set -eu
out=$1
mkdir -p "$out"
cargo build --release --locked --example phase4
measure(){
  dest="$out/047-$1-$2.csv"
  test ! -e "$dest"
  python3 scripts/phase4/run.py "$1" "$2" legacy,ext,extmp,deep "$3" "$4" >"$dest"
}
measure fib 12,16 11 2
measure vm 8,10,12,14,16 11 2
measure fib 18,20 11 1
measure vm 18 11 1
