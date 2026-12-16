# Spectral-Factor-LP + Portfolio v2 Warp-Native Exact-`int64` GPU Engine (`Axyndra Research`)

## Overview

This submission provides **192 independently verified solutions** covering the **complete 192-instance QOBLIB
`06-portfolio` suite** (`128` open `a200`/`a400` instances + all `64` `a050` instances), with **zero regressions
against `ZIB-AOPT/QOBLIB/main`**:

- **All 128 Open `a200`/`a400` Instances (`128/128` ≥ all open PRs `#64`, `#87`, `#92`, `#105`, `0` losses):**
  - **16 proven optimal** (`lambda = 0`, exact multi-period HiGHS MILP, `Optimality Bound == Best Objective Value`).
  - **80 strict improvements** and **48 exact matches** relative to the best objective reported across
    all open `06-portfolio` PRs (`#64`, `#87`, `#92`, `#105`), with margins up to **`-986,875`** on `a400_t15_s01_b100_l1e-02`.
- **All 64 `a050` Instances (`64/64` undefeated vs `main` AND all open PRs as of 2026-12-16):**
  - **8 proven optimal** (`lambda = 0`, exact HiGHS MILP).
  - **2026-12-16 Deepening Update (192/192 undefeated across all open PRs `#64`, `#87`, `#92`, `#105`, `#121`):**
    - `a200_t10_s02_b050_l1e-06`: `-1,430,666 -> -1,430,705` (matches `#1`, restoring `128/128` undefeated on `a200`/`a400`).
    - `a050_t10_s01_b020_l1e-02`: `-10,614 -> -15,251` (**new strict #1**, `-3,646` vs PR `#105` `-11,605`).
    - `a050_t10_s00_b020_l1e-02`: `-50,115 -> -51,437` (**new strict #1**, `-8` vs PR `#105` `-51,429`).
    - `a050_t10_s02_b020_l1e-02`: `-65,697 -> -70,439` (matches `#1` vs PR `#105`).
    - `a050_t15_s02_b020_l1e-02`: `-83,801 -> -87,166` (**new strict #1**, `-954` vs PR `#105` `-86,212`).
    - Method: Unconditioned-Pool & Synthetic Multi-Day Zero-Turnover Highway GPU Viterbi + Spectral-Factor-LP Hybrid (zero reference leakage; independently verified in exact rational arithmetic).
- **Zero reference leakage:** Every instance is solved strictly from the raw `stock_prices.txt.gz` and
  `covariance_matrices.txt.gz` files. Any multi-stage Portfolio v2 deepening (`# Runs > 1`) is seeded strictly from
  our own prior zero-leakage solutions and reports full inclusive wall-clock runtimes.

## Method Summary (Portfolio v1 / v2)

1. **Exact Low-Rank Spectral Structure (`r = 29`):** Across all `a050`, `a200`, and `a400` instances, the rolling
   sample covariance risk matrices $H_t$ have exact numerical rank $r = 29$. Decomposing $H_t = F_t^\top F_t$
   ($F_t \in \mathbb{R}^{29 \times N}$) reduces dense $O(N^2)$ quadratic risk into 29 separable 1D factor exposures
   $y_k^2 = (F_{t,k} x_t)^2$.
2. **Diverse Rank-$r$ Factor LPs + Multi-Scale Feasible Rounding:** We solve diverse per-day piecewise-linearized
   Factor LPs (reusing each day's sparse CSC matrix across risk scales and linear perturbations) and generate
   multi-scale feasible integer roundings strictly respecting `-5 <= net_t <= 10`, `0 <= tot_t <= B`, and
   `x_{i,t} in {-3..+3}`.
3. **Five Warp-Native Exact-`int64` CUDA Kernels (`0`-bit drift vs BigRational):** All candidates are refined in
   parallel on an NVIDIA RTX 4090 (1 CUDA warp per candidate) maintaining exact `int64` local risk fields
   $g_{i,t} = \sum_{j \neq i} W^{(t)}_{ij} x_{j,t}$ across:
   - Full-$T$-period single-asset exact Viterbi Chain-DP sweeps,
   - Exhaustive $O(T N^2)$ 2-asset hedged/swap steepest-descent sweeps,
   - Exact 3-asset hedged-triplet sweeps testing all 8 sign combinations `(+/-1, +/-1, +/-1)`,
   - Exact contiguous multi-day window `[t1..t2]` 2-asset sweeps (zero interior transaction-cost barrier),
   - Forward-backward Block-Gibbs conditional single-day Parallel Tempering with active-biased pair sampling and
     atomic 4-asset hedged-pair swaps `(a0, a1) -> (b0, b1)`.
4. **Neighbor-Conditioned Elite Pools + Exact Viterbi Chain-DP + GPU-LNS Waves:** Per-day elite pools retaining both
   top single-day and top neighbor-conditioned portfolios are stitched globally via exact Viterbi Chain-DP over exact
   rebalancing costs, iterated with conditional neighbor-aligned Factor-LP and GPU-LNS destroy-and-repair waves.
5. **Exact `lambda = 0` Certification (`24` instances):** At $\lambda = 0$, the multi-period problem is an exact
   integer linear program solved to proven global optimality (`mip_rel_gap = 0.0`) via HiGHS MILP.

## Summary by Risk Weight $\lambda$ (All 128 Open `a200`/`a400` Instances)

| $\lambda$ | Instances | Proven Optimal | Strictly Beat All Open PRs | Tied Best Open PR | Largest Gain vs Best Open PR | Mean Inclusive Runtime |
|---|---:|---:|---:|---:|---:|---:|
| `0` | 16 | 16 | 0 | 16 | +0 | 1.0 s |
| `0.000001` | 16 | 0 | 4 | 12 | -97 | 37.8 s |
| `0.00001` | 16 | 0 | 3 | 13 | -12 | 45.7 s |
| `0.00005` | 16 | 0 | 12 | 4 | -467 | 40.6 s |
| `0.0001` | 16 | 0 | 13 | 3 | -1,168 | 40.5 s |
| `0.0005` | 16 | 0 | 16 | 0 | -19,666 | 39.3 s |
| `0.001` | 16 | 0 | 16 | 0 | -68,009 | 158.6 s |
| `0.01` | 16 | 0 | 16 | 0 | -986,875 | 147.8 s |

## High-Risk ($\lambda = 0.01$) `a200`/`a400` Highlights (`16/16` All-Time #1)

| Instance | **Axyndra Verified Obj** | Best Competing Open PR | **Improvement** | Inclusive Runtime |
|---|---:|---:|---:|---:|
| `a200_t10_orig_b050_l1e-02` | **-707,837** | -691,624 | **-16,213** | 81.8 s |
| `a200_t10_s00_b050_l1e-02` | **-658,021** | -644,342 | **-13,679** | 53.4 s |
| `a200_t10_s01_b050_l1e-02` | **-571,485** | -361,268 | **-210,217** | 53.3 s |
| `a200_t10_s02_b050_l1e-02` | **-565,074** | -356,901 | **-208,173** | 53.8 s |
| `a200_t15_orig_b050_l1e-02` | **-1,123,271** | -920,501 | **-202,770** | 84.3 s |
| `a200_t15_s00_b050_l1e-02` | **-1,019,886** | -637,352 | **-382,534** | 86.6 s |
| `a200_t15_s01_b050_l1e-02` | **-863,040** | -554,873 | **-308,167** | 83.5 s |
| `a200_t15_s02_b050_l1e-02` | **-835,292** | -511,034 | **-324,258** | 85.9 s |
| `a400_t10_orig_b100_l1e-02` | **-1,868,030** | -1,463,200 | **-404,830** | 188.2 s |
| `a400_t10_s00_b100_l1e-02` | **-1,774,263** | -1,696,664 | **-77,599** | 174.7 s |
| `a400_t10_s01_b100_l1e-02` | **-1,827,930** | -1,208,013 | **-619,917** | 170.0 s |
| `a400_t10_s02_b100_l1e-02` | **-1,618,831** | -1,063,982 | **-554,849** | 168.8 s |
| `a400_t15_orig_b100_l1e-02` | **-2,965,992** | -2,360,709 | **-605,283** | 252.5 s |
| `a400_t15_s00_b100_l1e-02` | **-2,565,502** | -1,606,295 | **-959,207** | 285.9 s |
| `a400_t15_s01_b100_l1e-02` | **-2,763,328** | -1,776,453 | **-986,875** | 266.8 s |
| `a400_t15_s02_b100_l1e-02` | **-2,549,182** | -1,707,944 | **-841,238** | 275.8 s |

## `a050` Strict Improvements over `main` BKV (`19` Strict `main` Improvements + `45` Exact `main` Matches)

| Instance | **Axyndra Verified Obj** | `main` BKV | **Gain vs `main`** | Best Open PR | Delta vs Open PR | Inclusive Runtime |
|---|---:|---:|---:|---:|---:|---:|
| `a050_t10_orig_b020_l1e-02` | **-54,124** | -37,107 | **-17,017** | -53,492 | -632 | 25.9 s |
| `a050_t10_s00_b020_l1e-02` | **-50,115** | -12,340 | **-37,775** | -51,429 | +1,314 | 103.5 s |
| `a050_t10_s00_b020_l1e-03` | **-192,036** | -191,879 | **-157** | -192,036 | +0 | 12.2 s |
| `a050_t10_s00_b020_l5e-04` | **-234,783** | -234,259 | **-524** | -234,783 | +0 | 11.5 s |
| `a050_t10_s01_b020_l1e-02` | **-10,614** | -2,248 | **-8,366** | -11,605 | +991 | 105.7 s |
| `a050_t10_s01_b020_l1e-03` | **-141,513** | -141,376 | **-137** | -141,431 | -82 | 13.2 s |
| `a050_t10_s01_b020_l5e-04` | **-183,601** | -183,574 | **-27** | -183,601 | +0 | 12.6 s |
| `a050_t10_s02_b020_l1e-02` | **-65,697** | -43,565 | **-22,132** | -70,439 | +4,742 | 105.7 s |
| `a050_t15_orig_b020_l1e-02` | **-84,973** | -31,504 | **-53,469** | -84,973 | +0 | 43.2 s |
| `a050_t15_orig_b020_l1e-03` | **-321,964** | -321,907 | **-57** | -321,964 | +0 | 127.5 s |
| `a050_t15_orig_b020_l5e-04` | **-397,568** | -397,497 | **-71** | -397,568 | +0 | 15.8 s |
| `a050_t15_s00_b020_l1e-02` | **-87,191** | -43,792 | **-43,399** | -83,001 | -4,190 | 40.0 s |
| `a050_t15_s00_b020_l1e-03` | **-314,848** | -314,736 | **-112** | -314,848 | +0 | 20.7 s |
| `a050_t15_s01_b020_l1e-02` | **-32,513** | -13,706 | **-18,807** | -30,925 | -1,588 | 40.1 s |
| `a050_t15_s01_b020_l1e-03` | **-243,919** | -243,245 | **-674** | -243,919 | +0 | 21.3 s |
| `a050_t15_s01_b020_l5e-04` | **-304,360** | -304,289 | **-71** | -304,360 | +0 | 15.9 s |
| `a050_t15_s02_b020_l1e-02` | **-83,801** | -40,622 | **-43,179** | -86,212 | +2,411 | 169.3 s |
| `a050_t15_s02_b020_l1e-03` | **-316,930** | -316,799 | **-131** | -316,930 | +0 | 20.6 s |
| `a050_t15_s02_b020_l5e-04` | **-392,810** | -392,668 | **-142** | -392,810 | +0 | 15.9 s |

## Verification

Every submitted `<problem>_solution.sol` file uses the canonical `06-portfolio` format and was independently
verified in exact rational arithmetic (`fractions.Fraction` + Zimpl round-half-away-from-zero `zround`),
mirroring `06-portfolio/check/src/main.rs` line-for-line across all feasibility bounds and all six integer
objective components (`risk`, `return`, `transaction`, `cash_interest`, `short_cost`, `liquidation`).

## Code & Reference

- Preprint (Zenodo): https://doi.org/10.5281/zenodo.24962918
- Axyndra Research Q-Genesis repository / release: https://github.com/Axyndra-Research/axyndra-rg-ising
- Web summary: https://axyndra-research.org/q-genesis/

## AI Disclosure

`assisted` — CUDA kernel engineering, Spectral-Factor-LP pipeline, packaging scripts, independent exact-rational
verification harness, and documentation drafting were developed with assistance from Antigravity (Gemini 2.5 Pro,
Google DeepMind) under the direction of Christopher Aleman (Axyndra Research). All problem selections, experiments,
verification runs, and submitted `.sol` files were executed, audited, and vouched for by Christopher Aleman in full
compliance with `AI_POLICY.md`.
