import csv
import datetime
import os
import re
import subprocess as sp
from pathlib import Path

os.environ["STARK_METAL_HELPER"] = str(Path("target/metal-study").resolve())
commit = sp.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
with open("docs/results/012-kernels.csv", "x") as f:
    w = csv.writer(f, lineterminator="\n")
    w.writerow(
        [
            "utc",
            "commit",
            "rss_parent",
            "op",
            "n",
            "rep",
            "cpu",
            "wall",
            "setup",
            "allocation",
            "encode",
            "wait",
            "gpu",
            "bytes",
        ]
    )
    for op in range(4):
        for log in [10, 12, 14, 16, 18, 20, 22]:
            stamp = datetime.datetime.now(datetime.UTC).isoformat()
            p = sp.run(
                [
                    "/usr/bin/time",
                    "-l",
                    "target/release/examples/metal",
                    str(op),
                    str(1 << log),
                ],
                text=True,
                capture_output=True,
                check=False,
            )
            if p.returncode:
                raise RuntimeError(p.stderr)
            rss = re.search(r"(\d+)\s+maximum resident", p.stderr)[1]
            for line in p.stdout.splitlines():
                w.writerow([stamp, commit, rss, *line.split(",")])
            f.flush()
            print(op, log, flush=True)
