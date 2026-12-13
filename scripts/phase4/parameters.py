"""Conditional terms, never a security-level estimator."""
import csv
from math import ceil, log2
import sys

p=2013265921
w=csv.writer(sys.stdout,lineterminator="\n")
w.writerow("degree,blowup,queries,target,field_bits,ideal_exact_bad_bits,rate_proxy_bits,proxy_queries_needed,one_bad_position_bits".split(","))
for degree in [1,2,4,6]:
    for b in [2,4,8,16]:
        m=4096*b
        r=int(log2(m//16))
        for q in [32,48,64,96]:
            for target in [80,96,100,128]:
                bits=degree*log2(p)
                w.writerow([degree,b,q,target,bits,bits-log2(r+2),q*log2(b),ceil(target/log2(b)),-q*log2(1-1/m)])
