#!/usr/bin/env python3
"""Experiment 066: proof size and time of `deep` and `ood` on the same statements.

Usage: python3 scripts/066_overhead.py > docs/results/066-overhead.csv
Needs target/release/stark4 and target/release/vm (cargo build --release).
Five runs per cell; prove and verify are separate processes, so each time
includes process start-up. Times are wall-clock seconds.
"""
import os, statistics, subprocess, sys, tempfile, time

P = 2013265921
RUNS = 5
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
STARK4 = os.path.join(ROOT, "target/release/stark4")
VM = os.path.join(ROOT, "target/release/vm")


def fib_final(n):
    a, b = 1, 1
    for _ in range(n - 1):
        a, b = b, (a + b) % P
    return a, b


def vm_case(loops):
    src = open(os.path.join(ROOT, "examples/programs/fibonacci.asm")).read()
    src = src.replace("SET R2, 10", f"SET R2, {loops}")
    path = os.path.join(tempfile.mkdtemp(), f"fib{loops}.asm")
    open(path, "w").write(src)
    out = subprocess.run([VM, "run", path], capture_output=True, text=True, check=True).stdout
    kv = dict(line.split("=") for line in out.split())
    regs = ",".join(kv[f"R{i}"] for i in range(8))
    return path, kv["steps"], regs


def timed(cmd):
    t = time.perf_counter()
    subprocess.run(cmd, check=True, capture_output=True)
    return time.perf_counter() - t


cases = []
for n in (1024, 4096, 16384):
    a, b = fib_final(n)
    cases.append((f"fib{n}", ["fib", str(n), "1", "1", str(a), str(b)]))
for loops in (10, 1000):
    path, steps, regs = vm_case(loops)
    cases.append((f"vm_loops{loops}", ["vm", path, steps, "0,0,0,0,0,0,0,0", regs]))

print("statement,mode,proof_bytes,prove_s_median,prove_s_min,prove_s_max,verify_s_median,verify_s_min,verify_s_max")
for name, args in cases:
    for mode in ("deep", "ood"):
        f = os.path.join(tempfile.mkdtemp(), "p.bin")
        pr = [timed([STARK4, "prove", mode, f, *args]) for _ in range(RUNS)]
        vr = [timed([STARK4, "verify", mode, f, *args]) for _ in range(RUNS)]
        size = os.path.getsize(f)
        print(f"{name},{mode},{size},{statistics.median(pr):.4f},{min(pr):.4f},{max(pr):.4f},"
              f"{statistics.median(vr):.4f},{min(vr):.4f},{max(vr):.4f}", flush=True)
