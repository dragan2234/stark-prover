set -eu
python3 benches/phase2/run.py 024-sustain 0 20 hybrid:gpu:phase:8:30:FUSE=4:REUSE=1:DIRECT=1:LOG=20:PLAN=64,128,64,64,32,32,16,16,8,8,1,1,1,1,1,1,1,1,1:SMALL=1:CHUNK=262144
