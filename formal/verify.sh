#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

# Reject even unused placeholders and standalone axiom declarations in project sources.
python3 - <<'PY'
from pathlib import Path
import re

for path in Path(".").rglob("*.lean"):
    if ".lake" in path.parts:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if re.search(r"\b(sorry|admit|sorryAx|axiom|axioms)\b", line) and not line.startswith("#print axioms "):
            raise SystemExit(f"{path}:{number} contains a proof placeholder or axiom declaration")
PY
lake build
lake env lean Stark.lean
lake env lean Audit.lean
