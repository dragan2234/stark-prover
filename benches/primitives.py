import sys
from collections import defaultdict
from statistics import median

from analyze import read


def primitive(name):
    samples = defaultdict(list)
    for r in read(name):
        if r["ours"] == "true":
            samples[r["op"], r["n"], r["variant"], r["build"]].append(
                int(r["ns"]) / int(r["n"])
            )
    print(
        "| op | n | variant | build | first ns/input | warm median [min,max] ns/input | M/s |"
    )
    print("|---|---:|---|---|---:|---:|---:|")
    for (op, n, v, b), values in samples.items():
        warm = values[1:]
        print(
            f"| {op} | {n} | {v} | {b} | {values[0]:.3f} | {median(warm):.3f} [{min(warm):.3f},{max(warm):.3f}] | {1000 / median(warm):.2f} |"
        )


if __name__ == "__main__":
    primitive(sys.argv[1])
