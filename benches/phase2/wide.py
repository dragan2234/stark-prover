import csv, datetime, os, re, subprocess as sp, sys, hashlib
from pathlib import Path

root = Path("docs/results/phase2")
rev = sp.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
rust = sp.check_output(["rustc", "-V"], text=True).strip()
lock = hashlib.sha256(Path("Cargo.lock").read_bytes()).hexdigest()
name, logs, widths, count, *cases = sys.argv[1:]
f = open(root / (name + ".csv"), "x", buffering=1)
w = csv.writer(f, lineterminator="\n")
w.writerow(
    "utc,commit,rust,lock,n,domain,width,rule,threads,rep,pos,label,rss,helper,gpu,trace,prove,lde,commit_ns,composition,fri,open,verify,bytes,digest".split(
        ","
    )
)
for log in logs.split(","):
    n = 1 << int(log)
    for width in map(int, widths.split(",")):
        if n * width > 2**23:
            continue
        for rule in ["fib", "quad"]:
            expected = None
            for rep in range(int(count) + 1):
                for pos, label in enumerate(cases[:: 1 if rep % 2 == 0 else -1]):
                    env = {
                        k: v
                        for k, v in os.environ.items()
                        if not k.startswith("P2_") and k != "STARK_METAL_HELPER"
                    }
                    env.update(
                        RAYON_NUM_THREADS="8",
                        STUDY="m8pool",
                        P2_SMALL=str(int("old" not in label)),
                        P2_BLOCK="64" if "64" in label else "8",
                        P2_COLUMNS=str(int("col" in label)),
                    )
                    if label.startswith("gpu"):
                        env.update(
                            STUDY="gpu",
                            STARK_METAL_HELPER=str(
                                Path("target/phase-metal").resolve()
                            ),
                            P2_CHUNK="262144",
                            P2_FUSE="4",
                            P2_REUSE="1",
                            P2_DIRECT="1",
                            P2_METRICS="1",
                        )
                    stamp = datetime.datetime.now(datetime.UTC).isoformat()
                    r = sp.run(
                        [
                            "/usr/bin/time",
                            "-l",
                            *(
                                ["target/p3study", label]
                                if label.startswith("p3")
                                else ["target/release/examples/wide"]
                            ),
                            str(n),
                            str(width),
                            rule,
                        ],
                        capture_output=True,
                        text=True,
                        env=env,
                    )
                    if r.returncode:
                        raise RuntimeError(r.stderr)
                    rss = re.search(r"(\d+)\s+maximum resident", r.stderr)[1]
                    trees = [
                        s.split(",")
                        for s in r.stderr.splitlines()
                        if s.startswith("TREE,")
                    ]
                    helper, gpu = [
                        max([int(t[i]) for t in trees], default=0) for i in (10, 16)
                    ]
                    row = r.stdout.strip().split(",")
                    expected = expected or row[-1]
                    assert label.startswith("p3") or expected == row[-1]
                    w.writerow(
                        [
                            stamp,
                            rev,
                            rust,
                            (
                                hashlib.sha256(
                                    Path("comparisons/plonky3/Cargo.lock").read_bytes()
                                ).hexdigest()
                                if label.startswith("p3")
                                else lock
                            ),
                            n,
                            4 * n,
                            width,
                            rule,
                            8,
                            rep,
                            pos,
                            label,
                            rss,
                            helper,
                            gpu,
                            *row,
                        ]
                    )
        print(log, width, flush=True)
