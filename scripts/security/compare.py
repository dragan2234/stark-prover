"""Compare soundcalc, p3-security and winter-air totals for the 061 configurations.

Reads the two committed CSVs and prints a Markdown table plus every term-level
difference above 1 bit between soundcalc and p3-security:

    python3 -I scripts/security/compare.py docs/results/061-soundcalc.csv \
        docs/results/061-references.csv

The calculator's DEEP-ALI projection equals soundcalc row for row (checked by
`cargo test -p stark-core --lib security`), so it is not a separate column.
"""

import csv
import sys


def main(soundcalc_path, references_path):
    sc = {}
    for r in csv.DictReader(open(soundcalc_path)):
        sc[(r["config"], r["regime"], r["term"])] = r
    refs = {}
    order = []
    for r in csv.DictReader(open(references_path)):
        if r["config"] not in order:
            order.append(r["config"])
        refs[(r["config"], r["source"], r["term"])] = r["bits"]

    def ref(config, source, term="total"):
        v = refs.get((config, source, term), "")
        return "n/a" if v == "" else f"{float(v):.2f}"

    print("| Config | soundcalc unique | p3 unique | winterfell unique | soundcalc Johnson | p3 Johnson | "
          "winterfell Johnson | p3 random words | winterfell conjectured | p3 legacy |")
    print("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
    for c in order:
        print(f"| {c} | {sc[(c, 'UDR', 'total')]['bits']} | {ref(c, 'p3 proven unique')} | "
              f"{ref(c, 'winterfell proven unique')} | {sc[(c, 'JBR', 'total')]['bits']} | "
              f"{ref(c, 'p3 proven Johnson')} | {ref(c, 'winterfell proven Johnson')} | "
              f"{ref(c, 'p3 conjectured random words')} | {ref(c, 'winterfell conjectured')} | "
              f"{ref(c, 'p3 legacy')} |")

    # soundcalc term -> p3 term, per regime. soundcalc bits are floors, so a
    # difference counts only if it exceeds 1 after flooring p3 as well.
    pairs = [("batching", "batch-combination"), ("ALI", "air-composition"), ("DEEP", "deep-ali"),
             ("query phase", "low-degree-test")]
    print()
    print("| Config | Regime | soundcalc term | soundcalc | p3 term | p3 |")
    print("|---|---|---|---:|---|---:|")
    for c in order:
        for regime, source in (("UDR", "p3 proven unique"), ("JBR", "p3 proven Johnson")):
            for ours, theirs in pairs:
                a = sc.get((c, regime, ours))
                b = refs.get((c, source, theirs))
                if a is None or b in (None, ""):
                    continue
                if abs(int(a["bits"]) - int(float(b))) > 1:
                    print(f"| {c} | {regime} | {ours} | {a['bits']} | {theirs} | {float(b):.2f} |")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: python3 -I compare.py SOUNDCALC_CSV REFERENCES_CSV")
    main(sys.argv[1], sys.argv[2])
