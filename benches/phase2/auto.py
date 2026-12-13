"""Proof-level selector. Interpolate the measured cost of each backend."""

from stats import read, med, root
from time import perf_counter_ns
import sys, subprocess, csv, functools
from schedule import plan

cases = {
    "scalar": "serial:pserial:1:1:BLOCK=8:SMALL=1",
    "cpu": "m8pool:phase:8:1:SMALL=1",
    "hybrid": "gpu:phase:8:1:FUSE=4:REUSE=1:DIRECT=1:SMALL=1",
    "metal": "gpu1:phase:1:1:FUSE=4:REUSE=1:DIRECT=1:SMALL=1",
}


def case(label, log):
    v = cases[label]
    if label in ("hybrid", "metal"):
        v += f":LOG={log}:PLAN=" + ",".join(map(str, plan(log, 192)))
    return label + ":" + v


def measure(name, logs, reps):
    for log in logs:
        subprocess.run(
            [
                sys.executable,
                "benches/phase2/run.py",
                f"019-{name}{log}",
                str(reps),
                str(log),
                *[case(l, log) for l in cases],
            ],
            check=True,
        )


train = [12, 16, 20]
test = [14, 17, 18]


def load(logs):
    return [
        r
        for log in logs
        for r in read("019-" + ("train" if log in train else "test") + str(log))
        if int(r["rep"])
    ]


def aggregate(a):
    return {
        (int(r["n"]), r["label"]): tuple(
            med(int(t[k]) for t in a if t["n"] == r["n"] and t["label"] == r["label"])
            for k in ["prove", "rss"]
        )
        for r in a
    }


@functools.cache
def costs():
    return aggregate(load(train))


def predict(n, label):
    a = costs()
    i = 16 if n >= 65536 else 12
    x = 1 << i
    return tuple(
        u + (v - u) * (n - x) / (15 * x) for u, v in zip(a[x, label], a[x * 16, label])
    )


def select(n, threads=8, budget=512, warm=False):
    def estimate(l):
        t, r = predict(n, l)
        if l in ("cpu", "hybrid") and threads < 8 or r > budget * 2**20:
            return float("inf")
        return t - (35000000 if warm and l in ("hybrid", "metal") else 0)

    k = min(cases, key=estimate)
    return k if estimate(k) < float("inf") else None


cached = functools.lru_cache(maxsize=64)(select)
if __name__ == "__main__":
    if len(sys.argv) > 1:
        measure("train", [12, 16], 10)
        measure("train", [20], 1)
        measure("test", test, 10)
    a = aggregate(load(test))
    print(
        "calibration process seconds",
        sum(float(r["real"]) for i in train for r in read("019-train" + str(i))),
    )
    static = next(
        (
            1 << i
            for i in train
            if costs()[1 << i, "hybrid"][0] < costs()[1 << i, "cpu"][0]
        ),
        1 << 30,
    )
    with open(root / "019-decisions.csv", "w") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(
            "n,method,chosen,predicted,actual,oracle,regression_percent,selection_ns".split(
                ","
            )
        )
        for log in test:
            n = 1 << log
            for name, fn in [
                ("fixed", lambda n: "hybrid"),
                ("static", lambda n: "hybrid" if n >= static else "cpu"),
                ("model", select),
                ("cached", cached),
            ]:
                label = fn(n)
                t = perf_counter_ns()
                for _ in range(10000):
                    fn(n)
                duration = (perf_counter_ns() - t) / 10000
                oracle = min(a[n, l][0] for l in cases)
                actual = a[n, label][0]
                row = [
                    n,
                    name,
                    label,
                    int(predict(n, label)[0]),
                    actual,
                    oracle,
                    round((actual / oracle - 1) * 100, 2),
                    int(duration),
                ]
                print(*row)
                w.writerow(row)
