# QC001-MIS-CPU: Parallel Kernelization + Bitset ILS + BLS + Clique-CSP for `07-independentset`

Independently computed and verified solutions for all **11 open QOBLIB `07-independentset`**
instances (**0 `NEW_BKV`**, **9 `TIE_BKV`**, **2 below BKV** vs `main` `5538450`).
Every solution is verified `VALID` by the official `07-independentset/check` Rust checker and
`misc/ci/check_submission.py --strict-problem-match`.

## Method Summary

- **Exact ReduMIS Kernelization**: degree-0, degree-1, degree-2 simplicial/vertex folding, and closed-neighborhood domination (`socfb-haverford76`: `1446->1278, +47`; `socfb-trinity100`: `2613->2356, +85`).
- **Bitset `(1,2+)`-swap ILS & BLS**: L3-resident 64-bit adjacency masks, exact `(1,2)`-swap scans, configuration checking, tabu tenures, and adaptive breakout perturbations.
- **Automatic Clique-CSP**: adjacency-driven greedy clique cover + parallel dynamic pair-weight tabu/breakout local search for tight clique-partitioned graphs (`frb53-24-1`, `frb100-40`).
- Pre-validated on optimal controls `C125-9=34 [0.00s]` and `brock200-2=12 [0.01s]` (both `VALID`).
- **Zero leakage, zero source code** (34 files total: 11 × `{solution.sol, summary.csv, objective_time_series.json}` + `README.md`).

## Hardware

- CPU: AMD Ryzen Threadripper PRO 7985WX (64C/128T, up to 112 threads used, 0 GPU), Ubuntu 24.04 (WSL2).

## Full 11-Instance Scoreboard

| Instance | `n` | `m` | `main` BKV | Ours | Diff | Status | Engine |
|---|---:|---:|---:|---:|---:|---|---|
| C4000-5 | 4000 | 3997732 | 18 | **18** | +0 | TIE_BKV | ils_0 |
| C500-9 | 500 | 12418 | 57 | **57** | +0 | TIE_BKV | ils_0 |
| R_1000_005_1 | 1000 | 24670 | 117 | **117** | +0 | TIE_BKV | ils_2 |
| R_500_005_1 | 500 | 6256 | 91 | **91** | +0 | TIE_BKV | ils_0 |
| frb100-40 | 4000 | 572774 | 97 | **96** | -1 | BELOW_BKV | bls_21 |
| frb53-24-1 | 1272 | 94227 | 53 | **52** | -1 | BELOW_BKV | ils_0 |
| hamming10-4 | 1024 | 89600 | 40 | **40** | +0 | TIE_BKV | ils_0 |
| keller6 | 3361 | 1026582 | 59 | **59** | +0 | TIE_BKV | ils_0 |
| socfb-haverford76 | 1446 | 59589 | 282 | **282** | +0 | TIE_BKV | ils_0 |
| socfb-trinity100 | 2613 | 111996 | 499 | **499** | +0 | TIE_BKV | ils_0 |
| sorrell7 | 2048 | 39424 | 198 | **198** | +0 | TIE_BKV | bls_5 |

## AI Disclosure

AI Disclosure: assisted

An AI coding assistant helped write C++17/OpenMP solver boilerplate, scheduling/packaging
scripts, and documentation. All solver algorithms are purely classical combinatorial optimization
(zero LLM calls inside the solver).
