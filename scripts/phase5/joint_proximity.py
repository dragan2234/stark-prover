"""Exact rational upper bounds for the ideal interaction. No Rust execution."""
import argparse
import csv
from fractions import Fraction as F
from itertools import product
import sys

Q = 2013265921**4
WIDTHS = (2, 8, 16, 32, 43, 64, 128, 256)
SIZES = (4096, 65536, 262144, 1048576)
QUERIES = (32, 40, 48, 64, 80, 96, 128)
METHODS = ("phase4", "joint_only", "bciks_path", "gkl_projection", "elementary_path")


def upper(x):
    """Round upward to 60 decimal places and strip trailing zeros."""
    scale = 10**60
    a = -(-x.numerator * scale // x.denominator)
    return f"{a // scale}.{a % scale:060d}".rstrip("0").rstrip(".")


def terms(w, n, b, q, protocol, method):
    m = n * b
    rho = F(1, b)
    r = m.bit_length() - 5
    assert 16 << r == m and b <= 16 and m <= 2**27
    deep = int(protocol == 3)
    air = F(1, Q)
    if method in ("phase4", "joint_only"):
        t = (1 - 2 * rho) / 4
        if method == "phase4":
            t /= w + 1
            projection = F(1, Q)
        else:
            projection = F(m, Q)
        s = t / (1 + deep)
        d = 9 * s / (10 * r)
        assert 1 - 3 * s > rho and 1 - 2 * rho - 2 * t * (
            w + 1 if method == "phase4" else 1
        ) > d
        mask = F(deep, Q)
        folds = F(10 * r * r, Q)
    else:
        d = F(1, 2) - rho
        projection = F(m, Q)
        mask = deep * projection
        folds = F(m - 16, Q)
        if method == "gkl_projection":
            lam, h = F(n - 1, m), F(1, 16)
            assert 0 < lam and lam <= (1 - d - h)**3
            assert 27 * h**3 * lam <= 1
            projection = max(d * m / Q, 2 * (1 - lam) * m * w / (9 * lam * h**3 * Q))
        elif method == "elementary_path":
            d = min(d, (1 - rho) / 3)

            def cost(length):
                e = int(length * d)
                assert 3 * e < length * (1 - rho) + 1 and e + 1 < Q
                return F(e + 1, Q - 1)

            projection = cost(m)
            mask = deep * projection
            folds = sum(cost(m >> j) for j in range(1, r + 1))
        else:
            assert method == "bciks_path"
        assert 0 < d <= (1 - rho) / 2 and 1 - 2 * d >= 2 * rho
    query = (1 - d)**q
    total = min(F(1), air + projection + mask + folds + query)
    return d, air, projection, mask, folds, query, total


def generate():
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow("width,n,blowup,queries,protocol,method,scope,rounds,radius_exact,"
                 "air,projection,mask,folds,query,total".split(","))
    for w, n, b, q, protocol, method in product(
            WIDTHS, SIZES, (4, 8, 16), QUERIES, (2, 3), METHODS):
        d, *values = terms(w, n, b, q, protocol, method)
        scope = "within_default_cap" if n * b <= 2**22 else "math_only_above_default_cap"
        out.writerow([w, n, b, q, protocol, method, scope, (n*b).bit_length()-5,
                      str(d), *map(upper, values)])


def exhaustive():
    # All affine lines in the length-4 repetition code over F5, radius one.
    p = 5
    words = list(product(range(p), repeat=4))
    decoded = {}
    for word in words:
        for c in range(p):
            mask = sum(1 << i for i, x in enumerate(word) if x == c)
            if mask.bit_count() >= 3:
                assert word not in decoded
                decoded[word] = (c, mask)
    worst = 0
    for u in words:
        for v in words:
            common = decoded.get(u, (0, 0))[1] & decoded.get(v, (0, 0))[1]
            bad = 0
            for z in range(p):
                y = tuple((a + z*b) % p for a, b in zip(u, v))
                if y in decoded and (common.bit_count() < 3 or decoded[y][1] != common):
                    bad += 1
            assert bad <= 2
            worst = max(worst, bad)
    print("F5 ordered pairs", len(words)**2, "max bad draws", worst, "of", p)
    # Every subset of the 16 starting positions, including correlated paths.
    for bits in range(1 << 16):
        S = {i for i in range(16) if bits >> i & 1}
        for length in (8, 4, 2):
            assert 16 * len({i % length for i in S}) >= length * len(S)
        shifted = {(i + 4) % 16 for i in S}
        assert len(S & shifted) >= 2 * len(S) - 16
    print("path subsets", 1 << 16)
    for w, n, b, q, protocol in product(WIDTHS, SIZES, (4, 8, 16), QUERIES, (2, 3)):
        old, joint, path, gkl, elementary = [
            terms(w, n, b, q, protocol, method) for method in METHODS]
        assert path[-1] < joint[-1] < old[-1] <= 1
        assert path[0] == gkl[0] and elementary[-1] < old[-1]
        assert path == terms(2, n, b, q, protocol, "bciks_path")
    print("grid checks passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    if parser.parse_args().check:
        exhaustive()
    else:
        generate()
