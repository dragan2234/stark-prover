from stats import read, med
import sys

for name in sys.argv[1:]:
    rows = read(name + "-trees")
    for label in dict.fromkeys(r["label"] for r in rows):
        a = [r for r in rows if r["label"] == label and r["rep"] != "0"]
        if not a:
            continue
        length = sum(r["rep"] == "1" for r in a)
        size = sum(r["rep"] == "1" and r["width"] == "2" for r in a)
        step = length // size
        for i in [0, size - 1] if size > 1 else [0]:
            group = [
                a[j + i * step : j + (i + 1) * step] for j in range(0, len(a), length)
            ]
            print(
                label,
                i,
                *[
                    round(
                        med(
                            (max if k in ("setup", "storage", "peak") else sum)(
                                int(r[k]) for r in g
                            )
                            for g in group
                        )
                        / 1e6,
                        3,
                    )
                    for k in "setup alloc encode wait gpu read write peak storage".split()
                ],
            )
