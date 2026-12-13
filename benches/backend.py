"""Each block contributes one warm median per operation and DFT."""

from collections import defaultdict
from statistics import median

from analyze import group, read

samples = defaultdict(list)
for r in read("014-micro"):
    if int(r["rep"]) and int(r["iteration"]):
        samples[r["op"], r["variant"], r["ours"], int(r["rep"])].append(
            int(r["ns"]) / 1e6
        )
print(
    "| operation | local ms | P3 standard ms | P3 small ms | small paired saving vs standard [interval] |"
)
print("|---|---:|---:|---:|---:|")


def pair(x, y):
    d = sorted(100 * (1 - b / a) for a, b in zip(x, y, strict=True))
    assert len(d) == 10
    return f"{median(d):.2f}% [{d[1]:.2f}, {d[-2]:.2f}]"


for op in ["fft", "ifft", "lde"]:
    local, standard, small = (
        [median(samples[op, v, o, i]) for i in range(1, 11)]
        for v, o in [("small", "true"), ("standard", "false"), ("small", "false")]
    )
    print(
        f"| {op} | {median(local):.3f} | {median(standard):.3f} | {median(small):.3f} | {pair(standard, small)} |"
    )
g = group("014-paired")
for b, h in [("dft", "1"), ("dftp", "8")]:
    a, c = (g[2**20, v, b, h] for v in ["p3", "p3small"])
    if h == "1":
        assert all(a[i]["digest"] == c[i]["digest"] for i in a)
    print(
        f"\nAt {h} worker(s) the paired reduction for small-batch versus standard proving was "
        + pair([int(a[i]["prove"]) for i in a], [int(c[i]["prove"]) for i in a])
        + "."
    )
