"""Dependency-free SVGs. All numerical inputs come from retained observations."""

from html import escape
from stats import read, root, med
from pathlib import Path
import math

out = root / "charts"
out.mkdir(exist_ok=True)
ink = "#10293d"
muted = "#455e70"
colors = ["#0c7669", "#355db4", "#b35222", "#794594"]


def text(x, y, s, size=15, c=ink, anchor="start", bold=400):
    return f'<text x="{x}" y="{y}" font-size="{size}" fill="{c}" text-anchor="{anchor}" font-weight="{bold}">{escape(str(s))}</text>'


def rect(x, y, w, h, c):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{c}" rx="2"/>'


def save(name, title, subtitle, body, h, footer):
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 {h}" width="960" height="{h}" font-family="Helvetica,Arial,sans-serif" role="img"><title>{escape(title)}</title><desc>{escape(subtitle + " · " + footer)}</desc>'
    svg += (
        rect(0, 0, 960, h, "#fbfcfe")
        + rect(0, 0, 9, h, colors[0])
        + text(36, 44, title, 27, ink, bold=700)
        + text(36, 73, subtitle, 16, muted)
    )
    svg += body + text(36, h - 22, footer, 14, muted) + "</svg>\n"
    (out / (name + ".svg")).write_text(svg)


def bars(name, title, sub, rows, keys, note):
    body = ""
    for j, k in enumerate(keys):
        body += rect(36 + 220 * j, 99, 14, 14, colors[j]) + text(57 + 220 * j, 112, k)
    bound = max(max(v) for k, v in rows)
    step = 32 * len(keys) + 16
    for i, (label, values) in enumerate(rows):
        y = 135 + i * step
        body += text(185, y + 16 * (len(keys) - 1) + 18, label, 16, ink, "end")
        for j, val in enumerate(values):
            width = 625 * val / bound
            body += rect(202, y + j * 32, width, 23, colors[j]) + text(
                211 + width, y + j * 32 + 17, f"{val:,.2f}", 15
            )
    save(name, title, sub, body, 182 + len(rows) * step, note)


def series(rows, label, k="prove", index=0, scale=1e6):
    return [
        int(r[k]) / scale
        for r in rows
        if r["label"] == label and int(r["rep"]) and int(r.get("proof", 0)) == index
    ]


def val(*a):
    return med(series(*a))


def plot(name, title, sub, traces, xlabel, ylabel, note, lines=True):
    body = ""
    pts = [p for _, trace in traces for p in trace]
    xmax = max(x for x, y in pts) * 1.06
    ymax = max(y for x, y in pts) * 1.06

    xmin = min(x for x, y in pts) * 0.9

    def px(x):
        return 105 + 790 * (x - xmin) / (xmax - xmin)

    def py(y):
        return 450 - 290 * y / ymax

    for i in range(6):
        x, y = xmin + (xmax - xmin) * i / 5, ymax * i / 5
        body += rect(105, py(y), 790, 1, "#d9e2e8") + text(
            92, py(y) + 5, f"{y:.0f}", 14, muted, "end"
        )
        body += text(px(x), 474, f"{x:.0f}", 14, muted, "middle")
    body += text(36, 143, ylabel, 14, muted) + text(500, 505, xlabel, 16, ink, "middle")
    for j, (label, trace) in enumerate(traces):
        c = colors[j]
        body += rect(36 + 224 * j, 99, 14, 14, c) + text(57 + 224 * j, 112, label)
        if lines:
            path = " ".join(f"{px(x)},{py(y)}" for x, y in trace)
            body += f'<polyline fill="none" stroke="{c}" stroke-width="2.5" points="{path}"/>'
        else:
            for x, y in trace:
                body += f'<circle cx="{px(x)}" cy="{py(y)}" r="4.5" fill="{c}" opacity="0.66"/>'
    if not lines:
        frontier = []
        best = float("inf")
        for x, y in sorted(
            (med(x for x, y in t), med(y for x, y in t)) for _, t in traces
        ):
            if y < best:
                best = y
                frontier.append(f"{px(x)},{py(y)}")
                body += f'<circle cx="{px(x)}" cy="{py(y)}" r="6" fill="none" stroke="{ink}" stroke-width="2"/>'
        body += (
            '<polyline fill="none" stroke="#10293d" stroke-width="2" points="'
            + " ".join(frontier)
            + '"/>'
        )
    save(name, title, sub, body, 557, note)


def preliminary():
    pairs = read("015-final")
    trees = read("015-final-trees")
    rows = []
    for name, label in [("base", "Unfused"), ("f4", "Four leaves")]:
        gpu = med(
            int(r["gpu"]) / 1e6
            for r in trees
            if r["label"] == name and r["rep"] != "0" and r["request"] == "0"
        )
        rows.append((label, [gpu, val(pairs, name, "trace_tree")]))
    bars(
        "kernel",
        "GPU time and first tree wall time",
        "2²² leaves · width 2 · cold helper · median milliseconds",
        rows,
        ["Command buffer", "Trace tree wall"],
        "015-final · 30 blocks · Wall includes setup, packing, transfers and digest construction.",
    )
    a = read("017-screen20")
    plot(
        "frontier",
        "Checkpoint time and memory",
        "2²⁰ rows · individual observations · lower left is better",
        [
            (k, list(zip(series(a, l, "rss", 0, 2**20), series(a, l))))
            for l, k in [
                ("ref", "Fixed 8"),
                ("low", "Fixed 256"),
                ("c0", "Scheduled"),
                ("c1", "Scheduled + cache"),
            ]
        ],
        "Rust peak RSS (MiB)",
        "Proof time (ms)",
        "017-screen20 · Line connects nondominated medians. Rust process RSS excludes the Swift helper.",
        False,
    )
    a = read("019-test14") + read("019-test17") + read("019-test18")
    bars(
        "crossover",
        "Cold CPU and hybrid crossover",
        "Held-out traces · milliseconds per proof",
        [
            (
                f"{n:,} rows",
                [val([r for r in a if int(r["n"]) == n], l) for l in ["cpu", "hybrid"]],
            )
            for n in [2**14, 2**17, 2**18]
        ],
        ["CPU", "Hybrid"],
        "019 held-out · 10 blocks · The gap at 131,072 rows is small.",
    )
    a = read("018-matrix")
    bars(
        "fft",
        "Transform throughput by width",
        "2¹⁴ rows · reused forward plan · million input elements per second",
        [
            (
                str(w) + " columns",
                [
                    next(
                        16384 * w * 1000 / int(r["ns"])
                        for r in a
                        if int(r["n"]) == 16384
                        and int(r["width"]) == w
                        and r["iteration"] == "1"
                        and r["backend"] == l
                        and r["operation"] == "fft"
                    )
                    for l in ["local", "standard", "small"]
                ],
            )
            for w in [1, 2, 4, 8, 16, 32, 64]
        ],
        ["Local", "P3 standard", "P3 small"],
        "018-matrix · One reused observation per cell at this height · Native input layout, natural output.",
    )
    a = read("023-confirm")
    bars(
        "air",
        "Scaling independent pairs",
        "65,536 rows · median proving time in ms",
        [
            (
                f"{rule} · {w} columns",
                [
                    val([r for r in a if int(r["width"]) == w and r["rule"] == rule], l)
                    for l in ["cpucol", "gpucol"]
                ],
            )
            for rule in ["fib", "quad"]
            for w in [16, 32]
        ],
        ["CPU", "Hybrid"],
        "023-confirm · 30 blocks per shape · AIR2 · Checkpoint stride 8 on both backends.",
    )


def final():
    a = read("024-controls")
    b = read("024-A") + read("024-B")
    keys = [
        ("old", "Original"),
        ("fft", "003"),
        ("serial", "Serial II"),
        ("low", "Low memory"),
        ("history", "013 hybrid"),
        ("hybrid", "Hybrid II"),
    ]
    for k, title, unit in [
        ("time", "Cumulative proving time", "ms"),
        ("speedup", "Speedup over the original", "×"),
        ("memory", "Process memory across versions", "MiB"),
    ]:

        def measure(l):
            if k == "memory":
                return val(a, l, "rss", 0, 2**20)
            if k == "time":
                return val(a, l)
            return val(a, "old") / val(a, l)

        bars(
            k,
            title,
            "2²⁰ rows · fresh processes · " + unit,
            [(label, [measure(l)]) for l, label in keys],
            [unit],
            "024-controls · 30 blocks · Ratios of medians. Memory excludes the Swift helper.",
        )
    bars(
        "stages",
        "Where hybrid proving time goes",
        "2²⁰ rows · median stage durations in ms",
        [
            (label, [val(b, "hybrid", l, i) for i in [0, 2]])
            for l, label in [
                ("lde", "LDE"),
                ("trace_tree", "Trace tree"),
                ("composition", "Composition"),
                ("composition_tree", "Quotient tree"),
                ("fri", "FRI"),
            ]
        ],
        ["First proof", "Third proof"],
        "024-A/B · 50 blocks · Individual medians do not sum to total time. Setup and next openings are separate.",
    )
    labels = [
        ("small", "P3 small"),
        ("std", "P3 standard"),
        ("cpu", "Local CPU"),
        ("hybrid", "Local hybrid"),
    ]
    bars(
        "competitive",
        "Competitive measurements",
        "2²⁰ rows · median proof time in ms",
        [(k, [val(b, l, "prove", i) for i in [0, 2]]) for l, k in labels],
        ["First proof", "Third proof"],
        "024-A/B · 50 blocks · Same Fibonacci endpoints. Different commitments, parameters and hardware use.",
    )

    def cdf(l):
        data = sorted(series(b, l))
        return [
            (x, 100 * (i + j) / len(data)) for i, x in enumerate(data) for j in [0, 1]
        ]

    plot(
        "latency",
        "Distribution of first-proof latency",
        "2²⁰ rows · empirical cumulative distribution",
        [(k, cdf(l)) for l, k in labels],
        "Milliseconds",
        "Cumulative percent",
        "024-A/B · 50 blocks · Every post-warmup observation included.",
    )


preliminary()
if (root / "024-controls.csv").exists() and len(read("024-controls")) == 217:
    final()
