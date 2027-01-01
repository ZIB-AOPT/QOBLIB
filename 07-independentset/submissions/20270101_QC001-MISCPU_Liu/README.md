# QC001-MIS-CPU: Parallel Kernelization + Bitset ILS + BLS + NuMVC for `07-independentset`

Independently computed and verified solutions for all **11 open QOBLIB `07-independentset`**
instances (**0 `NEW_BKV`**, **11 `TIE_BKV`**, **0 below BKV** vs `main` `5538450`).
Every solution is verified `VALID` by the official `07-independentset/check` Rust checker and
`misc/ci/check_submission.py --strict-problem-match`.

## Method Summary

- **Exact ReduMIS Kernelization**: degree-0, degree-1, degree-2 simplicial/vertex folding, and closed-neighborhood domination (`socfb-haverford76`: `1446->1278, +47`; `socfb-trinity100`: `2613->2356, +85`).
- **Bitset `(1,2+)`-swap ILS & BLS**: L3-resident 64-bit adjacency masks, exact `(1,2)`-swap scans, configuration checking, tabu tenures, and adaptive breakout perturbations.
- **Exact-Scan NuMVC**: Minimum Vertex Cover formulation (`C = V \ S`) with cache-contiguous `cover_dscore`, configuration checking, last-added tabu, and high-threshold dynamic edge weighting (`thr=0.5*n, rho=0.25..0.30, pr=0.005`), hitting `frb53-24-1=53` (28.05s) and `frb100-40=97` (67.15s).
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
| frb100-40 | 4000 | 572774 | 97 | **97** | +0 | TIE_BKV | numvc_97 |
| frb53-24-1 | 1272 | 94227 | 53 | **53** | +0 | TIE_BKV | numvc_107 |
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
