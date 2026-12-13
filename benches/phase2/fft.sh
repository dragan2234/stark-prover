set -eu
ref=gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1
plan=$ref:LOG=20:PLAN=64,128,64,64,32,32,16,16,8,8,1,1,1,1,1,1,1,1,1
python3 benches/phase2/run.py 018-pilot 0 12,16,18,20 ref:$ref bridge:$ref:SMALL=1
python3 benches/phase2/run.py 018-final 30 20 ref:$plan bridge:$plan:SMALL=1
python3 benches/phase2/matrix.py
