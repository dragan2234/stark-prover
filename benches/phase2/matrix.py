import datetime, csv, subprocess as sp, re

rev = sp.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
f = open("docs/results/phase2/018-matrix.csv", "x", buffering=1)
w = csv.writer(f, lineterminator="\n")
w.writerow("utc,commit,n,width,rss,operation,backend,iteration,ns".split(","))
for log in [20, 14, 10, 12, 16, 18, 22, 11, 13, 15, 17, 19, 21]:
    for width in [1, 2, 4, 8, 16, 32, 64]:
        n = 1 << log
        if width * n > max(n, 2**21):
            continue
        stamp = datetime.datetime.now(datetime.UTC).isoformat()
        r = sp.run(
            [
                "/usr/bin/time",
                "-l",
                "target/pserial",
                "matrix",
                str(n),
                str(width),
                "11" if log == 20 and width == 1 else "2",
            ],
            capture_output=True,
            text=True,
        )
        if r.returncode:
            raise RuntimeError(r.stderr)
        rss = re.search(r"(\d+)\s+maximum resident", r.stderr)[1]
        for line in r.stdout.splitlines():
            w.writerow([stamp, rev, n, width, rss, *line.split(",")])
    print(log, flush=True)
