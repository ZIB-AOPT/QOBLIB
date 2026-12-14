# Exact Twin-Count Layered DP and Spectral-Shift OA-MILP for 06-portfolio

Submitted by David E. Bernal Neira, Sergey Gusev (SECQUOIA Research Group, Purdue University).

## Summary

This submission covers all 128 multi-period portfolio optimization instances (`64` `a010_*_b004` and `64` `a050_*_b020`) directly from the shipped QUBO `.qs.xz` formulations:

- **`a010_*_b004` (64/64 proved optimal):** Exact twin-count layered dynamic programming (`solve_portfolio_dp.cpp`, C++20, `g++ 11.5.0 -O3 -march=native`) exploiting the exact 3-unit copy-slot symmetry (`|S| = 10,606` downward-closed feasible states per period) and an exact $O(20|S|)$ two-pass $L_1$ distance transform for inter-period rebalancing costs, paired with a certified spectral infeasibility-exclusion bound exceeding every feasible optimum by at least $9.09 \times 10^6$. All 64 instances solve to exact optimality in 2.84 s combined (mean 0.044 s), closing 38 instances that timed out at 1 hour in `20250819_MIP_Schicker`.
- **`a050_*_b020` (24/64 certified optimal via HiGHS floating-point MILP bounds; 48/48 open bounds tightened):** Exact twin-symmetry spectral-shift outer-approximation MILP (`portfolio_a050_common.py`, `certify_a050_8.py`, `sweep_a050_all48.py`, and `run_dantzig_a050_all64.py`, Python 3.12.16, HiGHS 1.16.1). Every period with $\lambda_{\min}(M_t) < 10^{-3}$ is shifted by $\delta_t = \max(0, -\lambda_{\min}(M_t)) + 10^{-3}$, and linearizing the diagonal shift exactly over $k \in \{0, 1, 2, 3\}$ yields a convex integer quadratic program solved by Kelley LP cuts and iterative OA-MILP rounds with strict `VALID_MIP_DUAL_STATUSES` verification and exact `Decimal` downward flooring (`bound_is_floored = True`). This certifies optimality on all 16 `l0`/`l1e-6` instances (`results/a050_easy16_certs.json`, 1.24-6.62 s each, floored margins >= 0.9616) and closes all 8 open `l1e-5` instances (`results/a050_8_strict_certs.json`, 3.98-80.30 s each, conservatively floored margins >= 0.8508 above $\text{UB}^* - 1$), while strictly tightening the optimality bound over the archived 1-hour Gurobi baseline on all 48/48 open `a050` instances (the 40 remaining open $\lambda \ge 5 \times 10^{-5}$ instances, archived in `results/a050_open40_with_k.json`, run in 90.8-182.5 s each under 180 s (`l=5e-5`) / 90 s (`l>=1e-4`) solver time limits and 4 HiGHS threads).

## Certification Scope and Open-Instance Primal Disclosure

- **Certification boundary (`a050`):** All 64 `a050` runs were freshly executed on Dantzig with the current hardened model-verification and HiGHS status-checking code (`VALID_MIP_DUAL_STATUSES`, `bound_is_floored = True`). The 24 `a050` optimality claims rely on HiGHS 1.16.1 floating-point MILP dual bounds (minimum floored margin `0.8508` across all 16 `a050_easy16_certs.json` and 8 `a050_8_strict_certs.json` records at $|\text{obj}| \approx 6 \times 10^5$, together with floored spectral infeasibility-exclusion gaps $\ge 7,706,150.2$ above $\text{UB}^*$) without an independently replayable exact rational dual certificate.
- **Dual-bound-focused open `a050` entries (40 instances):** All 40 open `a050` OA-MILP primal solutions are strictly worse than the archived QOBLIB best-known values (8 remain at the all-cash `-1000`/`-1500` portfolio; primal gaps $(\text{UB} - \text{BKV})/|\text{BKV}|$ range from `0.0134%` to `97.7046%` relative to archived BKVs). They are valid, feasible solutions submitted alongside strictly tighter conservatively floored HiGHS dual lower bounds and do not overwrite existing best-known primal values.
- **Model and runtime reporting conventions:** CSV `# Decision Variables`, `# Binary Variables`, `# Non-Zero Coefficients`, and signed `Coefficients Range` report the aggregated expanded raw QUBO (`n = 710` / `1,065` for `a010`; `n = 3,110` / `4,665` for `a050`); OA-MILP reformulation dimensions are noted in `Remarks`. Single-threaded `a010` runs report `CPU Runtime = Time to Solution = Total Runtime`; multi-threaded `a050` runs (4 HiGHS threads per worker) report wall-clock `Total Runtime`, `CPU Runtime = N/A`, and `Time to Solution = N/A` (since incumbent discovery timestamps were not logged separately from proof/sweep runtime). Per QOBLIB `CONTRIBUTING.md`, `# Successful Runs = 1` reflects the 1/1 deterministic run matching its own best feasible objective.

## Verification

Every solution was converted to QOBLIB canonical position-line format with `06-portfolio/misc/lp_sol_to_canonical.py` and verified by `06-portfolio/check` (`check_portfolio`) with exact integer objective matching and exit code `0`, as well as `uv run --project misc qoblib-check-submission --strict-problem-match`.

## Hardware, Software, and Hyperparameters

- **Hardware:** AMD EPYC 7643 (48 cores, 96 threads), 994 GiB RAM, Oracle Linux 9.9 x86_64.
- **Software:** `g++ 11.5.0` (`-O3 -std=c++20 -march=native`), Python 3.12.16, `numpy 2.5.5`, `scipy 1.18.1`, and `highspy 1.16.1` (HiGHS 1.16.1).
- **Hyperparameters:** Exact Twin-DP uses zero approximation parameters ($B = 4$, $k \in \{0, 1, 2, 3\}$, $C = 10$, $P = 10^7$). Spectral-Shift OA-MILP uses up to 80-150 Kelley LP iterations (`tol = 0.05-0.1`), 4 HiGHS threads per worker for strict certification (`mip_abs_gap = 0.15`, `results/a050_easy16_certs.json`, `results/a050_8_strict_certs.json`, and `l=5e-5` under 180 s cap), and 4 HiGHS threads per worker with `90 s` time limits (`mip_abs_gap = 0.95`) for the 32 open $\lambda \ge 10^{-4}$ runs archived in `results/a050_open40_with_k.json` (produced by `src/python/run_dantzig_a050_all64.py` and verified by `src/python/build_qoblib_witnesses.py`).
- **Full code and technical report:** https://github.com/SECQUOIA/qubo-dp-qoblib

## References and Forthcoming Manuscripts

- Companion code and technical report: https://github.com/SECQUOIA/qubo-dp-qoblib
- Forthcoming preprocessing manuscript: D. E. Bernal Neira and S. Gusev, *"Certified Polynomial-Time Preprocessing and Coercive-Field Reductions for Binary Quadratic Optimization"*, manuscript in preparation (Purdue University / SECQUOIA).
- Forthcoming MINLP agent-swarms manuscript: S. Gusev and D. E. Bernal Neira, *"Automated research on the mathematics and algorithms of MINLP solvers with agent swarms"*, manuscript in preparation (Purdue University / SECQUOIA).

## AI disclosure

assisted: C++20 and Python solver implementations, verification scripts, and submission packaging were drafted with Google Antigravity (Gemini 4 Neon), then reviewed, independently audited against raw `.qs.xz` models and QOBLIB's Rust checker (`check_portfolio`), and verified by the authors. OpenAI Codex (GPT-6.3 Astra) assisted with validation hardening and verification tests.
