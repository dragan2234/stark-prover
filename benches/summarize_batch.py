"""Validate the raw experiment files and print Markdown tables. No dependencies."""
import csv
import sys
from pathlib import Path
from statistics import median

directory = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("docs/experiments")
sizes = [4096, 65536, 262144, 1048576]
proofs = {}


def load(phase):
    with (directory / f"001-{phase}.csv").open() as stream:
        rows = list(csv.DictReader(stream))
    for row in rows:
        digest = row.pop("proof_blake3")
        row.update({key: int(value) for key, value in row.items()})
        n, batch = row["rows"], row["batch"]
        expected = proofs.setdefault(n, (digest, row["proof_bytes"]))
        assert expected == (digest, row["proof_bytes"])
        div = batch or 1
        assert row["inversions"] == (4*n + div - 1) // div
        assert row["extra_muls"] == 3 * (4*n - row["inversions"])
        assert row["peak_rss_bytes"] > 0
    return [row for row in rows if row["pair"]]


def stats(values, digits=2):
    return f"{median(values):.{digits}f} [{min(values):.{digits}f}, {max(values):.{digits}f}]"


def table(headers):
    print("| " + " | ".join(headers) + " |")
    print("|" + " ---: |" * len(headers))


def describe(rows, key):
    table(["Rows", "Batch", "Composition ms", "Prove ms", "Peak MiB", "Inversions", "Extra multiplies"])
    for value in sorted({r[key] for r in rows}):
        group = [r for r in rows if r[key] == value]
        assert sorted(r["pair"] for r in group) == [1, 2, 3]
        r = group[0]
        print(f"| {r['rows']:,} | {r['batch']:,} |",
              stats([a["composition_ns"]/1e6 for a in group], 3), "|",
              stats([a["prove_ns"]/1e6 for a in group], 3), "|",
              stats([a["peak_rss_bytes"]/2**20 for a in group]), "|",
              f"{r['inversions']:,} | {r['extra_muls']:,} |")


print("### Fresh scalar baseline\n")
describe(load("baseline"), "rows")
print("\n### Pilot at 65,536 rows\n")
describe(load("pilot"), "batch")
paired = load("paired")
candidates = sorted({r["candidate"] for r in paired})
assert len(paired) == len(sizes) * len(candidates) * 20
groups = {}
for n in sizes:
    for b in candidates:
        group = [r for r in paired if r["rows"] == n and r["candidate"] == b]
        ref = [r for r in group if r["batch"] == 0]
        opt = [r for r in group if r["batch"] == b]
        for i, (a, z) in enumerate(zip(ref, opt, strict=True), 1):
            assert i == a["pair"] == z["pair"]
            assert a["position"] == 1 - i % 2 and z["position"] == i % 2
        assert len(ref) == 10
        groups[n,b] = ref,opt

for metric, title in [("composition_ns", "Composition"), ("prove_ns", "Total proving")]:
    print(f"\n### {title} in paired runs\n")
    table(["Rows", "Batch", "Scalar ms", "Batched ms", "Saved ms", "Speedup", "Paired reduction %", "Wins / 10"])
    for (n,b), (ref,opt) in groups.items():
        x = [r[metric]/1e6 for r in ref]
        y = [r[metric]/1e6 for r in opt]
        saved = [a-z for a,z in zip(x,y)]
        speed = [a/z for a,z in zip(x,y)]
        reduction = [100*(1-z/a) for a,z in zip(x,y)]
        print(f"| {n:,} | {b:,} | {stats(x,3)} | {stats(y,3)} | {median(saved):.3f} | "
              f"{median(speed):.3f}× | {stats(reduction)} | {sum(v>0 for v in saved)} |")

print("\n### Process memory and composition operation counts\n")
table(["Rows","Batch","Scalar peak MiB","Batched peak MiB","Scalar inversions",
       "Batched inversions","Extra multiplies"])
for (n,b), (ref,opt) in groups.items():
    x = [r["peak_rss_bytes"]/2**20 for r in ref]
    y = [r["peak_rss_bytes"]/2**20 for r in opt]
    print(f"| {n:,} | {b:,} | {stats(x)} | {stats(y)} | {ref[0]['inversions']:,} | "
          f"{opt[0]['inversions']:,} | {opt[0]['extra_muls']:,} |")
