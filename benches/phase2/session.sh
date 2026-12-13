set -eu
run() {
  python3 benches/phase2/run.py "$1" "$2" "$3" single:gpu:phase:8:1:FUSE=4 warm:gpu:phase:8:"$4":FUSE=4 pool:gpu:phase:8:"$4":FUSE=4:REUSE=1
}
run 016-pilot 0 12,16,18,20 3
run 016-series 10 20 10
run 016-long 0 20 30
