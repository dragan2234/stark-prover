from stats import read, med

a = [r for r in read("021-isolated-rounds") if r["rep"] != "0"]
for l in ["ref", "early", "late", "pack"]:
    b = [r for r in a if r["label"] == l]
    print(
        l,
        *[
            round(
                med(
                    sum(
                        int(r["ns"])
                        for r in b
                        if r["stage"] == s and int(r["rep"]) == i
                    )
                    for i in range(1, 11)
                )
                / 1e6,
                4,
            )
            for s in ["tree", "fold", "terminal", "indices", "open"]
        ],
    )
for log in range(21, 4, -1):
    print(
        log,
        *[
            round(
                med(
                    int(r["ns"])
                    for r in a
                    if int(r["size"]) == 1 << log
                    and r["stage"] == "tree"
                    and r["label"] == l
                )
                / 1e6,
                4,
            )
            for l in ["ref", "early", "late", "pack"]
        ],
    )
