"""Run the single-threaded macOS experiment from the repository root."""
import argparse
import csv
import json
import subprocess
from pathlib import Path

BATCHES = [64, 256, 1024, 4096, 16384, 65536]
COLUMNS = [
    "rows", "candidate", "pair", "position", "batch", "composition_ns",
    "prove_ns", "peak_rss_bytes", "inversions", "extra_muls", "proof_bytes",
    "proof_blake3",
]


def build_benchmark():
    build = subprocess.check_output(
        ["cargo", "bench", "--bench", "batch_inversion", "--no-run",
         "--message-format=json"], text=True
    )
    exe, = [
        obj["executable"] for obj in map(json.loads, build.splitlines())
        if obj.get("target", {}).get("name") == "batch_inversion"
        and obj.get("executable")
    ]
    return exe


def schedule(phase, n, candidates):
    # Pair zero is always a warmup. Each finalist has its own adjacent control.
    if phase == "paired":
        for rep in range(11):
            for candidate in candidates:
                order = [0, candidate] if rep % 2 else [candidate, 0]
                for pos, batch in enumerate(order):
                    yield candidate, rep, pos, batch
    else:
        options = [0] if phase == "baseline" else [0, *BATCHES, 4*n]
        for rep in range(4):
            for pos, batch in enumerate(options if rep % 2 == 0 else reversed(options)):
                yield batch, rep, pos, batch


def measure(exe, n, batch, expected):
    result = subprocess.run(
        ["/usr/bin/time", "-l", exe, str(n), str(batch)],
        capture_output=True, text=True
    )
    if result.returncode:
        raise RuntimeError(result.stderr)
    rss, = [int(line.split()[0]) for line in result.stderr.splitlines()
            if "maximum resident set size" in line]
    comp, total, length, digest = result.stdout.strip().split(",")
    if expected[n] != digest:
        raise ValueError(f"Proof differs from original at n={n}, batch={batch}")
    count = n * 4
    inversions = (count + batch - 1) // batch if batch else count
    return [comp, total, rss, inversions, 3*(count-inversions), length, digest]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=["baseline", "pilot", "paired"])
    parser.add_argument("sizes", type=int, nargs="*")
    parser.add_argument("--out", type=Path, default=Path("target/experiment-001"))
    args = parser.parse_args()
    if args.phase == "paired" and not args.sizes:
        parser.error("provide the batch sizes to compare")
    if any(x not in BATCHES for x in args.sizes):
        parser.error("unknown batch size")
    args.out.mkdir(parents=True, exist_ok=True)
    with Path("docs/experiments/001-baseline.csv").open() as file:
        digests = {int(r["rows"]): r["proof_blake3"] for r in csv.DictReader(file)}
    exe = build_benchmark()
    with (args.out / f"001-{args.phase}.csv").open("w", newline="") as file:
        writer = csv.writer(file, lineterminator="\n")
        writer.writerow(COLUMNS)
        for log in ([16] if args.phase == "pilot" else [12, 16, 18, 20]):
            n = 1 << log
            print(args.phase, n, flush=True)
            for candidate, rep, pos, batch in schedule(args.phase, n, args.sizes):
                result = measure(exe, n, batch, digests)
                writer.writerow([n, candidate, rep, pos, batch, *result])
                file.flush()


if __name__ == "__main__":
    main()
