"""Check durable study invariants from the repository root."""

import csv
import hashlib
import re
import subprocess
from collections import defaultdict
from pathlib import Path
from xml.etree import ElementTree


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f))


expected = {
    r["rows"]: r["proof_blake3"]
    for r in read(Path("docs/experiments/001-baseline.csv"))
}
results = Path("docs/results")
proofs = local = 0
locks = {}
for file in sorted(results.glob("*.csv")):
    if "profile" in file.stem:
        continue
    rows = read(file)
    assert rows, file
    if "capacity" in file.stem:
        assert len(rows) == 126 and all(r["digest"] == expected[r["n"]] for r in rows)
        continue
    if "kernels" in file.stem:
        assert len(rows) == 4 * 7 * 11
        continue
    blocks = defaultdict(list)
    for r in rows:
        assert None not in r and None not in r.values(), (file, r)
        key = (r["commit"], "winterfell" if r["variant"] == "winter" else "plonky3")
        if key not in locks:
            data = subprocess.check_output(
                ["git", "show", key[0] + ":comparisons/" + key[1] + "/Cargo.lock"]
            )
            locks[key] = hashlib.sha256(data).hexdigest()
        assert r["lock_sha256"] == locks[key], (file, key)
        if "digest" not in r:
            continue
        assert re.fullmatch("[0-9a-f]{64}", r["digest"])
        proofs += 1
        v = r["variant"]
        if not v.startswith("p3") and v != "winter":
            assert expected[r["n"]] == r["digest"], file
            local += 1
        if r["n"] == "1048576":
            blocks[int(r["rep"])].append((v, r["build"], r["threads"]))
    if any(x in file.stem for x in ("paired", "clean", "confirm")):
        assert sorted(blocks) == list(range(11)), file
        for i in range(1, 11):
            assert blocks[i] == blocks[i - 1][::-1], (file, i)

for path in results.glob("*.svg"):
    ElementTree.parse(path)
for path in [
    Path("README.md"),
    Path("RESEARCH_PROGRESS.md"),
    *Path("docs").rglob("*.md"),
]:
    for href in re.findall(r"\]\(([^ )]+)\)", path.read_text()):
        if "://" not in href:
            assert (path.parent / href.split("#")[0]).exists(), (path, href)
print(
    f"{proofs} proof records, {local} local digests, {len(locks)} pinned build graphs checked"
)
