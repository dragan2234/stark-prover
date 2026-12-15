"""Draw docs/results/061-bits.svg from docs/results/061-bits.csv, with no dependencies.

    cargo run --release --example security_sweep -- series > docs/results/061-bits.csv
    python3 -I scripts/security/chart.py docs/results/061-bits.csv docs/results/061-bits.svg

Colors are the first five slots of the dataviz reference palette, in fixed
order. The two DEEP-ALI series, which describe a protocol that is not
implemented, are also dashed, so identity never rests on color alone. The CSV
is the table view.
"""

import csv
import sys

SERIES = [
    ("headline (061 elementary)", "061 elementary bound (headline)", "#257de0", None),
    ("050 path", "050 path bound", "#f47230", None),
    ("T1 ceiling", "T1 attack ceiling (upper bound)", "#00b894", None),
    ("DEEP-ALI unique decoding", "DEEP-ALI, unique decoding (not implemented)", "#f2a600", "7 5"),
    ("DEEP-ALI Johnson", "DEEP-ALI, Johnson (not implemented)", "#ee7fac", "7 5"),
]
INK, SECONDARY, GRID, AXIS, SURFACE = "#191919", "#666666", "#e7e7e7", "#c2c2c2", "#ffffff"
FONT = "-apple-system, 'Segoe UI', Helvetica, Arial, sans-serif"
W, H = 760, 490
LEFT, RIGHT, TOP, BOTTOM = 60, 28, 138, 52
X_MAX, Y_MAX = 256, 240


def x(q):
    return LEFT + (W - LEFT - RIGHT) * q / X_MAX


def y(bits):
    return TOP + (H - TOP - BOTTOM) * (1 - bits / Y_MAX)


def main(src, dst):
    data = {}
    for r in csv.DictReader(open(src)):
        data.setdefault(r["estimate"], []).append((int(r["queries"]), float(r["bits"])))
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" '
        f'font-family="{FONT}" role="img" aria-labelledby="t d">',
        '<title id="t">Soundness bits against FRI queries, ext, Fibonacci, n = 2^12, b = 16, BabyBear^4</title>',
        '<desc id="d">Five estimates from stark4 security. Data: docs/results/061-bits.csv.</desc>',
        f'<rect width="{W}" height="{H}" fill="{SURFACE}"/>',
        f'<text x="{LEFT}" y="28" font-size="16" font-weight="600" fill="{INK}">'
        "Bits against queries: ext, Fibonacci, n = 2¹², b = 16, BabyBear⁴, no grinding</text>",
        f'<text x="{LEFT}" y="48" font-size="12" fill="{SECONDARY}">'
        "Interactive bits, the sum over all error terms. Dashed: DEEP-ALI, which is not implemented.</text>",
    ]
    # Legend: two columns above the plot.
    for i, (_, label, color, dash) in enumerate(SERIES):
        lx = LEFT + (i % 2) * 340
        ly = 72 + (i // 2) * 22
        style = f' stroke-dasharray="{dash}"' if dash else ""
        out.append(f'<line x1="{lx}" y1="{ly}" x2="{lx + 24}" y2="{ly}" stroke="{color}" '
                   f'stroke-width="2"{style}/>')
        out.append(f'<text x="{lx + 30}" y="{ly + 4}" font-size="12" fill="{SECONDARY}">{label}</text>')
    # Grid and axes.
    for b in range(0, Y_MAX + 1, 40):
        out.append(f'<line x1="{LEFT}" y1="{y(b):.1f}" x2="{W - RIGHT}" y2="{y(b):.1f}" '
                   f'stroke="{AXIS if b == 0 else GRID}" stroke-width="1"/>')
        out.append(f'<text x="{LEFT - 8}" y="{y(b) + 4:.1f}" font-size="11" fill="{SECONDARY}" '
                   f'text-anchor="end">{b}</text>')
    for q in range(0, X_MAX + 1, 32):
        out.append(f'<text x="{x(q):.1f}" y="{H - BOTTOM + 18}" font-size="11" fill="{SECONDARY}" '
                   f'text-anchor="middle">{q}</text>')
    out.append(f'<text x="{(LEFT + W - RIGHT) / 2}" y="{H - 12}" font-size="12" fill="{SECONDARY}" '
               'text-anchor="middle">Queries q</text>')
    out.append(f'<text transform="translate(16 {(TOP + H - BOTTOM) / 2}) rotate(-90)" font-size="12" '
               f'fill="{SECONDARY}" text-anchor="middle">Bits</text>')
    # Targets.
    for target in (100, 128):
        out.append(f'<line x1="{LEFT}" y1="{y(target):.1f}" x2="{W - RIGHT}" y2="{y(target):.1f}" '
                   f'stroke="{SECONDARY}" stroke-width="1" stroke-dasharray="2 3"/>')
        out.append(f'<text x="{LEFT + 6}" y="{y(target) - 5:.1f}" font-size="11" fill="{SECONDARY}">'
                   f'{target} bits</text>')
    # Series, in legend order.
    for key, label, color, dash in SERIES:
        points = " ".join(f"{x(q):.1f},{y(min(b, Y_MAX)):.1f}" for q, b in data[key])
        style = f' stroke-dasharray="{dash}"' if dash else ""
        out.append(f'<polyline points="{points}" fill="none" stroke="{color}" stroke-width="2" '
                   f'stroke-linejoin="round" stroke-linecap="round"{style}><title>{label}</title></polyline>')
    out.append("</svg>")
    open(dst, "w").write("\n".join(out) + "\n")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: python3 -I chart.py BITS_CSV OUT_SVG")
    main(sys.argv[1], sys.argv[2])
