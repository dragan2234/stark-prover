"""Dependency-free horizontal plots of measured medians, no imputation."""

from html import escape
from pathlib import Path
from statistics import median

from analyze import group, med, read

out = Path("docs/results")


def chart(key, title, points):
    assert points
    width = 860
    height = 70 + len(points) * 34
    top = max(y for x, y in points)
    s = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" font-family="sans-serif" font-size="15" fill="#172f47">',
        '<rect width="100%" height="100%" fill="#fafbfc"/>',
        f'<text x="16" y="30" font-size="18">{escape(title)}</text>',
    ]
    for i, (label, value) in enumerate(points):
        y = 50 + i * 34
        w = (465 if key == "stages" else 510) * value / top
        color = (
            "#00776a"
            if label.startswith(("Metal", "Plonky3")) or "Plonky3" in label
            else "#28558c"
        )
        left = 292 if key == "stages" else 234
        suffix = {
            "times": " s",
            "speedup": "×",
            "rss": " MiB",
            "threads": "×",
            "p3": " s",
            "stages": " ms",
        }.get(key, "")
        s.extend(
            [
                f'<text x="16" y="{y + 16}">{escape(label)}</text>',
                f'<rect x="{left}" y="{y}" width="{w:.2f}" height="21" fill="{color}"/>',
                f'<text x="{left + 8 + w:.1f}" y="{y + 16}">{value:.3f}{suffix}</text>',
            ]
        )
    (out / (key + ".svg")).write_text("\n".join(s + ["</svg>\n"]))


LABELS = {
    "original": "Original serial",
    "base": "Experiment 003",
    "serial": "Optimized serial",
    "m256": "Low-memory serial",
    "m8pool": "Compact CPU · 8 workers",
    "gpu": "Metal hybrid · 8 workers",
    "p3close": "Plonky3 · 4× serial",
    "combined": "Full",
    "m8": "8 leaves",
}


def mainrows(stem):
    groups = group(stem)
    ordered = sorted(
        groups.items(),
        key=lambda pair: int(pair[1].get(2, {"position": 0})["position"]),
    )
    return [
        (f"{v} · {t}T", list(d.values())) for (n, v, b, t), d in ordered if n == 2**20
    ]


def system(stem):
    data = mainrows(stem)
    data = [(LABELS[x.split()[0]], d) for x, d in data if d[0]["fri"]]
    times = [(x, med(d, "prove", 1e9)) for x, d in data]
    chart("times", "013 · Median proving time · 1,048,576 Fibonacci rows", times)
    chart(
        "speedup",
        "013 · Speedup over original serial prover · ratio of medians",
        [(x, times[0][1] / y) for x, y in times],
    )
    chart(
        "rss",
        "013 · Median peak RSS · Metal helper excluded",
        [(x, med(d, "rss", 2**20)) for x, d in data],
    )
    chart(
        "stages",
        "013 · Median stage times · 1,048,576 rows",
        [
            (
                x.split(" ·")[0]
                + " / "
                + dict(
                    lde="LDE",
                    trace_tree="Trace tree",
                    composition="AIR",
                    composition_tree="AIR tree",
                    fri="FRI",
                )[k],
                med(d, k, 1e6),
            )
            for x, d in data
            if d[0]["fri"]
            for k in ["lde", "trace_tree", "composition", "composition_tree", "fri"]
        ],
    )


def compare():
    data = mainrows("004-paired")
    chart(
        "p3",
        "004 · Median proving time · different protocols",
        [
            (
                LABELS.get(x.split()[0], "Plonky3 · " + x.split()[-1]),
                med(d, "prove", 1e9),
            )
            for x, d in data
        ],
    )
    a = read("004-micro")
    chart(
        "fft",
        "004 · Forward FFT · million inputs/s · Plonky3 Radix2DitParallel",
        [
            (
                f"2^{n} · {tag}",
                2**n
                * 1000
                / median(
                    int(r["ns"])
                    for r in a
                    if r["op"] == "fft"
                    and r["build"] == "native"
                    and int(r["n"]) == 2**n
                    and int(r["iteration"])
                    and r["ours"] == v
                ),
            )
            for n in range(10, 23, 2)
            for tag, v in [("Local", "true"), ("Plonky3", "false")]
        ],
    )


if __name__ == "__main__":
    compare()
    if (out / "013-paired.csv").exists():
        system("013-paired")


def frontier():
    data = sorted(
        (med(d, "rss", 2**20), med(d, "prove", 1e9), x.split()[0])
        for x, d in mainrows("007-paired")
    )
    s = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="800" height="375" viewBox="0 0 800 375" font-size="15" font-family="sans-serif" fill="#193052"><rect width="100%" height="100%" fill="white"/>',
        '<text x="20" y="28">007 · Median proving time vs peak RSS · lower left is better</text>',
    ]
    lo = min(t for m, t, v in data) - 0.02
    hi = max(t for m, t, v in data) + 0.02
    best = hi
    line = []
    for i in range(5):
        y = 70 + 55 * i
        s.append(
            f'<path d="M80 {y}H760" stroke="#dbe3ea"/><text x="12" y="{y + 5}">{hi - (hi - lo) * i / 4:.3f}s</text>'
        )
    for m, t, v in data:
        label = {"m256": "256 leaves", "m8": "8 leaves", "combined": "Full tree"}[v]
        x = 80 + 0.7 * m
        y = 70 + 220 * (hi - t) / (hi - lo)
        if t < best:
            best = t
            line.append(f"{x},{y}")
        s.append(
            f'<circle cx="{x}" cy="{y}" r="6" fill="#28558c"/><text x="{x + 6 if v == "m8" else x - 22}" y="{y - 12}">{label}</text>'
        )
    for i in range(0, 901, 100):
        s.append(f'<text x="{70 + 0.7 * i}" y="315">{i}</text>')
    s += [
        '<polyline points="'
        + " ".join(line)
        + '" stroke="#00776a" stroke-width="2" fill="none"/>',
        '<text x="245" y="357">Peak process memory (MiB)</text></svg>',
    ]
    (out / "pareto.svg").write_text("\n".join(s) + "\n")


if __name__ == "__main__" and (out / "007-paired.csv").exists():
    frontier()


def scaling():
    points = []
    print(
        "| system | workers | seconds | speedup | efficiency | MiB | LDE ms | trace tree | AIR | AIR tree | FRI |"
    )
    print("|---|" + "---:|" * 10)
    for v in ["all", "p3"]:
        for r in read("010-scan"):
            if r["variant"] != v:
                continue
            t = int(r["threads"])
            time = int(r["prove"]) / 1e9
            if t == 1:
                base = time
            speed = base / time
            points.append(
                (
                    ("Local" if v == "all" else "Plonky3")
                    + f" · {t} worker"
                    + ("s" if t != 1 else ""),
                    speed,
                )
            )
            print(
                f"| {v} | {t} | {time:.4f} | {speed:.2f} | {speed / t:.1%} | {int(r['rss']) / 2**20:.1f} | "
                + " | ".join(
                    f"{int(r[k]) / 1e6:.2f}" if r[k] else "—"
                    for k in [
                        "lde",
                        "trace_tree",
                        "composition",
                        "composition_tree",
                        "fri",
                    ]
                )
                + " |"
            )
    chart(
        "threads",
        "010 · Speedup over each one-worker run · exploratory scan",
        [p for pair in zip(points[:8], points[8:], strict=True) for p in pair],
    )


if __name__ == "__main__" and (out / "010-scan.csv").exists():
    scaling()
