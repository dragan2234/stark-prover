"""Experiment 003. Run sequentially on macOS from the repository root."""
import argparse
import csv
import json
import subprocess
from pathlib import Path

COLUMNS = ("rows,candidate,pair,position,variant,prove_ns,lde_ns,fft_ns,ifft_ns,setup_ns,"
           "trace_tree_ns,composition_ns,composition_tree_ns,fri_ns,verify_ns,"
           "proof_bytes,proof_blake3,peak_rss_bytes").split(",")


def schedule(phase, finalists):
    if phase == "pilot":
        for rep in range(4):
            yield "-", rep, "ABCDE" if rep % 2 == 0 else "EDCBA"
    else:
        for rep in range(11):
            # Reverse the whole block so O is equally often first and last.
            block = [("O", "O")] + [(v, "A"+v) for v in finalists]
            for candidate, order in (block if rep % 2 else reversed(block)):
                yield candidate, rep, order if rep % 2 else order[::-1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=["pilot", "paired", "micro"])
    parser.add_argument("finalists", nargs="*", choices=["B", "C", "D", "E"])
    parser.add_argument("--out", type=Path, default=Path("target/experiment-003"))
    args = parser.parse_args()
    if args.phase == "paired" and not args.finalists:
        parser.error("select at least one finalist")
    args.out.mkdir(exist_ok=True, parents=True)
    with Path("docs/experiments/001-baseline.csv").open() as stream:
        known = {int(r["rows"]): r["proof_blake3"] for r in csv.DictReader(stream)}
    build = subprocess.check_output(
        ["cargo", "bench", "--bench", "fft_experiment", "--no-run",
         "--message-format=json"], text=True)
    exe, = [r["executable"] for r in map(json.loads, build.splitlines())
            if r.get("target", {}).get("name") == "fft_experiment" and r.get("executable")]
    if args.phase == "micro":
        with (args.out / "003-micro.csv").open("w") as stream:
            subprocess.run([exe, "micro"], stdout=stream, check=True)
        return
    with (args.out / f"003-{args.phase}.csv").open("w", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(COLUMNS)
        for log in ([16] if args.phase == "pilot" else [12, 16, 18, 20]):
            n = 1 << log
            print(args.phase, n, flush=True)
            for candidate, rep, order in schedule(args.phase, args.finalists):
                for pos, variant in enumerate(order):
                    result = subprocess.run(["/usr/bin/time", "-l", exe, str(n), variant],
                                            capture_output=True, text=True)
                    if result.returncode:
                        raise RuntimeError(result.stderr)
                    rss, = [int(line.split()[0]) for line in result.stderr.splitlines()
                            if "maximum resident set size" in line]
                    metrics = result.stdout.strip().split(",")
                    if metrics[-1] != known[n]:
                        raise ValueError(f"Proof changed at {n} for {variant}")
                    writer.writerow([n, candidate, rep, pos, variant, *metrics, rss])
                    stream.flush()


if __name__ == "__main__":
    main()
