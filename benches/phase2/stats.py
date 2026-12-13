"""Paired time summary. First position in warmup defines reference."""

from statistics import median as med
import sys, csv, math, collections
from pathlib import Path

root = Path("docs/results/phase2")


def read(name):
    return list(csv.DictReader(open(root / (name + ".csv"))))


def interval(d):
    n = len(d)
    k = max(
        (
            k
            for k in range(n)
            if 40 * sum(math.comb(n, i) for i in range(k + 1)) <= 2**n
        ),
        default=-1,
    )
    return "–" if k < 0 else f"{sorted(d)[k]:.2f}…{sorted(d)[-1 - k]:.2f}"


def summary(names, index=0):
    data = collections.defaultdict(lambda: collections.defaultdict(dict))
    for name in names:
        for r in read(name):
            if int(r["proof"]) != index:
                continue
            data[int(r["n"])][r["label"]][(name, int(r["rep"]))] = r
    print(
        "| log | case | pairs | median | min | max | p95 | saved | % | 95% CI (%) | × | W/L | MiB | verify |"
    )
    print("|---" * 14 + "|")
    for n, cases in data.items():
        base = next(iter(cases.values()))
        for label, rows in cases.items():
            keys = [k for k in rows if k[1] and k in base]
            if not keys:
                continue

            def vals(data, key="prove", scale=1e6):
                return [int(data[k][key]) / scale for k in keys]

            t = vals(rows)
            delta = [a - b for a, b in zip(vals(base), t)]
            d = [100 * x / a for x, a in zip(delta, vals(base))]
            print(
                f"| {n.bit_length() - 1} | {label} | {len(t)} | {med(t):.3f} | {min(t):.3f} | {max(t):.3f} | {sorted(t)[math.ceil(len(t) * 0.95) - 1]:.3f} | {med(delta):.3f} | {med(d):.2f} | {interval(d)} | {med(vals(base)) / med(t):.3f} | {sum(x > 0 for x in d)}/{sum(x < 0 for x in d)} | {med(vals(rows, 'rss', 2**20)):.2f} | {med(vals(rows, 'verify')):.3f} |"
            )


if __name__ == "__main__":
    summary(sys.argv[1:])
