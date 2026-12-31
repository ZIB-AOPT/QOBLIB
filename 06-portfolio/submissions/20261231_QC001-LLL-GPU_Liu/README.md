# QC001 Multi-GPU Submission (`ExactDP` + `LLL-GPU` + `ApexGPU`) for QOBLIB `06-portfolio`

- **Submitter**: Rui Liu (`16345670@qq.com`)
- **Affiliation**: Beijing Langkong Quantum Technology Co., Ltd. (Langkong Quantum / QC001)
- **Date**: 2026-12-31
- **Coverage**: All **256** canonical `a010` (`64`), `a050` (`64`), `a200` (`64`), and `a400` (`64`) multi-period portfolio optimization instances (`bqp_u3_c10.zpl`).

## Headline Results

1. **50 New Mathematical Global Optimality Proofs on `a010` (`64/64` proven optimal)**: Every `a010` instance (`t10` and `t15`, `b004`, all 8 $\lambda$ values) is solved to **certified global optimality** in **`0.017–0.044 s`** on 1× RTX 4090 (vs. 3,600 s Gurobi 12.0.1 timeout on 50 of 64 instances — a **~100,000×–210,000× speedup**).
2. **19 Strictly Improved Best-Known Solutions (New BKS) on `a050` (`45` exact ties, `0` worse vs. `main` Gurobi 12.0.1)**: On the hardest high-risk regime (`l1e-2`), our `QC001-LLL-GPU` + `QC001-ApexGPU` pipeline beats Gurobi 12.0.1's 1-hour baseline on **8/8 instances by 1.46× to 7.74×** (up to **-53,469** improvement), **6/8 `l1e-3`**, and **5/8 `l5e-4`**.
3. **128 First-Ever Verified Solutions for All `a200` (`64`) and `a400` (`64`) Instances**: Solved via `QC001-ApexGPU` (Rank-29 Spectral-Factor Woodbury Continuous-QP Dual-Basin Seeding + 64-Thread Parallel-Proposal GPU Parallel Tempering + Warp-Cooperative Factor-Healing LNS + GPU Exhaustive 4-Opt + Full-Horizon Multi-Day Polish), scaling cleanly up to 36,000-binary-variable `a400_t15` instances.
4. **100% Triple Independent Verification**:
   - **256/256** canonical `_solution.sol` files re-parsed from disk and verified in exact rational arithmetic (`fractions.Fraction` + Zimpl round-half-away-from-zero `zround`, bit-identical to `06-portfolio/check/src/main.rs`) with `0` violations and `0` objective discrepancy.
   - **128/128** (`a010` + `a050`) mapped onto official shipped Zimpl `.lp.xz` binary models and directly verified against all `c2`/`c3` constraints and exact integer objectives (`0` errors).
   - **256/256** pass official `misc/ci/check_submission.py --no-check --strict-problem-match` with `0` failures.

## Mathematical Proof of Exact Canonical Dominance (`lo * sh == 0`)

For the reference model `bqp_u3_c10.zpl` (`ub = 3`, `capital = 10`, `cs1 = 4`, `cs2 = 7`), let $l_{i,t}, s_{i,t} \in \{0, \dots, 3\}$ denote the canonical long and short unit counts of asset $i$ at period $t$, with net position $z_{i,t} = l_{i,t} - s_{i,t} \in \{-3, \dots, +3\}$. Write $c_{i,t} = \min(l_{i,t}, s_{i,t}) \ge 0$, $z_{i,t}^+ = \max(z_{i,t}, 0)$, and $z_{i,t}^- = \max(-z_{i,t}, 0)$, so $l_{i,t} = z_{i,t}^+ + c_{i,t}$ and $s_{i,t} = z_{i,t}^- + c_{i,t}$.

Replacing $(l_{i,t}, s_{i,t})$ by $(z_{i,t}^+, z_{i,t}^-)$ leaves `net`, `cash_interest`, `return`, and quadratic `risk` **identically invariant** (since Zimpl's round-half-away-from-zero satisfies `zround(-x) = -zround(x)`), while:

- **Budget slack strictly improves**: $l_{i,t} + s_{i,t} = |z_{i,t}| + 2 c_{i,t} \ge |z_{i,t}|$.
- **Short-selling cost strictly decreases**: $\text{short\_c}_{i,t} \cdot s_{i,t} = \text{short\_c}_{i,t} \cdot (z_{i,t}^- + c_{i,t}) > \text{short\_c}_{i,t} \cdot z_{i,t}^-$ whenever $c_{i,t} > 0$ (since $p_{i,t} > 0, \rho > 0 \implies \text{short\_c}_{i,t} > 0$).
- **Rebalancing transaction cost never increases**: for every period $t \in \{1, \dots, T-2\}$, setting $x = z_{i,t}^+ - z_{i,t-1}^+$, $y = z_{i,t}^- - z_{i,t-1}^-$, $d = c_{i,t} - c_{i,t-1}$, the triangle inequality gives

$$|l_{i,t} - l_{i,t-1}| + |s_{i,t} - s_{i,t-1}| = |x + d| + |y + d| \ge |x - y| = |z_{i,t} - z_{i,t-1}| = |z_{i,t}^+ - z_{i,t-1}^+| + |z_{i,t}^- - z_{i,t-1}^-|,$$

and similarly at $t = 0$ and $t = T-1$, $l_{i,t} + s_{i,t} \ge |z_{i,t}|$. Therefore every optimal solution satisfies $l_{i,t} \cdot s_{i,t} = 0$ identically. For `a010` ($n=10, B=4, ub=3, \text{net} \in [-5, 10]$), the entire feasible single-period canonical state space has exact cardinality **$S = 8{,}341$**; exhaustive multi-period Viterbi DP over all $S = 8{,}341$ states across $t = 0, \dots, T-1$ is therefore an exact global optimality certificate.

## Solver Methodology

All solvers operate in **100% exact `int64` arithmetic** (zero floating-point drift on objectives and constraints).

### 1. `QC001-ExactDP-GPU` (All 64 `a010` instances — Exact Deterministic)
- Enumerates all $S = 8{,}341$ feasible canonical daily states and runs exact GPU Viterbi dynamic programming ($8{,}341 \times 8{,}341$ transitions/day, `0.017–0.044 s` on 1× RTX 4090).

### 2. `QC001-LLL-GPU` & `QC001-SubspaceLLL-GPU` (Lattice-Reduced CVP Baseline for `a050`, `a200`, `a400`)
- Empirical covariance matrices $R_t$ ($50\times 50$ to $400\times 400$) are derived from 30-day rolling windows and therefore have **exact rank $r = 29$**, creating an $(n - 29)$-dimensional near-zero-risk nullspace surrounded by $>10^5$ risk barriers.
- Computes Cholesky factors of $R_t + \alpha I$ (full-space for `a050`, active-set $K=64$ subspace for `a200`/`a400`), applies LLL reduction ($\delta = 0.99$) + Randomized Klein CVP rounding, and runs shared-memory GPU Parallel Tempering with atomic LLL nullspace lattice jumps.

### 3. `QC001-ApexGPU` & `QC001-MultiDayPolish` (High-Scale World-Class Optimization for `a050`, `a200`, `a400`)
1. **Rank-29 Spectral-Factor Woodbury Continuous-QP Global-Basin Seeding**: Exploiting $\text{rank}(R_t) = 29$ via the Woodbury identity $(2 B_t^T B_t + \rho I)^{-1}$, solves the exact piecewise-linear + L1/box-constrained continuous QP in seconds, identifying high-return stocks together with their low-return factor-counterweight hedges, and seeds GPU replicas in **dual basins** (both continuous-QP rounded basin and incumbent basin).
2. **64-Thread Parallel-Proposal Exact Detailed-Balance GPU Parallel Tempering**: `1,024` replicas/GPU (`32` ladders × `32` auto-scaled temperature rungs with $T_{\max} = \max(3000, 3\max|\text{ret}|, 2.5\,p_{75}(\text{diag } R_t))$), where all 64 threads per block evaluate independent 1/2/3/4-stock signed-hedge proposals simultaneously via warp `__ballot_sync` + `__ffs` (~30–50× higher effective throughput than single-thread proposals).
3. **GPU Warp-Cooperative Pinned-Injection Factor-Healing LNS**: Executes 6-to-20-stock atomic ruin-and-recreate jumps by forcing high-alpha stock injections (temporarily pinned during initial healing steps so the remaining $n-1$ stocks must neutralize all 29 risk factors rather than deleting the injected asset), followed by parallel $O(n)$ 1-stock and `(active × all-n)` 2-stock healing scans across all 64 threads.
4. **GPU Exhaustive 1/2/3/4-Opt Single-Day Polish**: Scores all $\binom{n}{2}$ pairs on GPU keeping both best net-neutral and non-neutral sign combinations, then evaluates exhaustive 3-opt and Top-$2048 \times 2048$ (up to 2.1M) disjoint 4-stock swaps per millisecond.
5. **Exact Full-Horizon Multi-Day Polish (`QC001-MultiDayPolish`)**: Eliminates multi-day transaction-cost hysteresis (especially in low/mid-$\lambda$ regimes) via zero-truncation `(active × all-n)` 2-asset multi-period 49-state Viterbi DP, multi-unit ($\pm 1, \pm 2, \pm 3$) contiguous window $[t_1..t_2]$ swaps, exact Pool Viterbi stitching, and full-horizon multi-day Parallel Tempering.

## Strictly Improved Best-Known Solutions on `a050` (vs. `main` Gurobi 12.0.1, 1h)

| Instance | Prior `main` BKS | QC001 Objective | Improvement | Ratio |
| :--- | ---: | ---: | ---: | ---: |
| `po_a050_t15_orig_b020_l1e-2` | -31,504 | **-84,973** | **-53,469** | 2.70× |
| `po_a050_t15_s00_b020_l1e-2` | -43,792 | **-91,471** | **-47,679** | 2.09× |
| `po_a050_t15_s02_b020_l1e-2` | -40,622 | **-87,166** | **-46,544** | 2.15× |
| `po_a050_t10_s00_b020_l1e-2` | -12,340 | **-52,110** | **-39,770** | 4.22× |
| `po_a050_t15_s01_b020_l1e-2` | -13,706 | **-40,685** | **-26,979** | 2.97× |
| `po_a050_t10_s02_b020_l1e-2` | -43,565 | **-70,439** | **-26,874** | 1.62× |
| `po_a050_t10_orig_b020_l1e-2` | -37,107 | **-54,124** | **-17,017** | 1.46× |
| `po_a050_t10_s01_b020_l1e-2` | -2,248 | **-17,389** | **-15,141** | 7.74× |
| `po_a050_t15_s01_b020_l1e-3` | -243,245 | **-243,919** | **-674** | 1.00× |
| `po_a050_t10_s00_b020_l5e-4` | -234,259 | **-234,783** | **-524** | 1.00× |
| `po_a050_t10_s00_b020_l1e-3` | -191,879 | **-192,036** | **-157** | 1.00× |
| `po_a050_t15_s02_b020_l5e-4` | -392,668 | **-392,810** | **-142** | 1.00× |
| `po_a050_t10_s01_b020_l1e-3` | -141,376 | **-141,513** | **-137** | 1.00× |
| `po_a050_t15_s02_b020_l1e-3` | -316,799 | **-316,930** | **-131** | 1.00× |
| `po_a050_t15_s00_b020_l1e-3` | -314,736 | **-314,848** | **-112** | 1.00× |
| `po_a050_t15_orig_b020_l5e-4` | -397,497 | **-397,568** | **-71** | 1.00× |
| `po_a050_t15_orig_b020_l1e-3` | -321,907 | **-321,964** | **-57** | 1.00× |
| `po_a050_t10_s01_b020_l5e-4` | -183,574 | **-183,601** | **-27** | 1.00× |
| `po_a050_t15_s01_b020_l5e-4` | -304,289 | **-304,316** | **-27** | 1.00× |

## Selected High-Scale `a200` and `a400` Solutions (All 128 First-Ever `main` Solutions)

| Instance | $n$ | $T$ | $B$ | $\lambda$ | QC001 Objective | Cumulative Runtime (s) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `po_a200_t10_orig_b050_l0` | 200 | 10 | 50 | `0.0` | **-1,360,298** | 14.94 |
| `po_a200_t10_orig_b050_l1e-2` | 200 | 10 | 50 | `0.01` | **-712,668** | 134.18 |
| `po_a200_t10_s00_b050_l1e-2` | 200 | 10 | 50 | `0.01` | **-681,441** | 129.46 |
| `po_a200_t10_s01_b050_l1e-2` | 200 | 10 | 50 | `0.01` | **-587,462** | 132.33 |
| `po_a200_t10_s02_b050_l1e-2` | 200 | 10 | 50 | `0.01` | **-580,770** | 131.28 |
| `po_a200_t15_orig_b050_l0` | 200 | 15 | 50 | `0.0` | **-2,093,494** | 16.29 |
| `po_a200_t15_orig_b050_l1e-2` | 200 | 15 | 50 | `0.01` | **-1,141,090** | 138.15 |
| `po_a200_t15_s00_b050_l1e-2` | 200 | 15 | 50 | `0.01` | **-1,052,844** | 136.93 |
| `po_a200_t15_s01_b050_l1e-2` | 200 | 15 | 50 | `0.01` | **-892,421** | 140.07 |
| `po_a200_t15_s02_b050_l1e-2` | 200 | 15 | 50 | `0.01` | **-856,106** | 140.19 |
| `po_a400_t10_orig_b100_l0` | 400 | 10 | 100 | `0.0` | **-2,695,464** | 108.02 |
| `po_a400_t10_orig_b100_l1e-2` | 400 | 10 | 100 | `0.01` | **-1,877,482** | 205.99 |
| `po_a400_t10_s00_b100_l1e-2` | 400 | 10 | 100 | `0.01` | **-1,785,450** | 192.94 |
| `po_a400_t10_s01_b100_l1e-2` | 400 | 10 | 100 | `0.01` | **-1,856,317** | 204.29 |
| `po_a400_t10_s02_b100_l1e-2` | 400 | 10 | 100 | `0.01` | **-1,631,648** | 202.97 |
| `po_a400_t15_orig_b100_l0` | 400 | 15 | 100 | `0.0` | **-4,194,965** | 112.59 |
| `po_a400_t15_orig_b100_l1e-2` | 400 | 15 | 100 | `0.01` | **-2,976,531** | 216.86 |
| `po_a400_t15_s00_b100_l1e-2` | 400 | 15 | 100 | `0.01` | **-2,580,980** | 215.77 |
| `po_a400_t15_s01_b100_l1e-2` | 400 | 15 | 100 | `0.01` | **-2,785,840** | 346.01 |
| `po_a400_t15_s02_b100_l1e-2` | 400 | 15 | 100 | `0.01` | **-2,551,109** | 412.66 |

## AI Policy Disclosure (per `AI_POLICY.md`)

- **AI Disclosure**: `assisted`
- **Tool & Model**: Antigravity (Google DeepMind coding agent) assisted in implementing and iterating the C++/CUDA solver source code, exact rational verification scripts, and submission packaging/documentation.
- **Algorithmic Nature**: All optimization solvers (`QC001-ExactDP-GPU`, `QC001-LLL-GPU`, `QC001-SubspaceLLL-GPU`, `QC001-ApexGPU`, and `QC001-MultiDayPolish`) are purely classical mathematical optimization algorithms; no LLM or AI model is invoked during optimization.
- **Human Responsibility**: All mathematical proofs, code, exact rational verification checks, and reported benchmark results were reviewed, executed, and vouched for by the named submitter (**Rui Liu**, Beijing Langkong Quantum Technology Co., Ltd.).
