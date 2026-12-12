"""Experiment 002. Run sequentially on macOS from the repository root."""
import argparse
import csv
import json
import subprocess
from pathlib import Path

COLUMNS = ("rows,candidate,pair,position,variant,composition_ns,prove_ns,lde_ns,"
           "trace_tree_ns,composition_tree_ns,fri_ns,proof_bytes,proof_blake3,"
           "peak_rss_bytes,domain_pows,inversions,field_muls,extra_heap_bytes").split(",")


def operations(n, variant):
    """Source-level counts, including squarings and Fermat inversion."""
    def cost(exp):
        return exp.bit_length() + exp.bit_count()

    count = 4*n
    inv = count if variant == "O" else count // 1024
    # Domain iteration, denominator, inverse factors, six quotients and weights.
    common = (1+2+7+6+12)*count + inv*cost(2013265919) + 3*(count-inv)
    extra = {
        "O": count*(cost(n)+cost(n-1)),
        "A": count*(cost(n)+cost(n-1)),
        "B": 2*cost(n-1)+2+2*count,
        "C": 2*cost(n-1)+2+4+count,
        "D": 2*cost(n)+4+6*count,
    }
    return [2*count if variant in "OA" else 2, inv, common+extra[variant],
            16 if variant in "CD" else 0]


def schedule(phase, finalists):
    if phase == "pilot":
        for rep in range(4):
            yield "-", rep, "ABCD" if rep % 2 == 0 else "DCBA"
    else:
        for rep in range(11):
            # Reverse the whole block so O is equally often first and last.
            block = [("O", "O")] + [(v, "A"+v) for v in finalists]
            for candidate, order in (block if rep % 2 else reversed(block)):
                yield candidate, rep, order if rep % 2 else order[::-1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=["pilot", "paired"])
    parser.add_argument("finalists", nargs="*", choices=["B", "C", "D"])
    parser.add_argument("--out", type=Path, default=Path("target/experiment-002"))
    args = parser.parse_args()
    if args.phase == "paired" and not args.finalists:
        parser.error("select at least one finalist")
    args.out.mkdir(exist_ok=True, parents=True)
    with Path("docs/experiments/001-baseline.csv").open() as stream:
        known = {int(r["rows"]): r["proof_blake3"] for r in csv.DictReader(stream)}
    build = subprocess.check_output(
        ["cargo", "bench", "--bench", "domain_powers", "--no-run",
         "--message-format=json"], text=True)
    exe, = [r["executable"] for r in map(json.loads, build.splitlines())
            if r.get("target", {}).get("name") == "domain_powers" and r.get("executable")]
    with (args.out / f"002-{args.phase}.csv").open("w", newline="") as stream:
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
                    writer.writerow([n, candidate, rep, pos, variant, *metrics, rss,
                                     *operations(n, variant)])
                    stream.flush()


if __name__ == "__main__":
    main()
