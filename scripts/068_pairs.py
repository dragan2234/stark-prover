#!/usr/bin/env python3
"""Experiment 068: alternating paired runs, one fresh process per measurement.

  068_pairs.py e2e BINDIR KIND SIZES MODES VARIANTS PAIRS REPEATS > out.csv
  068_pairs.py comp BINDIR LOG WIDTHS VARIANTS PAIRS > out.csv

BINDIR/VARIANT/{phase4,merkle_profile} come from scripts/068_build.sh. The
variant order rotates with the pair index, so each variant takes each position
equally often when PAIRS is a multiple of the variant count. One unrecorded
warmup process per (size, mode, variant) runs first. The swap guard aborts a
block that swaps out more than 4096 pages. Thermal state goes to stderr.
"""
import os, subprocess, sys

def swapouts():
    return int(subprocess.check_output(["vm_stat"], text=True).split("Swapouts:")[1].split(".")[0])

def memory():
    """Free pages and swap usage, for the record before every block."""
    pages = int(subprocess.check_output(["vm_stat"], text=True).split("Pages free:")[1].split(".")[0])
    swap = subprocess.check_output(["sysctl", "-n", "vm.swapusage"], text=True).strip()
    return f"free_pages={pages} {swap}", float(swap.split("used = ")[1].split("M")[0])

def thermal():
    return " ".join(subprocess.check_output(["pmset", "-g", "therm"], text=True).split())

def run(cmd):
    p = subprocess.Popen(cmd, stdout=subprocess.PIPE, text=True)
    lines = p.stdout.read().splitlines()
    _, status, usage = os.wait4(p.pid, 0)
    if status:
        raise RuntimeError((cmd, status))
    return lines, usage.ru_maxrss

mode, bindir = sys.argv[1], sys.argv[2]
if mode == "e2e":
    kind, sizes, modes, variants, pairs, repeats = sys.argv[3:9]
    variants = variants.split(",")
    print("pair,position,variant," + "kind,n,mode,rep,lde_ns,prove_ns,verify_ns,bytes,hashes,units_s,trace_lde_ns,composition_ns,commit_ns,fri_ns,fold_ns,encode_ns,rss_bytes", flush=True)
    for power in sizes.split(","):
        n = 1 << int(power)
        for m in modes.split(","):
            text, used = memory()
            print(f"# memory before {kind} {power} {m}: {text}", file=sys.stderr)
            print(f"# thermal before {kind} {power} {m}: {thermal()}", file=sys.stderr)
            limit = os.environ.get("P068_MAX_SWAP_MB")
            if limit and int(power) >= 20 and used > float(limit):
                print(f"# SKIPPED {kind} {power} {m}: swap used {used} MB > {limit} MB at block start", file=sys.stderr)
                continue
            start = swapouts()
            for v in variants:
                run([f"{bindir}/{v}/phase4", kind, str(n), m, "1"])
            for i in range(int(pairs)):
                order = variants[i % len(variants):] + variants[:i % len(variants)]
                for pos, v in enumerate(order):
                    lines, rss = run([f"{bindir}/{v}/phase4", kind, str(n), m, repeats])
                    for r in lines:
                        print(i, pos, v, r, rss, sep=",", flush=True)
                if swapouts() - start > 4096:
                    sys.exit("swap guard")
            print(f"# memory after {kind} {power} {m}: {memory()[0]}", file=sys.stderr)
            print(f"# thermal after {kind} {power} {m}: {thermal()}", file=sys.stderr)
else:
    log, widths, variants, pairs = sys.argv[3:7]
    variants = variants.split(",")
    print("pair,position,variant,component,width,rows,rep,ns", flush=True)
    for w in widths.split(","):
        for v in variants:
            run([f"{bindir}/{v}/merkle_profile", "18", w, "1"])
        for i in range(int(pairs)):
            order = variants[i % len(variants):] + variants[:i % len(variants)]
            for pos, v in enumerate(order):
                lines, _ = run([f"{bindir}/{v}/merkle_profile", log, w, "1"])
                for r in lines[1:]:
                    print(i, pos, v, r, sep=",", flush=True)
