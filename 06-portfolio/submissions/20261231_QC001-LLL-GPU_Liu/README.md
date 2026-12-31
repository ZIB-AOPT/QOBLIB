# QC001 Multi-GPU Submission for QOBLIB `06-portfolio` (All 256 `a010` / `a050` / `a200` / `a400` Instances)

- **Submitter**: Rui Liu (`16345670@qq.com`)
- **Affiliation**: Beijing Langkong Quantum Technology Co., Ltd. (Langkong Quantum / QC001)
- **Date**: 2026-12-31
- **Coverage**: All **256** canonical multi-period portfolio optimization instances across `a010` (`64`), `a050` (`64`), `a200` (`64`), and `a400` (`64`) under the exact reference model `bqp_u3_c10.zpl`.

## Headline Results (**197 New QOBLIB Leaderboard Records**, `0` Worse)

1. **50 New Mathematical Global Optimality Proofs on `a010` (`64/64` proven optimal)**:
   Every `a010` instance (`t10`/`t15`, `b004`, all 8 $\lambda$ values) is solved to **certified global optimality** in **`0.017–0.044 s`** per instance on 1× RTX 4090 (vs. 3,600 s Gurobi 12.0.1 timeout on 50/64 instances — a **~100,000×–225,000× speedup**).
2. **19 Strictly Improved Best-Known Solutions (New BKS) on `a050` (`0` worse)**:
   Across all 64 `a050` instances (`56` previously-unproven $\lambda>0$ + `8` proven `l0`), `QC001-LLL-GPU` achieves **19 strictly better objectives**, **45 exact ties**, and **0 worse**. On the hardest high-risk regime (`l1e-2`), `QC001-LLL-GPU` beats Gurobi 12.0.1's 1-hour baseline on **8/8 instances by 1.46× to 6.18×** (up to **`-53,469`** margin on `po_a050_t15_orig_b020_l1e-2`: `-31,504` → **`-84,973`**).
3. **128 First-Ever Solutions for All `a200` (`64`) and `a400` (`64`) Instances**:
   Establishes the first verified benchmark solutions in QOBLIB for all 64 `a200` (`n=200, B=50`, up to 18,000 binary variables) and all 64 `a400` (`n=400, B=100`, up to 36,000 binary variables) instances — solved in `14–67 s` per instance on 1× RTX 4090 + 8 CPU threads.
4. **100% Exact Rational & CI Verification**:
   - All **`256/256`** canonical `.sol` files are verified in exact rational arithmetic (`fractions.Fraction` + Zimpl round-half-away-from-zero `zround`, matching `06-portfolio/check/src/main.rs`) by re-parsing each written `.sol` from disk (`0` constraint violations, `0` discrepancy).
   - All **`128/128`** `a010` + `a050` solutions are additionally cross-verified directly against every `c2`/`c3` constraint and the exact objective of the official shipped Zimpl `.lp.xz` binary files (`128/128` passed, `0` errors).
   - All **`256/256`** instance directories pass `misc/ci/check_submission.py --strict-problem-match` with `0` failures.

## Mathematical Proof of Exact Canonical Dominance (`lo * sh == 0`)

For the reference model `bqp_u3_c10.zpl` (`ub = 3`, `capital = 10`, `cs1 = 4`, `cs2 = 7`), let $l_{i,t}, s_{i,t} \in \{0, \dots, 3\}$ denote the canonical long and short unit counts of asset $i$ at period $t$, with net position $z_{i,t} = l_{i,t} - s_{i,t} \in \{-3, \dots, +3\}$. Write $c_{i,t} = \min(l_{i,t}, s_{i,t}) \ge 0$, $z_{i,t}^+ = \max(z_{i,t}, 0)$, and $z_{i,t}^- = \max(-z_{i,t}, 0)$, so $l_{i,t} = z_{i,t}^+ + c_{i,t}$ and $s_{i,t} = z_{i,t}^- + c_{i,t}$.

Replacing $(l_{i,t}, s_{i,t})$ by $(z_{i,t}^+, z_{i,t}^-)$ leaves `net`, `cash_interest`, `return`, and quadratic `risk` **identically invariant** (since Zimpl's round-half-away-from-zero satisfies `zround(-x) = -zround(x)`), while:

- **Budget slack strictly improves**: $l_{i,t} + s_{i,t} = |z_{i,t}| + 2 c_{i,t} \ge |z_{i,t}|$.
- **Short-selling cost strictly decreases**: $\text{short\_c}_{i,t} \cdot s_{i,t} = \text{short\_c}_{i,t} \cdot (z_{i,t}^- + c_{i,t}) > \text{short\_c}_{i,t} \cdot z_{i,t}^-$ whenever $c_{i,t} > 0$.
- **Rebalancing transaction cost never increases**: for every period $t \in \{1, \dots, T-2\}$, setting $x = z_{i,t}^+ - z_{i,t-1}^+$, $y = z_{i,t}^- - z_{i,t-1}^-$, $d = c_{i,t} - c_{i,t-1}$, the triangle inequality gives

$$|l_{i,t} - l_{i,t-1}| + |s_{i,t} - s_{i,t-1}| = |x + d| + |y + d| \ge |x - y| = |z_{i,t} - z_{i,t-1}| = |z_{i,t}^+ - z_{i,t-1}^+| + |z_{i,t}^- - z_{i,t-1}^-|,$$

and similarly at $t = 0$ and $t = T-1$, $l_{i,t} + s_{i,t} \ge |z_{i,t}|$. Therefore every optimal solution satisfies $l_{i,t} \cdot s_{i,t} = 0$ identically. For `a010` ($n=10, B=4, ub=3, \text{net} \in [-5, 10]$), the entire feasible single-period canonical state space has exact cardinality **$S = 8{,}341$**; exhaustive multi-period Viterbi DP over all $S = 8{,}341$ states across $t = 0, \dots, T-1$ is therefore an exact global optimality certificate.

## Solver Methodology

### 1. `QC001-ExactDP-GPU` (All 64 `a010` instances — Exact Deterministic)
- Enumerates all $S = 8{,}341$ feasible canonical daily portfolios $z \in \{-3, \dots, +3\}^{10}$ with $\sum |z_i| \le 4$ and $\sum z_i \in [-5, 10]$.
- Computes exact `int64` daily node costs and executes exhaustive GPU Viterbi DP ($8{,}341 \times 8{,}341$ transitions per period, `0.017–0.044 s` on 1× RTX 4090).

### 2. `QC001-LLL-GPU` (All 64 `a050` instances — Lattice-Reduced CVP + GPU Nullspace PT + Viterbi LNS)
At high risk aversion ($\lambda \in \{5\times 10^{-4}, 10^{-3}, 10^{-2}\}$), the empirical covariance matrix $R_t \in \mathbb{Z}^{50\times 50}$ is rank-deficient (rank $\approx 29$, nullity $\approx 21$), creating a thin zero-risk canyon surrounded by $>10^5$ risk barriers. `QC001-LLL-GPU` combines:
1. **Multi-Permutation Multi-Alpha LLL Lattice Reduction** on Cholesky factors $L_t$ of $R_t + \alpha I$ ($\delta=0.99$) to extract unimodular bases $U_t$ spanning discrete zero-risk hedged baskets.
2. **Joint Multi-Period & Conditional FISTA Continuous QP + Randomized Klein Nearest-Plane CVP** in the LLL-reduced Gram-Schmidt bases, keeping integer rounding errors orthogonal to the high-risk covariance subspace.
3. **Shared-Memory GPU Parallel Tempering** (1,024 replicas/GPU, 1 warp/replica) with single-stock, correlated hedged-pair, 3-stock triplet, multi-day window, exact 1-asset multi-period Viterbi DP, and **atomic LLL nullspace lattice jumps** ($z_t \leftarrow z_t \pm v_{t,k}$).
4. **Exact Pool Viterbi Crossover + Iterated Conditional LLL-CVP LNS + Exact 3-Asset Conditional Polish + Exact 2-Asset Multi-Period Viterbi Polish**.

### 3. `QC001-SubspaceLLL-GPU` (All 64 `a200` & 64 `a400` instances — Scalable Large-Scale Hybrid)
Scales `QC001-LLL-GPU` seamlessly to $n = 200$ ($B=50$) and $n = 400$ ($B=100$):
1. **Full-Dimension Joint $T$-Day FISTA Continuous QP** across all $n \in \{200, 400\}$ assets.
2. **Active-Set & Residual Subspace-LLL ($K=64$) Klein CVP** on multiple high-weight / high-return / residual 64-asset principal submatrices, producing sparse zero-risk nullspace lattice moves.
3. **128-Thread-Block Dynamic Shared-Memory GPU Parallel Tempering** (512 replicas/GPU, holding full `sh[T][n]` and `sz[T][n]` in RTX 4090's extended 64 KB on-chip shared memory for 4-instruction field updates) with sparse Subspace-LLL jumps.
4. **Exact Pool Viterbi + Restricted 2-Asset Multi-Period Viterbi + Full-Dimension Conditional 1-Opt/2-Opt & Residual Subspace-LLL LNS**.

## Strictly Improved Best-Known Solutions (`a050`, 19 New BKS)

| Instance | Prior BKS (Gurobi 12.0.1, 1h) | QC001-LLL-GPU | Improvement | Ratio |
| :--- | ---: | ---: | ---: | ---: |
| `po_a050_t15_orig_b020_l1e-2` | -31,504 | **-84,973** | **-53,469** | 2.70× |
| `po_a050_t15_s00_b020_l1e-2` | -43,792 | **-87,415** | **-43,623** | 2.00× |
| `po_a050_t15_s02_b020_l1e-2` | -40,622 | **-84,205** | **-43,583** | 2.07× |
| `po_a050_t10_s00_b020_l1e-2` | -12,340 | **-51,022** | **-38,682** | 4.13× |
| `po_a050_t10_s02_b020_l1e-2` | -43,565 | **-69,656** | **-26,091** | 1.60× |
| `po_a050_t15_s01_b020_l1e-2` | -13,706 | **-33,725** | **-20,019** | 2.46× |
| `po_a050_t10_orig_b020_l1e-2` | -37,107 | **-54,124** | **-17,017** | 1.46× |
| `po_a050_t10_s01_b020_l1e-2` | -2,248 | **-13,891** | **-11,643** | 6.18× |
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

## Representative First-Ever Solutions for `a200` (`64` instances) & `a400` (`64` instances)

| Instance | Assets ($n$) | Periods ($T$) | Budget ($B$) | $\lambda$ | QC001-SubspaceLLL-GPU Objective | Runtime (s) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `po_a200_t10_orig_b050_l0` | 200 | 10 | 50 | `0.0` | **-1,360,298** | 14.94 |
| `po_a200_t10_orig_b050_l1e-2` | 200 | 10 | 50 | `0.01` | **-646,243** | 35.36 |
| `po_a200_t10_orig_b050_l1e-3` | 200 | 10 | 50 | `0.001` | **-841,381** | 32.15 |
| `po_a200_t10_orig_b050_l5e-4` | 200 | 10 | 50 | `0.0005` | **-883,797** | 28.32 |
| `po_a200_t15_orig_b050_l0` | 200 | 15 | 50 | `0.0` | **-2,093,494** | 16.29 |
| `po_a200_t15_orig_b050_l1e-2` | 200 | 15 | 50 | `0.01` | **-1,044,206** | 38.22 |
| `po_a200_t15_orig_b050_l1e-3` | 200 | 15 | 50 | `0.001` | **-1,334,745** | 36.86 |
| `po_a200_t15_orig_b050_l5e-4` | 200 | 15 | 50 | `0.0005` | **-1,399,280** | 35.14 |
| `po_a400_t10_orig_b100_l0` | 400 | 10 | 100 | `0.0` | **-2,695,274** | 20.27 |
| `po_a400_t10_orig_b100_l1e-2` | 400 | 10 | 100 | `0.01` | **-1,790,909** | 51.21 |
| `po_a400_t10_orig_b100_l1e-3` | 400 | 10 | 100 | `0.001` | **-1,989,232** | 50.12 |
| `po_a400_t10_orig_b100_l5e-4` | 400 | 10 | 100 | `0.0005` | **-2,031,497** | 49.00 |
| `po_a400_t15_orig_b100_l0` | 400 | 15 | 100 | `0.0` | **-4,194,870** | 24.13 |
| `po_a400_t15_orig_b100_l1e-2` | 400 | 15 | 100 | `0.01` | **-2,835,696** | 61.49 |
| `po_a400_t15_orig_b100_l1e-3` | 400 | 15 | 100 | `0.001` | **-3,148,178** | 67.36 |
| `po_a400_t15_orig_b100_l5e-4` | 400 | 15 | 100 | `0.0005` | **-3,212,610** | 64.12 |

*(All 64 `a200` and 64 `a400` solutions and exact per-instance CSV metrics are included in their respective subdirectories.)*

## AI Policy Disclosure (per `AI_POLICY.md`)

- **AI Disclosure**: `assisted`
- **Tool & Model**: Antigravity (Google DeepMind coding agent) assisted in implementing and iterating the C++/CUDA solver source code, exact rational verification scripts, and submission packaging/documentation.
- **Algorithmic Nature**: The optimization solvers (`QC001-ExactDP-GPU`, `QC001-LLL-GPU`, and `QC001-SubspaceLLL-GPU`) are purely classical mathematical optimization algorithms (exact Viterbi DP, LLL lattice reduction, FISTA QP, Klein CVP, and GPU Parallel Tempering); no LLM or AI model is invoked during optimization.
- **Human Responsibility**: All mathematical proofs, code, exact rational verification checks, and reported benchmark results were reviewed, executed, and vouched for by the named submitter (**Rui Liu**, Beijing Langkong Quantum Technology Co., Ltd.).
