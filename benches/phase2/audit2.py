"""Check Phase 2 capture structure, digests, sample counts and logical GPU sizes."""

from stats import root, read
from functools import cache
from xml.etree import ElementTree
import csv, subprocess, collections, hashlib


@cache
def lock(rev, path):
    return hashlib.sha256(
        subprocess.check_output(["git", "show", rev + ":" + path + "Cargo.lock"])
    ).hexdigest()


expected = {
    int(r["rows"]): r["proof_blake3"]
    for r in csv.DictReader(open("docs/experiments/001-baseline.csv"))
}
commits = set(subprocess.check_output(["git", "rev-list", "HEAD"], text=True).split())
totals = collections.Counter()
wide = {}
for file in sorted(root.glob("*.csv")):
    name = file.stem
    if name in ["021-profile-rounds", "021-profile-trees"]:
        continue
    records = read(name)
    for r in records:
        assert None not in r and None not in r.values(), (name, r)
        if "commit" in r:
            assert r["commit"] in commits
        if "lock" in r:
            path = "comparisons/plonky3/"
            if r["label"] == "winter":
                path = "comparisons/winterfell/"
            elif "rule" in r and not r["label"].startswith("p3"):
                path = ""
            assert lock(r["commit"], path) == r["lock"], (name, r["label"])
        if name.endswith("-trees"):
            n, b, f = [int(r[k]) for k in ("leaves", "block", "factor")]
            assert int(r["returned"]) == 32 * (2 * n // b - 1)
            assert int(r["output"]) == 32 * (2 * n // f - 1)
            assert int(r["input"]) == 4 * n * int(r["width"])
            assert int(r["dispatches"]) == (n // f).bit_length()
            totals["trees"] += 1
        elif "digest" in r:
            assert (
                len(r["digest"]) == 64 and int(r["bytes"]) > 0 and int(r["prove"]) > 0
            )
            if r["label"].startswith("p3") or r["label"] in ("winter", "small", "std"):
                totals["external"] += 1
            elif "rule" in r:
                key = (r["rule"], r["n"], r["width"])
                assert r["digest"] == wide.setdefault(key, r["digest"])
                totals["AIR2"] += 1
            else:
                assert expected.setdefault(int(r["n"]), r["digest"]) == r["digest"]
                totals["v1"] += 1
        elif name == "018-matrix":
            totals["matrix"] += 1
        elif name.endswith("-rounds"):
            totals["rounds"] += 1
    if name in ("024-A", "024-B"):
        for rep in range(1, 26):
            labels = [
                r["label"]
                for r in records
                if int(r["rep"]) == rep and r["proof"] == "0"
            ]
            order = ["small", "hybrid", "cpu", "std"]
            if (rep % 2 == 1) != (name == "024-B"):
                order.reverse()
            assert labels == order
        assert len(records) == 26 * 4 * 3
        assert len({(r["rep"], r["label"], r["proof"]) for r in records}) == len(
            records
        )
    if name == "024-controls":
        assert len(records) == 31 * 7
assert totals == dict(
    trees=14586, v1=2196, matrix=1233, rounds=1672, AIR2=958, external=509
)
charts = list((root / "charts").glob("*.svg"))
assert len(charts) == 11
for chart in charts:
    ElementTree.parse(chart)
print(dict(totals))
