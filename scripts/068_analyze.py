#!/usr/bin/env python3
"""Experiment 068: paired changes against the baseline variant.

  068_analyze.py comp FILE        component rows (ns)
  068_analyze.py e2e FILE [rep]   end-to-end rows (prove_ns, commit_ns, rss_bytes), rep 0 by default

For each pair, change = 100 * (candidate / base - 1). Prints the median change
with a 95% bootstrap interval of the median (10,000 resamples, fixed seed), the
baseline median, the candidate P95 and the baseline interquartile range, and
the difference of the median change between pairs where the baseline ran before
the candidate and pairs where it ran after (the order effect).
"""
import csv, random, statistics as st, sys, collections

def pct(x, q):
    x = sorted(x); k = (len(x) - 1) * q; f = int(k); c = min(f + 1, len(x) - 1)
    return x[f] + (x[c] - x[f]) * (k - f)

def boot(x, n=10000):
    rnd = random.Random(68)
    m = sorted(st.median(rnd.choices(x, k=len(x))) for _ in range(n))
    return m[int(0.025 * n)], m[int(0.975 * n)]

mode, path = sys.argv[1], sys.argv[2]
rep = sys.argv[3] if len(sys.argv) > 3 else "0"
rows = list(csv.DictReader(open(path)))
cells = collections.defaultdict(dict)  # (group, metric) -> {(pair, variant): (value, position)}
if mode == "comp":
    for r in rows:
        cells[((r["component"], r["width"], r["rows"]), "ns")][(int(r["pair"]), r["variant"])] = (int(r["ns"]), int(r["position"]))
else:
    for r in rows:
        if r["rep"] != rep:
            continue
        g = (r["kind"], r["n"], r["mode"])
        for k in ("prove_ns", "commit_ns", "encode_ns", "rss_bytes"):
            cells[(g, k)][(int(r["pair"]), r["variant"])] = (int(r[k]), int(r["position"]))
unit = {"ns": 1e6, "prove_ns": 1e6, "commit_ns": 1e6, "encode_ns": 1e6, "rss_bytes": 2**20}
label = {"ns": "ms", "prove_ns": "ms", "commit_ns": "ms", "encode_ns": "ms", "rss_bytes": "MiB"}
print("group | metric | variant | base median | cand median | cand P95 | base IQR | median change % [95% CI] | order effect pp | pairs")
for (g, k), d in sorted(cells.items()):
    variants = sorted({v for _, v in d} - {"base"})
    pairs = sorted({p for p, _ in d})
    base = [d[(p, "base")][0] for p in pairs if (p, "base") in d]
    for v in variants:
        ch, first, last = [], [], []
        for p in pairs:
            if (p, "base") in d and (p, v) in d:
                b, c = d[(p, "base")], d[(p, v)]
                x = 100 * (c[0] / b[0] - 1) if b[0] else 0.0
                ch.append(x)
                (first if b[1] < c[1] else last).append(x)
        cand = [d[(p, v)][0] for p in pairs if (p, v) in d]
        lo, hi = boot(ch)
        oe = st.median(first) - st.median(last) if first and last else float("nan")
        u = unit[k]
        print(f"{g} | {k} | {v} | {st.median(base)/u:.2f} {label[k]} | {st.median(cand)/u:.2f} | {pct(cand, .95)/u:.2f} | {(pct(base, .75)-pct(base, .25))/u:.2f} | {st.median(ch):+.2f} [{lo:+.2f}, {hi:+.2f}] | {oe:+.2f} | {len(ch)}")
