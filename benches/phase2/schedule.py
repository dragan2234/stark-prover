"""Pareto dynamic program. Values in bytes and estimated ns."""

import sys


def plan(log, budget, cache=False):
    n = 4 << log
    # Reserve for trace, retained rows, input encoding, allocator, proof and plans.
    cap = budget * 2**20 - 34 * n - 12 * 2**20
    frontier = {0: (0, [])}
    for w, m in [(2, n), (1, n)] + [(3, 1 << j) for j in range(log + 1, 4, -1)]:
        nxt = {}
        q = 96 if w == 2 else 64
        for k in range(min(8, m.bit_length() - 1) + 1):
            b = 1 << k
            dig = 32 * (2 * m // b - 1)
            gpu = 16384 <= m <= 4194304
            build = 5.5 * m + 0.32 * 4 * w * m + 0.55 * dig if gpu else 180 * m
            cost = build + q * 30 * (m.bit_length() - 1)
            extra = 0
            for j in range(k):
                bins = m >> j
                unique = bins * (1 - (1 - 1 / bins) ** q)
                cost += (unique if cache else q) * 110 * ((2 << j) - 1)
                if cache:
                    extra += 64 * min(q, bins)
            for memory, (v, blocks) in frontier.items():
                size = memory + dig + extra
                if size <= cap and (size not in nxt or nxt[size][0] > cost + v):
                    nxt[size] = (cost + v, blocks + [b])
        frontier = {}
        best = float("inf")
        for size, item in sorted(nxt.items()):
            if item[0] < best:
                frontier[size] = item
                best = item[0]
    if not frontier:
        return None
    return min(frontier.values())[1]


if __name__ == "__main__":
    import subprocess

    for log in [20, 18, 16, 12]:
        cases = (
            ["full:gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1:BLOCK=1"] if log == 20 else []
        )
        for budget in [128, 192, 256, 384, 512, 768]:
            a = plan(log, budget)
            print(log, budget, a, flush=True)
            if a:
                cases.append(
                    f"b{budget}:gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1:LOG={log}:PLAN="
                    + ",".join(map(str, a))
                )
        for cache in [0, 1]:
            a = plan(log, 192, bool(cache))
            if a:
                cases.append(
                    f"c{cache}:gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1:CACHE={cache}:LOG={log}:PLAN="
                    + ",".join(map(str, a))
                )
        fixed = [
            "ref:gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1",
            "low:gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1:BLOCK=256",
        ]
        if len(sys.argv) > 1:
            if sys.argv[1] == "pilot":
                reps = 0
            elif log in (20, 18):
                reps = 10
                cases = cases[-2:]
            else:
                continue
            subprocess.run(
                [
                    sys.executable,
                    "benches/phase2/run.py",
                    "017-" + sys.argv[1] + str(log),
                    str(reps),
                    str(log),
                    *fixed,
                    *cases,
                ],
                check=True,
            )
