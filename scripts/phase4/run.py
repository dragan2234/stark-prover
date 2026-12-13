"""macOS, fresh process per variant. Example: python3 scripts/phase4/run.py fib 12,16 legacy,ext 2 2"""
import os
import subprocess
import sys

kind, powers, modes, pairs, repeats = sys.argv[1:]
assert sys.platform == "darwin"
names = modes.split(",")
print("pair,order,kind,n,mode,rep,lde_ns,prove_ns,verify_ns,bytes,hashes,units_s,trace_lde_ns,composition_ns,commit_ns,fri_ns,fold_ns,encode_ns,rss_bytes", flush=True)


def swapouts():
    return int(subprocess.check_output(["vm_stat"], text=True).split("Swapouts:")[1].split(".")[0])


for power in powers.split(","):
    n = 1 << int(power)
    start = swapouts()
    for i in range(int(pairs)):
        for j, mode in enumerate(names if i%2 == 0 else names[::-1]):
            p = subprocess.Popen([os.getenv("P4_BINARY","target/release/examples/phase4"),kind,str(n),mode,repeats],stdout=subprocess.PIPE,text=True)
            lines = p.stdout.read().splitlines()
            _, status, usage = os.wait4(p.pid, 0)
            p.returncode = os.waitstatus_to_exitcode(status)
            if status or len(lines) != int(repeats):
                raise RuntimeError((power, i, mode, status))
            for row in lines:
                print(i,j,row,usage.ru_maxrss,sep=",",flush=True)
            if swapouts()-start > 4096:
                sys.exit("swap guard")
