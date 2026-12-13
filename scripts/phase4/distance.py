"""Conservative conditional bound in the interactive model, no FS conversion."""
import csv
import sys
from math import log2

Q=2013265921**4
w=csv.writer(sys.stdout,lineterminator="\n")
w.writerow("width,n,blowup,queries,deep,rounds,delta,algebra,query,upper".split(","))
for width in [2,43]:
    for n in [4096,262144,1048576]:
        for b in [4,8,16]:
            if n*b>2**22:
                continue
            r=int(log2(n*b//16))
            for deep in [0,1]:
                t=(1-2/b)/(4*(width+1))
                s=t/(1+deep)
                delta=9*s/(10*r)
                algebra=(2+deep+10*r*r)/Q
                assert 1-3*s>1/b and 1-2*t*(width+1)-2/b>delta
                for q in [32,64,128,256]:
                    query=(1-delta)**q
                    w.writerow([width,n,b,q,deep,r,delta,algebra,query,min(1,query+algebra)])
