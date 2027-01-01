# QC001-SteinerCPU: Exact Dreyfus-Wagner + PathFinder + Cluster ALNS for `04-steiner`

Independent solutions for all **14 open QOBLIB `04-steiner`** Node-Disjoint Steiner Tree Packing
instances (1 strictly improved world record **`NEW_BKV`** + 13 exact **`TIE_BKV`**, **0 `WORSE`**).
Every solution is verified `VALID` by the official `04-steiner/check` Rust checker and
`misc/ci/check_submission.py --strict-problem-match`.

## Headline Results (vs `main` `5538450`)

- **14 / 14 `check_steiner VALID`** (0 overlaps, all terminals connected, exact unit-weight edge costs).
- **1 `NEW_BKV`**: **`stp_s070_l4_t6_h0_rs97531`**: **`374`** (improves `main` BKV `375` by **`-1`**, isolated exact DW lower bound `LB = 371`).
- **13 / 14 `TIE_BKV`**, **0 `WORSE`**.
- Pre-validated on 4 proven-optimal controls (`stp_s003_l1_t2_h0_rs97531=4 [0.00s]`, `stp_s020_l2_t3_h2_rs24098=228 [1.47s]`, `stp_s020_l3_t3_h2_rs24098=355 [0.34s]`, `stp_s030_l2_t3_h1_rs97531=389 [4.51s]` — **4/4 exact optimal**).

## Zero-Leakage & Independence

- Only `arcs.dat` and `terms.dat` were checked out and read by the solver.
- `sol.txt`, `solutions/`, and `submissions/` were **never** checked out or read.
- **Zero source code** or build artifacts are included in this submission directory.

## Method Summary

- **Exact single-net vertex-weighted Dreyfus-Wagner DP** (`|T_k| <= 7`): exact unit-weight cost via `c(v)=1` free, `c(t)=0` terminal, subtracting `c(m)` on merges.
- **PathFinder negotiated congestion**: adaptive vertex history `h[v]` and ramping present penalty `p` with Ruin-and-Negotiate chain pushes.
- **Pure tie-break staircase sampling**: tiny noise `<= 9e-4` samples distinct exact-optimal 3D grid trees without adding detour cost.
- **Spatial touching-cluster `m`-net ALNS (`m = 2..min(K,7)`)**: BFS net clusters, exact 1-net DW polish, and plateau moves.

## Hardware

- CPU: AMD Ryzen Threadripper PRO 7985WX (64C/128T, up to 112 threads used)
- GPU: None (pure CPU)
- Software: Ubuntu 24.04 (WSL2), GCC C++17 (`-O3 -fopenmp -march=native`)

## Full 14-Instance Scoreboard

| Instance | `V` | `E` | `K` | `main` BKV | Ours | Diff | Isolated `LB` | Status |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| stp_s020_l2_t3_h3_rs97531 | 800 | 1830 | 12 | 363 | **363** | +0 | 339 | TIE_BKV |
| stp_s020_l2_t4_h0_rs24098 | 800 | 1920 | 6 | 189 | **189** | +0 | 180 | TIE_BKV |
| stp_s020_l3_t4_h0_rs24098 | 1200 | 3080 | 11 | 344 | **344** | +0 | 325 | TIE_BKV |
| stp_s020_l4_t3_h3_rs37235 | 1590 | 4088 | 14 | 390 | **390** | +0 | 364 | TIE_BKV |
| stp_s020_l4_t4_h0_rs24098 | 1600 | 4240 | 7 | 228 | **228** | +0 | 216 | TIE_BKV |
| stp_s020_l5_t3_h3_rs24098 | 1997 | 5298 | 11 | 296 | **296** | +0 | 278 | TIE_BKV |
| stp_s020_l5_t4_h0_rs24098 | 2000 | 5400 | 8 | 242 | **242** | +0 | 230 | TIE_BKV |
| stp_s030_l3_t4_h0_rs24098 | 2700 | 7020 | 6 | 304 | **304** | +0 | 296 | TIE_BKV |
| stp_s030_l4_t4_h0_rs97531 | 3600 | 9660 | 12 | 480 | **480** | +0 | 461 | TIE_BKV |
| stp_s050_l2_t3_h1_rs97531 | 5000 | 12060 | 11 | 834 | **834** | +0 | 819 | TIE_BKV |
| stp_s050_l2_t4_h1_rs97531 | 5000 | 12060 | 11 | 756 | **756** | +0 | 740 | TIE_BKV |
| stp_s050_l3_t6_h2_rs97531 | 7500 | 19300 | 3 | 343 | **343** | +0 | 337 | TIE_BKV |
| stp_s060_l3_t4_h1_rs123 | 10800 | 28312 | 3 | 321 | **321** | +0 | 317 | TIE_BKV |
| stp_s070_l4_t6_h0_rs97531 | 19600 | 53340 | 3 | 375 | **374** | -1 | 371 | NEW_BKV |

## AI Disclosure

AI Disclosure: assisted

An AI coding assistant helped write C++17/OpenMP solver boilerplate, scheduling/packaging
scripts, and documentation. All solver algorithms are purely classical combinatorial optimization
(zero LLM calls inside the solver). Every solution was generated independently and verified
by the official `04-steiner/check` Rust checker and `misc/ci/check_submission.py`.
