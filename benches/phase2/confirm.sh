set -eu
python3 benches/phase2/run.py 016-confirm 30 20 single:gpu:phase:8:1:FUSE=4 warm:gpu:phase:8:3:FUSE=4 pool:gpu:phase:8:3:FUSE=4:REUSE=1 direct:gpu:phase:8:3:FUSE=4:REUSE=1:DIRECT=1
