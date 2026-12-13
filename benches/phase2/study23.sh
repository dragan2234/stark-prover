set -eu
p=benches/phase2/wide.py
widths=2,4,8,16,32,64,128
python3 "$p" 023-pilot 12,14,16,18,20 "$widths" 0 cpucol gpucol64
python3 "$p" 023-layout 12 2,16,128 10 cpucol cpu cpucolold cpucol64
python3 "$p" 023-pairs 16 2,8,32 10 cpucol gpucol gpucol64
python3 "$p" 023-confirm 16 16,32 30 cpucol gpucol
python3 benches/phase2/wide_stats.py
