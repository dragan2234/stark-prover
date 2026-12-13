"""NAME blocks logs case...  case = label[:study:binary:workers:repeat:key=value...]"""

import csv, datetime, hashlib, os, re, subprocess as sp, sys
from pathlib import Path

out = Path("docs/results/phase2")
out.mkdir(exist_ok=True)
name, reps, logs, *cases = sys.argv[1:]
known = {
    int(r["rows"]): r["proof_blake3"]
    for r in csv.DictReader(open("docs/experiments/001-baseline.csv"))
}


def cmd(*a):
    return sp.check_output(a, text=True).strip()


commit = cmd("git", "rev-parse", "HEAD")
rust = cmd("rustc", "-V")


def table(s, cols):
    f = open(out / (name + s + ".csv"), "x", buffering=1)
    w = csv.writer(f, lineterminator="\n")
    w.writerow(("n,rep,pos,label," + cols).split(","))
    return w


w = table(
    "",
    "utc,commit,rust,lock,case,threads,domain,width,rss,real,user,sys,proof,trace,prove,verify,bytes,digest,lde,trace_tree,composition,composition_tree,fri,fft,ifft",
)
g = table(
    "-trees",
    "request,leaves,width,block,factor,dispatches,shared,input,output,returned,peak,setup,alloc,encode,wait,gpu,storage,read,write",
)
rounds = None
for log in logs.split(","):
    n = 1 << int(log)
    for rep in range(int(reps) + 1):
        for pos, case in enumerate(
            cases[:: 1 if (rep + int(name == "024-B" and rep > 0)) % 2 == 0 else -1]
        ):
            label, *spec = case.split(":")
            v, b, h, count, *opts = spec or ["gpu", "phase", "8", "1"]
            env = {
                k: t
                for k, t in os.environ.items()
                if not k.startswith("P2_")
                and k not in ["METAL_RUN", "STARK_METAL_HELPER"]
            }
            if v.startswith("gpu"):
                env.update(
                    STARK_METAL_HELPER=str(
                        Path(
                            "target/history-metal"
                            if b == "history"
                            else "target/phase-metal"
                        ).resolve()
                    ),
                    P2_METRICS="1",
                )
            if not spec:
                factor = int(label[1:]) if label[1:].isdigit() else 1
                opts = [
                    f"FUSE={factor}",
                    f"BLOCK={1 if label == 'full' else max(8, factor)}",
                ]
            for item in opts:
                key, value = item.split("=")
                env["P2_" + key] = value
            if "P2_ROUNDS" in env:
                env.pop("P2_METRICS", None)
            env.update(STUDY=v, RAYON_NUM_THREADS=h, P2_REPEAT=count)
            stamp = datetime.datetime.now(datetime.UTC).isoformat()
            r = sp.run(
                ["/usr/bin/time", "-l", "target/" + b, v, str(n)],
                env=env,
                text=True,
                capture_output=True,
            )
            if r.returncode:
                raise RuntimeError(r.stderr)
            rss = re.search(r"(\d+)\s+maximum resident", r.stderr)[1]
            times = re.search(
                r"([\d.]+) real\s+([\d.]+) user\s+([\d.]+) sys", r.stderr
            ).groups()
            key = [n, rep, pos, label]
            lock = hashlib.sha256(
                Path(
                    "comparisons/"
                    + ("winterfell" if v == "winter" else "plonky3")
                    + "/Cargo.lock"
                ).read_bytes()
            ).hexdigest()
            rev = commit
            if b in ("old", "history"):
                rev = cmd("git", "rev-parse", "b9326d5" if b == "old" else "139d3d7")
                lock = hashlib.sha256(
                    sp.check_output(
                        ["git", "show", rev + ":comparisons/plonky3/Cargo.lock"]
                    )
                ).hexdigest()
            assert len(r.stdout.splitlines()) == int(count)
            for i, line in enumerate(r.stdout.splitlines()):
                row = line.split(",")
                if v != "winter" and not v.startswith("p3"):
                    assert row[4] == known.setdefault(n, row[4]), row
                w.writerow(
                    key
                    + [
                        stamp,
                        rev,
                        rust,
                        lock,
                        case,
                        h,
                        2 * n if v.startswith("p3") else 4 * n,
                        2,
                        rss,
                        *times,
                        i,
                        *row,
                    ]
                )
            for j, line in enumerate(
                t for t in r.stderr.splitlines() if t.startswith("TREE,")
            ):
                g.writerow(key + [j, *line.split(",")[1:]])
            for line in r.stderr.splitlines():
                if line.startswith("FRI,"):
                    if rounds is None:
                        rounds = table("-rounds", "size,stage,ns")
                    rounds.writerow(key + line.split(",")[1:])
        print(log, rep, flush=True)
