#!/usr/bin/env python3
"""Experiment 068: per-stage medians of phase4 CSV files. Usage: 068_summarize.py FILE... [--rep N]"""
import csv, statistics as st, sys, collections
rep = "0"
files = [a for a in sys.argv[1:] if not a.startswith("--")]
if "--rep" in sys.argv:
    rep = sys.argv[sys.argv.index("--rep") + 1]
    files = [f for f in files if f != rep]
rows = [r for f in files for r in csv.DictReader(open(f)) if r["rep"] == rep]
groups = collections.defaultdict(list)
for r in rows:
    groups[(r["kind"], int(r["n"]), r["mode"])].append(r)
ms = lambda r, k: int(r[k]) / 1e6
print("kind n mode | prove | trace_lde composition commit fold encode other | verify bytes rssMiB (medians, ms)")
for (kind, n, mode), rs in sorted(groups.items()):
    med = lambda f: st.median(f(r) for r in rs)
    prove = med(lambda r: ms(r, "prove_ns"))
    parts = {k: med(lambda r, k=k: ms(r, k)) for k in ("trace_lde_ns", "composition_ns", "commit_ns", "fold_ns", "encode_ns")}
    other = med(lambda r: ms(r, "prove_ns") - sum(ms(r, k) for k in parts))
    print(f"{kind} {n} {mode} | {prove:9.1f} | " + " ".join(f"{v:8.1f}" for v in parts.values()) + f" {other:8.1f} | {med(lambda r: ms(r, 'verify_ns')):7.1f} {int(rs[0]['bytes'])} {med(lambda r: int(r['rss_bytes'])/2**20):7.0f}  (n={len(rs)})")
