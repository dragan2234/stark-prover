set -eu
base=gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1:LOG=20:PLAN=64,128,64,64,32,32,16,16,8,8,1,1,1,1,1,1,1,1,1:SMALL=1:CHUNK=262144
short=gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1:SMALL=1:CHUNK=262144
python3 benches/phase2/run.py 021-pilot 0 12,16,18,20 ref:$short early:$short:FRI=4096 late:$short:FRI=65536 pack:$short:PACK=1
python3 benches/phase2/run.py 021-isolated 10 20 ref:$base:ROUNDS=1 early:$base:FRI=4096:ROUNDS=1 late:$base:FRI=65536:ROUNDS=1 pack:$base:PACK=1:ROUNDS=1
