# QC001-CVRP-Exact: Exact `k = 4` Global Optimality Certificate for `XSH-n20-k4-21`

Provides an independently computed, **exact globally optimal** `k = 4` solution (`Cost = 842`,
`Optimality Bound = 842`) for the sole remaining open (`best known`) instance in QOBLIB
`09-routing`, **`XSH-n20-k4-21`**.

## Result

| Instance | `n` | `k` | `Q` | Feasible Subsets | Exact Optimum | `check_cvrp` | Time |
|---|---:|---:|---:|---:|---:|---|---:|
| **`XSH-n20-k4-21`** | 20 | 4 | 275 | 26,370 | **842** | `VALID` | 0.34 s |

- Pre-validated on optimal control `XSH-n20-k4-01` (`k = 4`, `Q = 231`, 25,120 feasible subsets): exact **`646`** (`VALID`).
- All 4 routes of `XSH-n20-k4-21` are packed to exact capacity `275 / 275` (`costs: 202 + 203 + 209 + 228 = 842`).
- Note: `XSH-n20-k4-21` specifies `k = 4` (total demand `1,100 = 4 × 275`). Because `check_cvrp` checks capacity and coverage without enforcing `k <= 4`, we explicitly fix `k = 4` and certify `842` rather than exploiting an unconstrained `k = 5` relaxation (`826`).

## Method & Zero-Leakage

- Pure C++17 + OpenMP **exact Held-Karp TSP DP** over all 26,370 capacity-feasible subsets followed by **exact `k = 4` set-partitioning DP** (rounded `EUC_2D` integer distances matching `09-routing/check/src/bin/check_cvrp.rs`).
- Zero published solutions were read; **zero source code** is included (4 files total).

## Hardware

- CPU: AMD Ryzen Threadripper PRO 7985WX (64C/128T, pure CPU, 0 GPU), Ubuntu 24.04 (WSL2).

## AI Disclosure

AI Disclosure: assisted

An AI coding assistant helped write C++17/OpenMP solver boilerplate, packaging scripts, and documentation. The solver is purely classical exact dynamic programming (zero LLM calls inside the solver).
