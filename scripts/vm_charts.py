"""Validate Experiment 038 and render its six median charts with Python 3."""
import csv
import math
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parents[1] / "docs/vm"
OUT = ROOT / "charts"
OUT.mkdir(exist_ok=True)
with (ROOT / "038.csv").open() as stream:
    data = list(csv.DictReader(stream))
sizes = [2**k for k in range(8, 19, 2)]
assert len(data) == 12 * len(sizes)
samples = []
for n in sizes:
    k = n // 8 - 1
    groups = {}
    for kind in ("fib", "vm"):
        vm = kind == "vm"
        rows = [r for r in data if int(r["vm_rows"]) == n and r["kind"] == kind]
        assert [int(r["pair"]) for r in rows] == list(range(6))
        assert len({r["proof_bytes"] for r in rows}) == 1
        for i, r in enumerate(rows):
            assert int(r["order"]) == (i if vm else i+1) % 2
            assert int(r["iterations"]) == k
            assert tuple(int(r[x]) for x in ("rows", "width", "constraints", "instructions")) == (
                (n, 43, 81, 5*k+1) if vm else (k+1, 2, 6, 0))
            assert all(float(v) > 0 for key, v in r.items()
                       if key.endswith("_ns") or key.endswith("_bytes"))
            for metric, value in (("ns_per_row", int(r["prove_ns"])/int(r["rows"])),
                                  ("ns_per_iteration", int(r["prove_ns"])/k),
                                  ("instructions_per_s", int(r["instructions"])*1e9/int(r["prove_ns"]))):
                assert abs(float(r[metric])-value) <= 0.00051
        groups[kind] = rows[1:]
    ratio = median(int(a["prove_ns"])/int(b["prove_ns"])
                   for a, b in zip(groups["vm"], groups["fib"]))
    samples.append({kind: {key: median(float(r[key]) for r in rows)
                            for key in rows[0] if key != "kind"}
                    for kind, rows in groups.items()})
    print(n, "paired ratio", round(ratio, 4), samples[-1]["vm"], samples[-1]["fib"])


def chart(name, title, metric, divisor, digits, paired=False, log=False):
    teal, blue, ink = "#0c7669", "#3964aa", "#10293d"
    label = "Fibonacci iterations" if paired else "Executed instructions"
    axis = "log scale" if log else "linear scale"
    subtitle = f"Apple M1 Pro · single thread · median of five · {axis}"
    svg = ['<svg xmlns="http://www.w3.org/2000/svg" width="960" height="470" '
           'viewBox="0 0 960 470" font-family="Helvetica,Arial,sans-serif" role="img">',
           f'<title>{title}</title><desc>{subtitle}</desc>']

    def box(x, y, w, h, color):
        svg.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{color}"/>')

    def text(x, y, value, size=16, color=ink, anchor="start", weight=400):
        svg.append(f'<text x="{x}" y="{y}" font-size="{size}" fill="{color}" '
                   f'text-anchor="{anchor}" font-weight="{weight}">{value}</text>')

    box(0, 0, 960, 470, "#fbfcfe")
    box(0, 0, 9, 470, teal)
    text(36, 44, title, 27, weight=700)
    text(36, 73, subtitle, color="#455e70")
    text(36, 119, label, 15)
    kinds = [("fib", blue, 778, "Specialized AIR"), ("vm", teal, 924, "VM")] if paired else [
        ("vm", teal, 924, "VM")]
    for _, color, x, header in kinds:
        text(x, 119, header, 15, color, "end", 700)
    values = [[s[key][metric]/divisor for key, *_ in kinds] for s in samples]
    lo = math.floor(math.log10(min(map(min, values)))) if log else 0
    hi = math.ceil(math.log10(max(map(max, values)))) if log else max(map(max, values))
    end = 610 if paired else 770

    def pos(v):
        return round(210+(end-210)*((math.log10(v) if log else v)-lo)/(hi-lo), 2)

    if log:
        for e in range(lo, hi+1):
            x = pos(10**e)
            box(x, 133, 1, 294, "#d2e1ea")
            text(x, 450, f"{10**e:g}", 14, "#455e70", "middle")
    for i, (s, row) in enumerate(zip(samples, values)):
        y = 155+i*50
        count = s["vm"]["iterations" if paired else "instructions"]
        text(170, y+6, f"{count:,.0f}", anchor="end")
        box(210, y-1, end-210, 2, "#dce6ee")
        if paired:
            box(pos(min(row)), y-2, pos(max(row))-pos(min(row)), 4, "#9eb7cc")
        elif not log:
            box(210, y-8, pos(row[0])-210, 16, teal)
        for v, (_, color, x, _) in zip(row, kinds):
            if paired or log:
                svg.append(f'<circle cx="{pos(v)}" cy="{y}" r="7" fill="{color}"/>')
            text(x, y+6, f"{v:,.{digits}f}", 17, color, "end", 700)
    (OUT / (name+".svg")).write_text("\n".join(svg+["</svg>"])+"\n")


chart("proving", "VM proving time · ms", "prove_ns", 1e6, 3, log=True)
chart("verification", "VM verification time · ms", "verify_ns", 1e6, 3)
chart("memory", "VM peak resident memory · MiB", "rss_bytes", 2**20, 2, log=True)
chart("throughput", "VM throughput · proven instructions per second", "instructions_per_s", 1, 0)
chart("comparison", "Fibonacci proving time · ms", "prove_ns", 1e6, 3, True, True)
chart("proof-size", "Fibonacci proof size · bytes", "proof_bytes", 1, 0, True)
