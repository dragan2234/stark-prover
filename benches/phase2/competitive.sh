set -eu
run() { python3 benches/phase2/run.py "$@"; }
hybrid=gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1:LOG=20:PLAN=64,128,64,64,32,32,16,16,8,8,1,1,1,1,1,1,1,1,1:SMALL=1:CHUNK=262144
cpu=m8pool:phase:8:1:SMALL=1
small=p3small:p3study:8:1
std=p3:p3study:8:1
case "$1" in
pilot)
run 024-pilot 0 12,16,18,20 small:$small std:$std cpu:$cpu dense:all:phase:8:1:SMALL=1 sparse:m256pool:phase:8:1:SMALL=1 hybrid:$hybrid old:original:old:1:1 fft:base:old:1:1 history:gpu:history:8:1 serial:serial:pserial:1:1:SMALL=1 low:m256:pserial:1:1:SMALL=1 winter:winter:winter-bin:1:1
run 024-cpu 10 20 cpu:$cpu dense:all:phase:8:1:SMALL=1 sparse:m256pool:phase:8:1:SMALL=1
;;
esac
case "$1" in
A|B)
run "024-$1" 25 20 small:p3small:p3study:8:3 hybrid:gpu:phase:8:3:FUSE=4:REUSE=1:DIRECT=1:LOG=20:PLAN=64,128,64,64,32,32,16,16,8,8,1,1,1,1,1,1,1,1,1:SMALL=1:CHUNK=262144 cpu:m8pool:phase:8:3:SMALL=1 std:p3:p3study:8:3
;;
controls)
run 024-controls 30 20 old:original:old:1:1 fft:base:old:1:1 history:gpu:history:8:1 serial:serial:pserial:1:1:SMALL=1 low:m256:pserial:1:1:SMALL=1 winter:winter:winter-bin:1:1 hybrid:$hybrid
;;
small)
run 024-sizes 10 12,16,18 small:$small std:$std cpu:$cpu hybrid:gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1:SMALL=1:CHUNK=262144
python3 benches/phase2/wide.py 024-wide 16 8,32 10 gpucol p3wide p3widesmall
;;
esac
