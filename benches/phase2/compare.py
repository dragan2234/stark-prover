"""Markdown supplement for competitive measurements."""

from stats import read, med, interval, summary


def paired(sessions, i):
    data = {}
    for s in sessions:
        for r in read("024-" + s):
            if r["rep"] == "0" or int(r["proof"]) != i:
                continue
            data.setdefault((s, r["rep"]), {})[r["label"]] = int(r["prove"]) / 1e6
    assert len(data) == 25 * len(sessions)
    for x, y in [
        ("oracle", "hybrid"),
        ("small", "hybrid"),
        ("std", "hybrid"),
        ("oracle", "cpu"),
    ]:
        a = [
            min(v["small"], v["std"]) if x == "oracle" else v[x] for v in data.values()
        ]
        b = [v[y] for v in data.values()]
        d = [u - v for u, v in zip(a, b)]
        p = [100 * z / u for z, u in zip(d, a)]
        print(
            f"| {sessions} | {i + 1} | {x} | {y} | {med(a):.3f} | {med(b):.3f} | {med(d):.3f} | {med(p):.2f} | {interval(p)} | {med(a) / med(b):.3f} | {sum(z > 0 for z in d)}/{sum(z < 0 for z in d)} |"
        )


print(
    "## Paired confirmation\n\n| Session | proof | denominator | candidate | base ms | ms | saved | % | interval | × | W/L |\n"
    + "|---" * 11
    + "|"
)
for i in (0, 2):
    for sessions in ["A", "B", "AB"]:
        paired(sessions, i)
for i in (0, 1, 2):
    print("\n### Proof", i + 1, "\n")
    summary(["024-A", "024-B"], i)
    print()
print(
    "## Process metrics\n\n| proof | case | proof B median | rows/s | CPU % | GPU command time / prove % |\n"
    + "|---" * 6
    + "|"
)
for names in [("024-A", "024-B"), ("024-controls",)]:
    for i in [0, 1, 2] if len(names) > 1 else [0]:
        for label in dict.fromkeys(r["label"] for r in read(names[0])):
            rows = [
                r
                for n in names
                for r in read(n)
                if int(r["rep"]) and int(r["proof"]) == i and r["label"] == label
            ]
            cpu = med(
                100 * (float(r["user"]) + float(r["sys"])) / float(r["real"])
                for r in rows
            )
            gpu = "—"
            if label == "hybrid":
                ratios = []
                for name in names:
                    trees = read(name + "-trees")
                    for r in read(name):
                        if (
                            r["label"] == label
                            and r["rep"] != "0"
                            and int(r["proof"]) == i
                        ):
                            t = [
                                x
                                for x in trees
                                if x["label"] == label
                                and x["rep"] == r["rep"]
                                and int(x["request"]) // 10 == i
                            ]
                            assert len(t) == 10
                            ratios.append(
                                100 * sum(int(x["gpu"]) for x in t) / int(r["prove"])
                            )
                gpu = f"{med(ratios):.1f}"
            print(
                f"| {i + 1} | {label} | {med(int(r['bytes']) for r in rows):g} | {2**20 * 1e9 / med(int(r['prove']) for r in rows):,.0f} | {cpu:.1f} | {gpu} |"
            )
for name in ("024-controls", "024-cpu", "024-sizes"):
    print("\n###", name, "\n")
    summary([name])
print(
    "\n## AIR2 and matched P3 pairs\n\n| width | rule | case | median ms | paired reduction vs local % | interval | wins | proof B |\n"
    + "|---" * 8
    + "|"
)
a = read("024-wide")
for width in ["8", "32"]:
    for rule in ["fib", "quad"]:
        for label in ["gpucol", "p3wide", "p3widesmall"]:
            rows = [
                r
                for r in a
                if r["width"] == width
                and r["rule"] == rule
                and r["label"] == label
                and int(r["rep"])
            ]
            t = [int(r["prove"]) / 1e6 for r in rows]
            if label == "gpucol":
                base = t
            p = [100 * (x - y) / x for x, y in zip(base, t)]
            print(
                f"| {width} | {rule} | {label} | {med(t):.3f} | {med(p):.2f} | {interval(p)} | {sum(z > 0 for z in p)} | {med(int(r['bytes']) for r in rows)} |"
            )
