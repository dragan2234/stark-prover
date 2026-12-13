from stats import read, med, math, interval

for name in ["016-series", "016-long"]:
    rows = read(name)
    groups = {}
    for label in ("single", "warm", "pool"):
        a = [
            r
            for r in rows
            if r["label"] == label and (name.endswith("long") or int(r["rep"]))
        ]
        by = {}
        for r in a:
            by.setdefault(r["rep"], []).append(int(r["prove"]) / 1e6)
        steady = [t for xs in by.values() for t in xs[2:]]
        groups[label] = [med(xs[2:] or xs) for xs in by.values()]
        print(
            name,
            label,
            *[
                round(x, 3)
                for x in [
                    med(xs[0] for xs in by.values()),
                    med(xs[1] for xs in by.values() if len(xs) > 1) if steady else 0,
                    med(steady or [0]),
                    min(steady or [0]),
                    max(steady or [0]),
                    sorted(steady or [0])[math.ceil(0.95 * len(steady)) - 1],
                    med(1000 / med([sum(xs) / len(xs)]) for xs in by.values()),
                    med(int(r["rss"]) / 2**20 for r in a),
                ]
            ],
        )
    for x, y in [("single", "warm"), ("warm", "pool")]:
        d = [100 * (a - b) / a for a, b in zip(groups[x], groups[y])]
        print(x, y, med(d), interval(d), sum(z > 0 for z in d))
rows = read("016-confirm")
base = [
    int(r["prove"]) / 1e6 for r in rows if r["rep"] != "0" and r["label"] == "single"
]
for label in ("warm", "pool", "direct"):
    x = [
        int(r["prove"]) / 1e6
        for r in rows
        if r["rep"] != "0" and r["label"] == label and r["proof"] == "2"
    ]
    d = [100 * (a - b) / a for a, b in zip(base, x)]
    print(
        label,
        med(x),
        min(x),
        max(x),
        sorted(x)[28],
        med(d),
        interval(d),
        sum(t > 0 for t in d),
        med([a - b for a, b in zip(base, x)]),
        med(base) / med(x),
    )
    base = x
