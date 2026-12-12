import csv
import statistics
import sys
from collections import defaultdict

for stem in sys.argv[1:]:
    rss = defaultdict(dict)
    with open("docs/results/" + stem + "-profile.csv") as f:
        rows = list(csv.reader(f))
    for _, tag, op, n, peak, storage in rows:
        v, size, rep, pos = tag.split("-")
        if int(size) == 1048576 and int(rep):
            rss[v][rep] = max(int(peak) / 2**20, rss[v].get(rep, 0))
    for v, r in rss.items():
        print(stem, v, statistics.median(r.values()))
