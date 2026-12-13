"""Summarize cross-system timings and paired differences at the primary size."""

from collections import defaultdict
from statistics import median

from analyze import group, med, read

n = 2**20
data = {
    (v, int(t)): d for (size, v, b, t), d in group("013-paired").items() if size == n
}


def compare(key, ref):
    a = data[ref]
    b = data[key]
    savings = sorted(100 * (1 - int(b[i]["prove"]) / int(a[i]["prove"])) for i in a)
    assert len(savings) == 10
    print(
        f"| {ref[0]} {ref[1]}T | {key[0]} {key[1]}T | {med(a.values(), 'prove') / med(b.values(), 'prove'):.3f} | {median(savings):.2f} [{savings[1]:.2f}, {savings[-2]:.2f}] | {sum(x > 0 for x in savings)} |"
    )


print("## Direct paired comparisons\n")
print(
    "| reference | candidate | median time ratio | paired reduction % [97.85% interval] | faster blocks / 10 |"
)
print("|---|---|---:|---:|---:|")
for candidate, ref in [
    (("serial", 1), ("base", 1)),
    (("m8pool", 8), ("serial", 1)),
    (("gpu", 8), ("m8pool", 8)),
    (("gpu", 8), ("original", 1)),
    (("serial", 1), ("p3close", 1)),
    (("serial", 1), ("p3", 1)),
    (("m8pool", 8), ("p3", 8)),
    (("gpu", 8), ("p3", 8)),
]:
    compare(candidate, ref)
print("\n## Warm primitive throughput\n")
print(
    "| operation | input length | 003 | current serial | P3 serial | P3 eight workers |"
)
print("|---|---:|---:|---:|---:|---:|")
g = defaultdict(lambda: defaultdict(list))
for r in read("013-micro"):
    if not int(r["iteration"]):
        continue
    key = (r["op"], int(r["n"]))
    if r["ours"] == "true":
        if r["build"] == "multi":
            continue
        col = r["build"]
    else:
        if r["build"] == "old":
            continue
        col = "p3" + r["threads"]
    g[key][col].append(int(r["ns"]))
for (op, size), d in g.items():
    print(
        f"| {op} | {size} | "
        + " | ".join(
            f"{size * 1e3 / median(d[col]):.3f}"
            for col in ["old", "latest", "p31", "p38"]
        )
        + " |"
    )
