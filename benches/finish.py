"""Print a report's measurements from raw observations."""

import sys

from analyze import group, med, summarize

num, *stems = sys.argv[1:]
for stem in stems:
    name = num + "-" + stem
    print(f"\n### [{name}](../results/{name}.csv)\n")
    summarize(name)
    print(
        "\nPrimary stage medians, ms. Transform columns are included in LDE. CPU is process core equivalents.\n"
    )
    print(
        "| variant | threads | trace | LDE | FFT | IFFT | trace tree | AIR | AIR tree | FRI | CPU |"
    )
    print("|---|" + "---:|" * 10)
    from statistics import median

    for (n, v, b, t), d in group(name).items():
        if n != 2**20:
            continue
        cpu = median(
            (float(r["user"]) + float(r["sys"])) / float(r["real"]) for r in d.values()
        )
        print(
            "|",
            v,
            "|",
            t,
            "|",
            " | ".join(
                f"{med(d.values(), k, 1e6):.3f}" if next(iter(d.values()))[k] else "—"
                for k in [
                    "trace",
                    "lde",
                    "fft",
                    "ifft",
                    "trace_tree",
                    "composition",
                    "composition_tree",
                    "fri",
                ]
            ),
            f"| {cpu:.2f} |",
        )
