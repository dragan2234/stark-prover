"""Measure actual backing capacities on an isolated copy without modifying the prover."""

import csv
import datetime
import os
import subprocess as sp
import tempfile
from pathlib import Path


def probe(root, module, before, expr):
    path = root / "src" / (module + ".rs")
    code = path.read_text()
    assert code.count(before) == 1, before
    path.write_text(code.replace(before, expr + "\n" + before))


revision = sp.check_output(["git", "rev-parse", "7c3a82a"], text=True).strip()
with Path("docs/experiments/001-baseline.csv").open() as stream:
    known = {int(r["rows"]): r["proof_blake3"] for r in csv.DictReader(stream)}
with tempfile.TemporaryDirectory(dir="target") as work:
    root = Path(work)
    archive = sp.check_output(["git", "archive", revision])
    sp.run(["tar", "xf", "-", "-C", work], input=archive, check=True)
    probe(
        root,
        "domain",
        "            for (row, &value) in rows.iter_mut().zip(&work) {",
        """
    if j==0{ eprintln!("CAP,trace,{},{}",columns[0].len(),columns.iter().map(|x|x.capacity()*size_of::<F>()).sum::<usize>());
    eprintln!("CAP,fft_twiddles,{},{}",d.size,plan.inverse.twiddle_bytes()+plan.forward.twiddle_bytes());
    eprintln!("CAP,lde_scratch,{},{}",d.size,work.capacity()*size_of::<F>()); }
    """,
    )
    probe(
        root,
        "merkle",
        "        Ok(Self {\n            rows,",
        """
    eprintln!("CAP,rows{W},{n},{}",rows.capacity()*size_of::<[F;W]>());
    eprintln!("CAP,digests{W},{n},{}",digests.capacity()*size_of::<Digest>());
    """,
    )
    probe(
        root,
        "composition",
        "        Ok(output)\n    }",
        """
    eprintln!("CAP,air_scratch,{},{}",rows.len(),(factors.capacity()*2+inverses.capacity()+scratch.capacity())*size_of::<F>());
    """,
    )
    project = root / "comparisons/plonky3"
    env = dict(os.environ, RUSTFLAGS="-C target-cpu=native")
    sp.run(
        ["cargo", "build", "--release", "--locked", "--features", "research"],
        cwd=project,
        env=env,
        check=True,
    )
    with open("docs/results/007-capacity.csv", "x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(
            ["utc", "source", "variant", "n", "component", "items", "bytes", "digest"]
        )
        for variant in ["serial", "m8", "m256"]:
            n = 1 << 20
            time = datetime.datetime.now(datetime.UTC).isoformat()
            run = sp.run(
                [project / "target/release/comparison", variant, str(n)],
                env=dict(env, STUDY=variant),
                text=True,
                capture_output=True,
                check=True,
            )
            digest = run.stdout.split(",")[4]
            assert digest == known[n]
            for line in run.stderr.splitlines():
                if line.startswith("CAP,"):
                    writer.writerow(
                        [time, revision, variant, n, *line.split(",")[1:], digest]
                    )
