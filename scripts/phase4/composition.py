import subprocess,os,sys,csv
writer=csv.writer(sys.stdout,lineterminator="\n")
writer.writerow("air,mode,rep,ns,output_bytes,pow,inv,mul,rss_bytes".split(","))
for kind in ["fib","vm"]:
    for mode in ["base","direct","batch"]:
        def run(binary):
            p=subprocess.Popen([binary,kind,mode],stdout=subprocess.PIPE,text=True)
            lines=p.stdout.read().splitlines()
            _,s,u=os.wait4(p.pid,0)
            assert s==0
            p.returncode=0
            return lines,u.ru_maxrss
        counts=run("target/p4/count")[0][-1].split(",")[2:]
        assert int(counts[-1])
        data,rss=run("target/release/examples/ext_composition")
        for i,line in enumerate(data):
            writer.writerow([kind,mode,i,*line.split(",")[:2],*counts,rss])
