"""Validate Experiment 003 data and render its Markdown measurement tables."""
from collections import defaultdict
import csv
from pathlib import Path
from statistics import median
import sys

from run_fft import schedule

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("docs/experiments")
sizes = [4096, 65536, 262144, 1048576]
lengths = [1 << k for k in range(10, 23, 2)]
finalists = ["C", "E"]


def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream))


def table(title, labels):
    print(f"\n### {title}\n")
    print("| " + " | ".join(labels) + " |")
    print("|" + " ---: |"*len(labels))


def series(rows, key, divisor=1e6):
    return [float(row[key])/divisor for row in rows]


def mid(rows, key):
    return median(series(rows, key+"_ns"))


def stats(values, places=3):
    return f"{median(values):.{places}f} [{min(values):.{places}f}, {max(values):.{places}f}]"


def micro():
    groups = defaultdict(list)
    rows = read(root / "003-micro.csv")
    assert len(rows) == len(lengths)*2*7*4
    for row in rows:
        n = int(row["length"])
        v = row["variant"]
        assert n in lengths and v in "ABCDE"
        assert int(row["temporary_vectors"]) == (4*n-4 if v == "A" else 0)
        assert int(row["twiddle_bytes"]) == (4*(n-1) if v in "CE" else 0)
        if int(row["rep"]):
            groups[n,row["direction"],v,row["plan"]].append(row)
    for direction in ["fft","ifft"]:
        table(direction.upper()+" standalone medians",
              ["Length","Variant","Plan","Setup ms","Transform ms","Total ms","ns / element","ns / butterfly"])
        for n in lengths:
            for v in "ABCDE":
                for mode in (["cold","reused"] if v in "CE" else ["cold"]):
                    g = groups[n,direction,v,mode]
                    assert [int(r["rep"]) for r in g] == [1,2,3]
                    print(f"| {n:,} | {v} | {mode} | {mid(g,'setup'):.5f} | {mid(g,'transform'):.4f} | "
                          f"{mid(g,'total'):.4f} | {median(series(g,'ns_per_element',1)):.2f} | "
                          f"{median(series(g,'ns_per_butterfly',1)):.3f} |")
    table("Per-transform work and storage", ["Length","Recursive calls","A temporary vectors",
          "Butterflies","A copied MiB","A extra MiB","Table MiB","Bit reversal ms","% of E reused FFT"])
    for n in lengths:
        k=n.bit_length()-1
        g=groups[n,"fft","E","reused"]
        t=mid(g,"bit_reverse")
        print(f"| {n:,} | {2*n-1:,} | {4*n-4:,} | {n*k//2:,} | {4*n*(k+1)/2**20:.4f} | "
              f"{8*n/2**20:.4f} | {4*(n-1)/2**20:.4f} | {t:.4f} | {100*t/mid(g,'transform'):.1f}% |")


def proof_rows(phase):
    known = {int(r["rows"]): (r["proof_bytes"], r["proof_blake3"])
             for r in read(Path("docs/experiments/001-baseline.csv"))}
    expected = [(n, c, i, pos, v) for n in ([65536] if phase == "pilot" else sizes)
                for c, i, order in schedule(phase, finalists) for pos, v in enumerate(order)]
    groups = defaultdict(list)
    for row, (n,c,i,pos,v) in zip(read(root / f"003-{phase}.csv"), expected, strict=True):
        assert (int(row["rows"]),row["candidate"],int(row["pair"]),int(row["position"]),
                row["variant"]) == (n,c,i,pos,v)
        assert (row["proof_bytes"],row["proof_blake3"]) == known[n]
        assert int(row["peak_rss_bytes"]) > 0
        if i:
            groups[n,c,v].append(row)
    return groups


def proof():
    pilot=proof_rows("pilot")
    g=proof_rows("paired")
    labels=["Setup","Forward","Inverse","LDE","Prove","Verify","RSS MiB"]
    def stages(key):
        return " | ".join([f"{mid(key,k):.4f}" for k in ["setup","fft","ifft","lde","prove","verify"]]
                          +[f"{median(series(key,'peak_rss_bytes',2**20)):.2f}"])
    table("Pilot medians at 65,536 rows",["Method"]+labels)
    for v in "ABCDE":
        print(f"| {v} | {stages(pilot[65536,'-',v])} |")
    table("End-to-end medians",["Rows","Method"]+labels+["Proof bytes"])
    for n in sizes:
        for c,v in [("O","O"),("C","A"),("C","C"),("E","A"),("E","E")]:
            name=f"A for {c}" if v=="A" else v
            r=g[n,c,v]
            print(f"| {n:,} | {name} | {stages(r)} | {int(r[0]['proof_bytes']):,} |")
    for metric,label in [("lde_ns","LDE"),("prove_ns","Proving")]:
        table(label+" paired improvements",["Rows","Change","Control ms","Candidate ms","Saved ms","Speedup","Reduction %","Wins / 10"])
        for n in sizes:
            for v in finalists:
                for ref in ("A","O") if metric=="prove_ns" else ("A",):
                    x=series(g[n,v,"A"] if ref=="A" else g[n,"O","O"],metric)
                    y=series(g[n,v,v],metric)
                    savings=[a-b for a,b in zip(x,y)]
                    ratio=median(a/b for a,b in zip(x,y))
                    reductions=[100*(1-b/a) for a,b in zip(x,y)]
                    print(f"| {n:,} | {ref} → {v} | {stats(x)} | {stats(y)} | {median(savings):.3f} | "
                          f"{ratio:.3f}× | {stats(reductions,2)} | {sum(t>0 for t in savings)} |")
    table("Amdahl comparison",["Rows","Method","Transforms / A LDE","A LDE / A prove","Predicted prove ms","Actual ms","Predicted speedup","Actual speedup"])
    for n in sizes:
        for v in finalists:
            a,z=g[n,v,'A'],g[n,v,v]
            ld,base=mid(a,'lde'),mid(a,'prove')
            predicted=base-ld+mid(z,'lde')
            actual=mid(z,'prove')
            print(f"| {n:,} | {v} | {100*(mid(a,'fft')+mid(a,'ifft'))/ld:.2f}% | {100*ld/base:.2f}% | "
                  f"{predicted:.3f} | {actual:.3f} | {base/predicted:.3f}× | {base/actual:.3f}× |")
    table("Largest-workload stage medians",["Method","LDE","Trace tree","Composition","Composition tree","FRI","Prove"])
    for v in "OCE":
        print(f"| {v} | "+" | ".join(f"{mid(g[sizes[-1],v,v],k):.3f}" for k in
            ["lde","trace_tree","composition","composition_tree","fri","prove"])+" |")


if __name__ == "__main__":
    micro()
    proof()
