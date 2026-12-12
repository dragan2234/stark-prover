"""Check the raw Experiment 002 observations, then print Markdown tables."""
import csv
import sys
from pathlib import Path
from statistics import median

from run_powers import operations, schedule

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("docs/experiments")
sizes = [4096, 65536, 262144, 1048576]
finalists = ["B", "C"]
with Path("docs/experiments/001-baseline.csv").open() as stream:
    known = {int(r["rows"]): (r["proof_bytes"], r["proof_blake3"]) for r in csv.DictReader(stream)}


def read(phase, lengths):
    expected = [(n, candidate, rep, pos, variant)
                for n in lengths for candidate, rep, order in schedule(phase, finalists)
                for pos, variant in enumerate(order)]
    with (root / f"002-{phase}.csv").open() as stream:
        raw = list(csv.DictReader(stream))
    selected = {}
    for row, (n, candidate, rep, pos, variant) in zip(raw, expected, strict=True):
        assert (int(row["rows"]), row["candidate"], int(row["pair"]),
                int(row["position"]), row["variant"]) == (n, candidate, rep, pos, variant)
        assert (row["proof_bytes"], row["proof_blake3"]) == known[n]
        assert [int(row[k]) for k in ("domain_pows", "inversions", "field_muls",
                                      "extra_heap_bytes")] == operations(n, variant)
        assert int(row["peak_rss_bytes"]) > 0
        if rep:
            selected.setdefault((n, candidate, variant), []).append(row)
    return selected


def series(group, key):
    return [int(r[key])/(2**20 if key == "peak_rss_bytes" else 1e6) for r in group]


def stats(values, places=3):
    return f"{median(values):.{places}f} [{min(values):.{places}f}, {max(values):.{places}f}]"


def table(title, labels):
    print(f"\n### {title}\n")
    print("| " + " | ".join(labels) + " |")
    print("|" + " ---: |"*len(labels))


pilot = read("pilot", [65536])
data = read("paired", sizes)
table("Pilot at 65,536 rows", ["Method", "Composition ms", "Prove ms", "Peak MiB"])
for (_, _, v), g in pilot.items():
    print(f"| {v} | {stats(series(g,'composition_ns'))} | {stats(series(g,'prove_ns'))} | "
          f"{stats(series(g,'peak_rss_bytes'),2)} |")

table("Paired runs", ["Rows", "Method", "Composition ms", "Prove ms", "Peak MiB"])
for n in sizes:
    for candidate, v in [("O","O"),("B","A"),("B","B"),("C","A"),("C","C")]:
        g = data[n, candidate, v]
        label = f"A for {candidate}" if v == "A" else v
        print(f"| {n:,} | {label} | {stats(series(g,'composition_ns'))} | "
              f"{stats(series(g,'prove_ns'))} | {stats(series(g,'peak_rss_bytes'),2)} |")

for key, name in [("composition_ns", "Composition"), ("prove_ns", "Total proving")]:
    table(name + " improvements", ["Rows", "Change", "Saved ms", "Speedup", "Reduction %", "Wins / 10"])
    for n in sizes:
        for v in finalists:
            y = series(data[n,v,v], key)
            for ref in ("A","O"):
                x = series(data[n,v,"A"] if ref == "A" else data[n,"O","O"], key)
                savings = [a-b for a,b in zip(x,y)]
                factors = [a/b for a,b in zip(x,y)]
                reductions = [100*(1-b/a) for a,b in zip(x,y)]
                print(f"| {n:,} | {ref} → {v} | {median(savings):.3f} | "
                      f"{median(factors):.3f}× | {stats(reductions,2)} | {sum(s>0 for s in savings)} |")

table("Composition field multiplications", ["Rows", "O", "A", "B", "C", "D"])
for n in sizes:
    print(f"| {n:,} | " + " | ".join(f"{operations(n,v)[2]:,}" for v in "OABCD") + " |")

table("Largest workload stage medians in ms", ["Method","LDE","Trace tree","Composition",
                                             "Composition tree","FRI","Prove"])
for v in "BC":
    values = [median(series(data[sizes[-1],v,v], k+"_ns")) for k in
              ["lde", "trace_tree", "composition", "composition_tree", "fri", "prove"]]
    print(f"| {v} | " + " | ".join(f"{x:.3f}" for x in values) + " |")
