"""Generate descriptive and paired estimates directly from serial study runs."""

import csv
import math
import statistics as st
import sys
from collections import defaultdict
from pathlib import Path

root = Path("docs/results")


def read(name):
    with (root / (name + ".csv")).open() as f:
        return list(csv.DictReader(f))


def group(name):
    groups = defaultdict(dict)
    for r in read(name):
        if int(r["rep"]) or "pilot" in name or "scan" in name:
            groups[(int(r["n"]), r["variant"], r["build"], r["threads"])][
                int(r["rep"])
            ] = r
    return groups


def med(rows, k, unit=1):
    return st.median(float(r[k]) / unit for r in rows if r[k])


def summarize(name):
    g = group(name)
    ref = {}
    print(
        "| n | case / build / threads | k | prove ms median [min,max] | verify ms | MiB | rows/s | proof B | paired ms saved | ratio | reduction % [interval] | sign p |"
    )
    print("|---|" + "---:|" * 11)
    for (n, v, b, t), d in g.items():
        # Reference is the first scheduled variant in the even block.
        if n not in ref:
            entries = [a for (m, *_), a in g.items() if m == n]
            ref[n] = min(
                entries,
                key=lambda a: (
                    int(a[max(a)]["position"])
                    if max(a) % 2 == 0
                    else -int(a[max(a)]["position"])
                ),
            )
        a = ref[n]
        rows = list(d.values())
        ms = [int(r["prove"]) / 1e6 for r in rows]
        k = len(ms)
        m = st.median(ms)
        pct = sorted(100 * (1 - int(d[i]["prove"]) / int(a[i]["prove"])) for i in d)
        saves = [(int(a[i]["prove"]) - int(d[i]["prove"])) / 1e6 for i in d]
        interval = f" [{pct[1]:.2f},{pct[-2]:.2f}]" if k == 10 else ""
        wins = sum(x > 0 for x in pct)
        p = (
            1
            if not any(pct)
            else min(
                1,
                2 * sum(math.comb(k, i) for i in range(min(wins, k - wins) + 1)) / 2**k,
            )
        )
        print(
            f"| {n} | {v}/{b}/{t} | {k} | {m:.3f} [{min(ms):.3f},{max(ms):.3f}] | {med(rows, 'verify', 1e6):.3f} | {med(rows, 'rss', 2**20):.2f} | {round(n * 1000 / m)} | {med(rows, 'bytes'):g} | {st.median(saves):.3f} | {med(a.values(), 'prove', 1e6) / m:.3f} | {st.median(pct):.2f}{interval} | {p:.4f} |"
        )


def micro(name):
    z = defaultdict(list)
    for r in read(name):
        if int(r["iteration"]) and r["build"] == "native":
            z[(r["op"], int(r["n"]), r["ours"])].append(int(r["ns"]) / int(r["n"]))
    print(
        "| operation | inputs | local ns/input | P3 ns/input | local time / P3 | faster |"
    )
    print("|---|---:|---:|---:|---:|---|")
    for (op, n, ours), x in z.items():
        if ours == "true":
            a, b = st.median(x), st.median(z[op, n, "false"])
            print(
                f"| {op} | {n} | {a:.3f} | {b:.3f} | {a / b:.3f} | {'different hashes' if op == 'tree' else 'local' if a < b else 'P3'} |"
            )


if __name__ == "__main__":
    for name in sys.argv[1:]:
        print("\n###", name, "\n")
        (micro if "micro" in name else summarize)(name)
