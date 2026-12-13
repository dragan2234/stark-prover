"""Serial macOS process driver. NAME reps logs variant[:binary[:threads]] ..."""

import csv
import datetime
import hashlib
import os
import re
import subprocess as sp
import sys
from pathlib import Path

name, reps, logs, *cases = sys.argv[1:]
with open("docs/experiments/001-baseline.csv") as stream:
    known = {int(r["rows"]): r["proof_blake3"] for r in csv.DictReader(stream)}


def cmd(*a):
    return sp.check_output(a, text=True).strip()


commit = cmd("git", "rev-parse", "HEAD")
rust = cmd("rustc", "-V")
lock = hashlib.sha256(Path("comparisons/plonky3/Cargo.lock").read_bytes()).hexdigest()
micro = "micro" in name
cols = (
    "op,iteration,ours,ns"
    if micro
    else "trace,prove,verify,bytes,digest,lde,trace_tree,composition,composition_tree,fri,fft,ifft"
)
with open("docs/results/" + name + ".csv", "x") as f:
    w = csv.writer(f, lineterminator="\n")
    w.writerow(
        (
            "utc,commit,compiler,lock_sha256,build,variant,n,domain,threads,rep,position,rss,real,user,sys,"
            + cols
        ).split(",")
    )
    for log in logs.split(","):
        n = 1 << int(log)
        for rep in range((int(reps) if n == 1048576 else min(1, int(reps))) + 1):
            for pos, case in enumerate(cases[:: 1 if rep % 2 == 0 else -1]):
                v, b, h = (
                    (case + ":" + os.getenv("BUILD", "native") + ":1").split(":")[:3]
                    if ":" not in case
                    else case.split(":")
                )
                for op in (
                    os.environ["OPS"].split(",")
                    if os.getenv("OPS")
                    else (
                        ["fft", "ifft", "lde", "coset"]
                        + (
                            ["add", "sub", "mul", "inv", "batch", "tree"]
                            if n == 1048576
                            else []
                        )
                    )
                    if micro
                    else [""]
                ):
                    stamp = datetime.datetime.now(datetime.UTC).isoformat()
                    r = sp.run(
                        ["/usr/bin/time", "-l", "target/" + b, v, str(n)]
                        + ([op] if op else []),
                        env=dict(
                            os.environ,
                            RAYON_NUM_THREADS=h,
                            STUDY=v,
                            METAL_RUN=f"{v}-{n}-{rep}-{pos}",
                        ),
                        text=True,
                        capture_output=True,
                        check=False,
                    )
                    if r.returncode:
                        raise RuntimeError(r.stderr)
                    rss = re.search(r"(\d+)\s+maximum resident", r.stderr)[1]
                    times = re.search(
                        r"([\d.]+) real\s+([\d.]+) user\s+([\d.]+) sys", r.stderr
                    ).groups()
                    for line in r.stdout.splitlines():
                        row = line.split(",")
                        if not micro and v != "winter" and not v.startswith("p3"):
                            assert row[4] == known[n], row
                        rev, graph = commit, lock
                        if b == "old":
                            rev = cmd("git", "rev-parse", "b9326d5")
                            graph = hashlib.sha256(
                                sp.check_output(
                                    [
                                        "git",
                                        "show",
                                        rev + ":comparisons/plonky3/Cargo.lock",
                                    ]
                                )
                            ).hexdigest()
                        if v == "winter":
                            graph = hashlib.sha256(
                                Path("comparisons/winterfell/Cargo.lock").read_bytes()
                            ).hexdigest()
                        w.writerow(
                            [
                                stamp,
                                rev,
                                rust,
                                graph,
                                b,
                                v,
                                n,
                                n * (2 if v in ("p3", "p3small") else 4),
                                h,
                                rep,
                                pos,
                                rss,
                                *times,
                                *row,
                            ]
                        )
                    f.flush()
                    if not micro:
                        print(n, rep, case, row[1], rss, flush=True)
                    if "PROFILE" in r.stderr:
                        with open(
                            "docs/results/" + name + "-profile.csv", "a"
                        ) as stream:
                            stream.writelines(
                                l + "\n"
                                for l in r.stderr.splitlines()
                                if l.startswith("PROFILE")
                            )
