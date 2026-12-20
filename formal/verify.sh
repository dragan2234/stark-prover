#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

# Reject even unused placeholders and standalone axiom declarations in project sources.
python3 - <<'PY'
from pathlib import Path
import re

names = []
for path in Path(".").rglob("*.lean"):
    if ".lake" in path.parts:
        continue
    source = path.read_text()
    declarations = re.findall(r"^theorem (\w+)", source, re.M)
    reports = re.findall(r"^#print axioms Stark\.(\w+)", source, re.M)
    if sorted(declarations) != sorted(reports):
        raise SystemExit(f"Missing or stale axiom reports in {path}")
    names.extend(declarations)
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if re.search(r"\b(sorry|admit|sorryAx|axiom|axioms)\b", line) and not line.startswith("#print axioms "):
            raise SystemExit(f"{path}:{number} contains a proof placeholder or axiom declaration")
audit = re.findall(r"``Stark\.(\w+)", Path("Audit.lean").read_text())
if sorted(audit) != sorted(names) or len(set(names)) < 121:
    raise SystemExit("The compiled theorem audit and source declarations differ")
PY
lake build
lake env lean Stark.lean
lake env lean Audit.lean
lake env lean AirChecks.lean
