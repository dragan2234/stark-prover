"""Summarize each capture without pooling cold and subsequent proofs."""
import csv
import sys
import statistics as st
from itertools import groupby

def key(r):
    return r["kind"],int(r["n"]),r["mode"],int(r["rep"])
for path in sys.argv[1:]:
    with open(path) as f:
        data=sorted(csv.DictReader(f),key=key)
    for group,rows in groupby(data,key):
        rows=list(rows)
        def med(k,d=1):
            return round(st.median(int(r[k])/d for r in rows),3)
        print(*group,len(rows),med("prove_ns",1e6),med("verify_ns",1e6),med("bytes"),med("hashes"),med("rss_bytes",2**20))
