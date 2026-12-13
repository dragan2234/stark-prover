set -eu
ref=gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1:SMALL=1
plan=$ref:LOG=20:PLAN=64,128,64,64,32,32,16,16,8,8,1,1,1,1,1,1,1,1,1
python3 benches/phase2/run.py 020-pilot 0 12,16,18,20 ref:$ref tiny:$ref:CHUNK=1024 mid:$ref:CHUNK=32768 large:$ref:CHUNK=262144
python3 benches/phase2/run.py 020-screen 10 20 ref:$plan tiny:$plan:CHUNK=1024 mid:$plan:CHUNK=32768 large:$plan:CHUNK=262144
