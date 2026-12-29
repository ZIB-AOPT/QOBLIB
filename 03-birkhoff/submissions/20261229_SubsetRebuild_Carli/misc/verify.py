#!/usr/bin/env python3
"""Exact verifier for QOBLIB problem 03 solutions (standard library only, integer arithmetic).

    python verify.py <instances_dir> <submission_root>

Checks every <instance>_solution.json below <submission_root> against the matrix in the instance file: weights are positive
integers with sum equal to the scale, every permutation is valid and occurs once, and the weighted sum is exactly the matrix.
It also checks that "Best Objective Value" in the summary CSV is the number of terms.
"""
import csv
import json
import pathlib
import sys


def check(n, scale, matrix, weights, perms):
    if any(type(x) is not int for x in weights + perms):
        return "non-integer value"
    if len(perms) != n * len(weights):
        return "wrong number of permutation entries"
    if any(w <= 0 for w in weights) or sum(weights) != scale:
        return "weights are not positive or do not sum to the scale"
    rest, seen = list(matrix), set()
    for t, w in enumerate(weights):
        q = tuple(perms[t * n:(t + 1) * n])
        if sorted(q) != list(range(1, n + 1)):
            return f"term {t} is not a permutation"
        if q in seen:
            return f"term {t} repeats a permutation"
        seen.add(q)
        for row, col in enumerate(q):
            rest[row * n + col - 1] -= w
    return "the matrix is not reconstructed" if any(rest) else None


def main():
    instances = {}
    for f in pathlib.Path(sys.argv[1]).glob("*.json"):
        for v in json.loads(f.read_text(encoding="utf-8")).values():
            if isinstance(v, dict) and "id" in v:
                instances[v["id"]] = (v["n"], v["scale"], v["scaled_doubly_stochastic_matrix"])
    files = sorted(pathlib.Path(sys.argv[2]).rglob("*_solution.json"))
    bad = 0
    for f in files:
        name = f.name[: -len("_solution.json")]
        sol = next(iter(json.loads(f.read_text(encoding="utf-8")).values()))
        error = check(*instances[name], sol["weights"], sol["permutations"])
        with open(f.with_name(name + "_summary.csv"), encoding="utf-8", newline="") as g:
            row = next(csv.DictReader(g))
        if not error and (sol["id"] != name or row["Problem"] != name or int(row["Best Objective Value"]) != len(sol["weights"]) or sol["k"] != len(sol["weights"])):
            error = "id or number of terms does not match the summary"
        bad += bool(error)
        print(f"{name}: {error or 'OK, ' + str(len(sol['weights'])) + ' terms'}")
    print(f"{len(files) - bad} of {len(files)} solutions are exact")
    return 1 if bad or not files else 0


if __name__ == "__main__":
    sys.exit(main())
