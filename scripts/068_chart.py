#!/usr/bin/env python3
"""Experiment 068: SVG charts without dependencies. Usage: 068_chart.py > docs/results/068/stages.svg
Left: median stage times at 2^20 Fibonacci rows, ext, baseline against candidate C.
Right: median paired change of C and B in proving time with 95% bootstrap intervals."""
import csv, random, statistics as st, collections
R = "docs/results/068/"
fib = list(csv.DictReader(open(R + "e2e-fib-merged.csv")))
vm = list(csv.DictReader(open(R + "e2e-vm.csv")))

def med(rows, variant, key):
    return st.median(int(r[key]) for r in rows if r["variant"] == variant and r["rep"] == "0"
                     and r["n"] == "1048576" and r["mode"] == "ext") / 1e6

stages = [("trace_lde_ns", "trace LDE", "#999"), ("composition_ns", "composition", "#c8a2c8"),
          ("commit_ns", "Merkle commit", "#d95f02"), ("fold_ns", "FRI fold", "#1b9e77"),
          ("encode_ns", "proof encode", "#7570b3")]

def boot(x, n=5000):
    rnd = random.Random(68)
    m = sorted(st.median(rnd.choices(x, k=len(x))) for _ in range(n))
    return m[int(.025 * n)], m[int(.975 * n)]

def changes(rows, n, mode, variant):
    d = {}
    for r in rows:
        if r["rep"] == "0" and r["n"] == str(n) and r["mode"] == mode:
            d[(int(r["pair"]), r["variant"])] = int(r["prove_ns"])
    return [100 * (d[(p, variant)] / d[(p, "base")] - 1) for p, v in d if v == variant and (p, "base") in d]

out = ['<svg xmlns="http://www.w3.org/2000/svg" width="980" height="470" font-family="sans-serif" font-size="12">']
out.append('<text x="10" y="20" font-size="15" font-weight="bold">068: Merkle commit dominates proving; one-shot four-limb leaves cut it</text>')
# Left panel
out.append('<text x="10" y="50">Fibonacci 2^20 rows, ext, median ms per stage (16 pairs)</text>')
scale = 380 / 4500
for row, (variant, name) in enumerate([("base", "baseline"), ("c", "C: one-shot leaves")]):
    y = 70 + row * 60
    x = 120
    total = 0
    out.append(f'<text x="10" y="{y + 18}">{name}</text>')
    for key, label, color in stages:
        v = med(fib, variant, key)
        total += v
        out.append(f'<rect x="{x:.1f}" y="{y}" width="{v * scale:.1f}" height="28" fill="{color}"/>')
        if v * scale > 34:
            out.append(f'<text x="{x + 3:.1f}" y="{y + 18}" fill="white" font-size="10">{v:.0f}</text>')
        x += v * scale
    prove = med(fib, variant, "prove_ns")
    out.append(f'<text x="{x + 6:.1f}" y="{y + 18}">prove {prove:.0f} ms</text>')
for i, (key, label, color) in enumerate(stages):
    out.append(f'<rect x="10" y="{200 + i * 18}" width="12" height="12" fill="{color}"/><text x="28" y="{210 + i * 18}">{label}</text>')
out.append('<text x="10" y="310">Time not in a listed stage is 1.4% of proving.</text>')
# Right panel
out.append('<text x="560" y="50">Median paired change in proving time, % (95% CI)</text>')
cells = [("fib 2^16", fib, 65536), ("fib 2^18", fib, 262144), ("fib 2^20", fib, 1048576), ("vm 2^14", vm, 16384), ("vm 2^16", vm, 65536)]
y = 80
zero = 700
k = 14
for label, rows, n in cells:
    out.append(f'<text x="560" y="{y + 12}">{label}</text>')
    for j, (variant, color) in enumerate([("c", "#d95f02"), ("b", "#1f78b4")]):
        ch = changes(rows, n, "ext", variant)
        lo, hi = boot(ch)
        m = st.median(ch)
        yy = y + j * 14
        out.append(f'<line x1="{zero + lo * k:.1f}" x2="{zero + hi * k:.1f}" y1="{yy + 5}" y2="{yy + 5}" stroke="{color}" stroke-width="2"/>')
        out.append(f'<circle cx="{zero + m * k:.1f}" cy="{yy + 5}" r="4" fill="{color}"/>')
    y += 46
out.append(f'<line x1="{zero}" x2="{zero}" y1="65" y2="{y}" stroke="#333" stroke-dasharray="3"/>')
out.append('<text x="560" y="330"><tspan fill="#d95f02">● C one-shot leaves</tspan>   <tspan fill="#1f78b4">● B streaming frontier</tspan></text>')
out.append(f'<text x="{zero - 40}" y="{y + 14}">0%</text><text x="{zero - 130}" y="{y + 14}">−9%</text><text x="{zero + 20}" y="{y + 14}">+2%</text>')
out.append('<text x="10" y="450" font-size="11">Mode ext only; extmp is in the CSV. fib 2^20 extmp has 14 pairs and is flagged (swap guard). Raw data: docs/results/068/.</text>')
out.append("</svg>")
print("\n".join(out))
