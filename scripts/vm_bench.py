"""macOS release benchmark. Run from repository root, redirect stdout to CSV."""
import os
import subprocess
import sys

binary = "target/release/examples/vm_bench"


def swapouts():
    stats = subprocess.check_output(["vm_stat"], text=True)
    return int(stats.split("Swapouts:")[1].strip().split(".")[0])


def observation(kind, rows):
    read, write = os.pipe()
    pid = os.posix_spawn(binary, [binary, kind, str(rows)], os.environ,
                         file_actions=[(os.POSIX_SPAWN_DUP2, write, 1)])
    os.close(write)
    with os.fdopen(read) as stream:
        data = stream.read().strip()
    _, status, usage = os.wait4(pid, 0)
    if status or not data:
        raise RuntimeError((kind, rows, status))
    return f"{data},{usage.ru_maxrss}"


if sys.platform != "darwin":
    sys.exit("RSS units and swap guard require macOS")
print("pair,order,kind,vm_rows,iterations,instructions,rows,width,constraints,"
      "interpreter_ns,trace_ns,lde_ns,commit_ns,composition_ns,fri_ns,prove_ns,"
      "verify_ns,proof_bytes,instructions_per_s,ns_per_iteration,ns_per_row,rss_bytes")
for power in map(int, sys.argv[1:] or [8, 10, 12, 14, 16]):
    rows = 1 << power
    start = swapouts()
    for pair in range(6):
        for order, kind in enumerate(("fib", "vm") if pair % 2 else ("vm", "fib")):
            data = observation(kind, rows)
            print(f"{pair},{order},{data}", flush=True)
            if swapouts() - start > 4096:
                sys.exit("Stopped because system swapouts rose by over 4096 pages")
    print(f"{rows} rows completed", file=sys.stderr)
