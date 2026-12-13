import csv
import statistics as st
from collections import defaultdict

d = defaultdict(list)
with open("docs/results/012-kernels.csv") as stream:
    for r in csv.DictReader(stream):
        d[(int(r["op"]), r["n"])].append(r)
print(
    "| op | n | CPU ms | cold wall ms | warm wall ms [min,max] | GPU ms | input + output MiB |"
)
print("|---|---:|---:|---:|---:|---:|---:|")
for (op, n), a in d.items():

    def times(key, rows=a):
        return [int(r[key]) / 1e6 for r in rows[1:]]

    wall = times("wall")
    print(
        f"| {['mul', 'fft', 'fold', 'tree'][op]} | {n} | {st.median(times('cpu')):.4f} | {int(a[0]['wall']) / 1e6:.3f} | {st.median(wall):.3f} [{min(wall):.3f},{max(wall):.3f}] | {st.median(times('gpu')):.3f} | {int(a[0]['bytes']) / 2**20:.2f} |"
    )
