from stats import read, interval, med, math
import csv
from pathlib import Path


def summarize(name):
    a = read(name)
    with open(Path("docs/results/phase2") / (name + "-summary.csv"), "w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(
            "n,width,rule,label,k,median_ms,min,max,p95,delta_ms,change_pct,CI,speedup,wins,losses,ns_row,ns_cell,ns_constraint,lde_Mcells_s,rss_MiB,gpu_MiB,bytes,trace_ms,lde_ms,commit_ms,composition_ms,fri_ms,open_ms,verify_ms".split(
                ","
            )
        )
        for n, width, rule in dict.fromkeys(
            (int(r["n"]), int(r["width"]), r["rule"]) for r in a
        ):
            subset = [
                r
                for r in a
                if int(r["n"]) == n and int(r["width"]) == width and r["rule"] == rule
            ]
            base = None
            for l in dict.fromkeys(r["label"] for r in subset):
                b = [
                    r
                    for r in subset
                    if r["label"] == l and (int(r["rep"]) or name.endswith("pilot"))
                ]

                def val(k):
                    return med(int(r[k]) for r in b)

                t = [int(r["prove"]) / 1e6 for r in b]
                if base is None:
                    base = t
                d = [x - y for x, y in zip(base, t)]
                pct = [100 * x / y for x, y in zip(d, base)]
                cell = val("prove") / (n * width)
                row = [
                    n,
                    width,
                    rule,
                    l,
                    len(t),
                    med(t),
                    min(t),
                    max(t),
                    sorted(t)[math.ceil(0.95 * len(t)) - 1],
                    med(d),
                    med(pct),
                    interval(pct),
                    med(base) / med(t),
                    sum(x > 0 for x in d),
                    sum(x < 0 for x in d),
                    cell * width,
                    cell,
                    cell / 3,
                    n * width * 1000 / val("lde"),
                    val("rss") / 2**20,
                    val("gpu") / 2**20,
                    int(val("bytes")),
                    *[
                        val(k) / 1e6
                        for k in (
                            "trace",
                            "lde",
                            "commit_ns",
                            "composition",
                            "fri",
                            "open",
                            "verify",
                        )
                    ],
                ]
                writer.writerow(
                    [round(x, 4) if isinstance(x, float) else x for x in row]
                )


for name in ["022-check", "023-pilot", "023-layout", "023-pairs", "023-confirm"]:
    summarize(name)
