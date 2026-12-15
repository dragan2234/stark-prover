"""Run soundcalc's DEEP-ALI formulas on the 061 configurations and print CSV.

soundcalc is pinned at commit aa654545cf8ce168d08a585a0e05876580e8bb21 and is
kept outside this repository. Run this script from outside the soundcalc
checkout, in isolated mode, passing the checkout as an argument:

    git clone https://github.com/ethereum/soundcalc /path/to/soundcalc
    git -C /path/to/soundcalc checkout aa654545cf8ce168d08a585a0e05876580e8bb21
    python3 -I scripts/security/soundcalc_check.py /path/to/soundcalc \
        > docs/results/061-soundcalc.csv

The output is checked against `stark_core::security` by
`cargo test -p stark-core --lib security`.

Each row is one term of one configuration and regime. `error` is the raw
error where soundcalc exposes it (batching, commit rounds, query phase) and is
empty for ALI and DEEP, whose raw errors soundcalc does not return. `bits` is
soundcalc's own floor(-log2(error)).
"""

import csv
import subprocess
import sys

EXPECTED = "aa654545cf8ce168d08a585a0e05876580e8bb21"

# label, extension k, log2 n, blowup b, queries q, grinding g, width w, constraints C, degree d
CONFIGS = [
    ("fib-n12-b4", 4, 12, 4, 32, 0, 2, 6, 1),
    ("fib-n12-b8", 4, 12, 8, 32, 0, 2, 6, 1),
    ("fib-n12-b16", 4, 12, 16, 32, 0, 2, 6, 1),
    ("fib-n12-b2", 4, 12, 2, 32, 0, 2, 6, 1),
    ("fib-n20-b4", 4, 20, 4, 32, 0, 2, 6, 1),
    ("vm-n12-b4", 4, 12, 4, 32, 0, 47, 85, 2),
    ("vm-n20-b4", 4, 20, 4, 32, 0, 47, 85, 2),
    ("fib-n12-b4-q100-g16", 4, 12, 4, 100, 16, 2, 6, 1),
    ("fib-n12-b4-k1", 1, 12, 4, 32, 0, 2, 6, 1),
    ("fib-n12-b2-k5", 5, 12, 2, 32, 0, 2, 6, 1),
    ("fib-n12-b4-k5", 5, 12, 4, 32, 0, 2, 6, 1),
    ("fib-n12-b8-k5", 5, 12, 8, 32, 0, 2, 6, 1),
    ("fib-n12-b16-k5", 5, 12, 16, 32, 0, 2, 6, 1),
    ("fib-n12-b32-k5", 5, 12, 32, 32, 0, 2, 6, 1),
]

FINAL_SIZE = 16  # StarkConfig::default().final_size


def main(root):
    head = subprocess.run(
        ["git", "-C", root, "rev-parse", "HEAD"], capture_output=True, text=True, check=True
    ).stdout.strip()
    if head != EXPECTED:
        sys.exit(f"soundcalc checkout is at {head}, expected {EXPECTED}")
    sys.path.insert(0, root)
    from soundcalc.circuits.deep_ali import DeepAliCircuit, DeepAliConfig
    from soundcalc.common.fields import BABYBEAR_P, BABYBEAR_TWO_ADICITY, FieldParams, _F
    from soundcalc.pcs.fri import FRI, FRIConfig
    from soundcalc.proxgaps.johnson_bound import JohnsonBoundRegime
    from soundcalc.proxgaps.unique_decoding import UniqueDecodingRegime

    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(["config", "k", "n", "blowup", "queries", "grinding", "width",
                  "constraints", "degree", "regime", "term", "error", "bits"])
    for label, k, log_n, b, q, g, w, c, d in CONFIGS:
        field = FieldParams(name=f"BabyBear^{k}", p=BABYBEAR_P, field_extension_degree=k,
                            F=_F(BABYBEAR_P, k), two_adicity=BABYBEAR_TWO_ADICITY)
        n = 1 << log_n
        size = n * b
        folds = max(size.bit_length() - 1 - (FINAL_SIZE.bit_length() - 1), 1)
        fri = FRI(FRIConfig(
            hash_size_bits=256, rho=1 / b, trace_length=n, field=field, batch_size=w + 1,
            power_batching=False, multilinear_batching=False, num_queries=q,
            FRI_folding_factors=[2] * folds, FRI_early_stop_degree=size >> folds,
            grinding_query_phase=g,
        ))
        circuit = DeepAliCircuit(DeepAliConfig(
            name=label, pcs=fri, field=field, num_constraints=c, AIR_max_degree=d, max_combo=2,
        ))
        levels = circuit.get_security_levels()
        row = [label, k, n, b, q, g, w, c, d]
        for regime in (UniqueDecodingRegime(field), JohnsonBoundRegime(field)):
            name = regime.identifier()
            errors = {"batching": fri._get_batching_error(regime),
                      "query phase": fri._get_query_phase_error(regime)}
            for i in range(folds):
                errors[f"commit round {i + 1}"] = fri._get_commit_phase_error(i, regime)
            for term, bits in levels[name].items():
                error = errors.get(term)
                out.writerow(row + [name, term, "" if error is None else repr(error), bits])
            if isinstance(regime, JohnsonBoundRegime):
                out.writerow(row + [name, "m", "", regime.get_m(1 / b, n)])


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: python3 -I soundcalc_check.py SOUNDCALC_CHECKOUT")
    main(sys.argv[1])
