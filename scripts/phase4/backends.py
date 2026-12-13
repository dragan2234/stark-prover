"""Secondary macOS comparison. Caller builds the pinned adapters first."""
import csv
import os
from pathlib import Path
import subprocess
import sys

target = Path("target/p4").resolve()
writer = csv.writer(sys.stdout, lineterminator="\n")
writer.writerow("kind,n,pair,order,system,rep,trace_ns,prove_ns,verify_ns,bytes,rss_bytes,lde_ns,commit_ns,composition_ns,fri_ns,encode_ns".split(","))


def swapouts():
    return int(subprocess.check_output(["vm_stat"], text=True).split("Swapouts:")[1].split(".")[0])


def sample(kind, n, name):
    env = {k:v for k,v in os.environ.items()
           if not k.startswith("P2_") and k not in ("STUDY","STARK_METAL_HELPER")}
    env.update(RAYON_NUM_THREADS="8", PHASE4_THREADS="8")
    if name in ("p3small", "winter"):
        cmd = [target/name, name, str(n)]
    else:
        backend, mode = name.split("-")
        env.update(STUDY="m8pool", P2_SMALL="1")
        if backend == "gpu":
            env.update(STUDY="gpu", STARK_METAL_HELPER=str(target/"helper"),
                       P2_REUSE="1", P2_DIRECT="1", P2_CHUNK="262144", P2_FUSE="4")
        cmd = [target/"pool", kind, str(n), mode, "2"]
    p = subprocess.Popen(cmd, env=env, stdout=subprocess.PIPE, text=True)
    lines = p.stdout.read().splitlines()
    _, status, usage = os.wait4(p.pid,0)
    p.returncode = os.waitstatus_to_exitcode(status)
    if status or not lines:
        raise RuntimeError((cmd, status))
    for line in lines:
        v = line.split(",")
        if name in ("p3small","winter"):
            yield [0,*v[:4],usage.ru_maxrss,"","","","",""]
        else:
            yield [v[3],"",v[5],v[6],v[7],usage.ru_maxrss,v[4],v[12],v[11],v[13],v[15]]


for kind, logs in [("fib",[12,16,18,20]), ("vm",[8,10,12,14,16,18])]:
    names = ["cpu-legacy","cpu-extmp"]
    if kind == "fib":
        names += ["gpu-legacy","gpu-extmp","p3small","winter"]
    for log in logs:
        start = swapouts()
        for pair in range(int(sys.argv[1])+1):
            for j,name in enumerate(names if pair%2==0 else names[::-1]):
                for row in sample(kind,1<<log,name):
                    writer.writerow([kind,1<<log,pair,j,name,*row])
                    sys.stdout.flush()
                if swapouts()-start>4096:
                    sys.exit("swap guard")
        print(kind,log,file=sys.stderr)
