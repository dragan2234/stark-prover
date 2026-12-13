"""Compare two saved release binary directories. Write observations to stdout."""
import csv
import re
from pathlib import Path
from statistics import median
import subprocess
import sys


def time_ns(folder, kind):
    def run(name, *args):
        return subprocess.check_output([folder / name, *args], text=True)

    if kind == "fft":
        output = run("workspace_probe")
        ns, fingerprint = output.split(maxsplit=1)
        return int(ns), fingerprint
    if kind == "vm":
        row = run("vm_bench", "vm", "16384").strip().split(",")
        return int(row[13]), row[15]
    output = run("fibonacci", "--rows", "65536")
    value, unit = re.search(r"Proving time ([\d.]+)(ms|s|µs)", output).groups()
    assert "Verification passed" in output
    return round(float(value) * {"s": 1e9, "ms": 1e6, "µs": 1e3}[unit]), output.split("Proof bytes ")[1].split()[0]


before, after = map(Path, sys.argv[1:])
writer = csv.writer(sys.stdout, lineterminator="\n")
writer.writerow(["workload", "pair", "first", "before_ns", "after_ns"])
for kind in ["fib", "vm", "fft"]:
    pairs = []
    for i in range(11):
        order = [before, after] if i % 2 else [after, before]
        measurements = {folder: time_ns(folder, kind) for folder in order}
        (a, x), (b, y) = measurements[before], measurements[after]
        assert x == y
        writer.writerow([kind, i, "before" if i % 2 else "after", a, b])
        if i:
            pairs.append((a, b, 100*(b/a-1)))
    print(kind, [median(v) for v in zip(*pairs)], file=sys.stderr)
