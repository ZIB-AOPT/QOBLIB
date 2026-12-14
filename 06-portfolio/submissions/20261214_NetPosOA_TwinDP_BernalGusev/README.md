# Exact Net-Position Spectral-Shift OA-MILP and Twin-Count Layered DP for 06-portfolio (`a003`-`a005`, `a200`, `a400`)

Submitted by David E. Bernal Neira, Sergey Gusev (SECQUOIA Research Group, Purdue University).

## Summary

This submission covers all 224 `06-portfolio` instances without pre-built `.qs.xz` QUBOs (`96` `a003`/`a004`/`a005`, `64` `a200`, and `64` `a400`), reading `stock_prices.txt[.gz]` and `covariance_matrices.txt[.gz]` directly with exact Zimpl round-half-away-from-zero arithmetic:

- **`a003`/`a004`/`a005` (96/96 proved optimal in 0.19 s total):** Exact net-position twin-count layered DP with an exact $O(A|S|)$ two-pass $L_1$ distance transform ($|S| = 84$, $487$, and $991$).
- **`a200` (`b050`, 16/64 certified optimal; 64/64 finite conservatively floored dual lower bounds):** Certifies all 8/8 $\lambda = 0$ instances (1.07-2.63 s each) and all **8/8** $\lambda = 10^{-6}$ instances (2.73-69.13 s each, minimum floored margin `0.8576` above $\text{UB}^* - 1$) via 6x-sparser explicit-$v_t$ net-position spectral-shift OA-MILP with HiGHS 1.16.1, and supplies conservatively floored dual lower bounds across all 64 instances (e.g., `l=1e-5` gaps `0.0345%`-`0.2635%`).
- **`a400` (`b100`, 8/64 certified optimal; 64/64 finite conservatively floored dual lower bounds):** Certifies all 8/8 $\lambda = 0$ instances (2.14-4.80 s each) and supplies conservatively floored dual lower bounds across all 64 instances (`l=1e-6` gaps `0.0023%`-`0.1928%`).

## Certification Scope and Reporting Conventions

- **Certification boundary (`a200`/`a400`):** The 24 MILP/OA-MILP optimality claims (16 $\lambda = 0$ linear MILPs and 8 `a200` $\lambda = 10^{-6}$ OA-MILPs) rely on HiGHS 1.16.1 floating-point dual bounds with strict `VALID_MIP_DUAL_STATUSES` checks and exact `Decimal` downward flooring (`bound_is_floored = True`, minimum OA margin `0.8576` above $\text{UB}^* - 1$) without an independently replayable exact rational dual certificate.
- **High-$\lambda$ primals (5 all-cash instances at $\lambda = 10^{-2}$):** On open high-$\lambda$ instances solved under short 35 s OA-MILP budgets, primal solutions are dual-bound-focused feasible solutions (5 `l=1e-2` runs remain at the all-cash `-1000`/`-1500` incumbent) submitted alongside finite conservatively floored dual lower bounds (224/224 finite bounds).
- **Runtime conventions:** Single-threaded `a003`-`a005` Twin-DP runs report `CPU Runtime = Time to Solution = Total Runtime`; multi-threaded `a200`/`a400` MILP/OA-MILP runs (4 HiGHS threads per worker) report wall-clock `Total Runtime`, `CPU Runtime = N/A`, and `Time to Solution = N/A`. Per QOBLIB `CONTRIBUTING.md`, `# Successful Runs = 1` reflects the 1/1 deterministic run matching its own best feasible objective.

## Verification

All 224 canonical `.sol` files pass `06-portfolio/check` (`check_portfolio`) with exit code `0`, and the submission package passes `uv run --project misc qoblib-check-submission --strict-problem-match` and `qoblib-check-bkv` cleanly.

## Hardware, Software, and Hyperparameters

- **Hardware:** AMD EPYC 7643 (48 cores, 96 threads), 994 GiB RAM, Oracle Linux 9.9 x86_64.
- **Software:** Python 3.12.16, `numpy 2.5.5`, `scipy 1.18.1`, and `highspy 1.16.1` (HiGHS 1.16.1).
- **Hyperparameters:** 4 parallel workers with 4 HiGHS threads per worker; up to 150 sparse Kelley LP iterations (`tol = 0.20`), 1D-DP single-asset primal coordinate polish, `mip_abs_gap = 0.15`, and per-instance caps of 60 s (`l=0`), 180 s (`a200 l=1e-6`), 300 s (`a400 l=1e-6`), 240 s (`a200 l=1e-5`), 120 s (`a400 l=1e-5`), and 35 s (`l >= 5e-5`).
- **Full code and technical report:** https://github.com/SECQUOIA/qubo-dp-qoblib

## References and Forthcoming Manuscripts

- Companion code and technical report: https://github.com/SECQUOIA/qubo-dp-qoblib
- Forthcoming preprocessing manuscript: D. E. Bernal Neira and S. Gusev, *"Certified Polynomial-Time Preprocessing and Coercive-Field Reductions for Binary Quadratic Optimization"*, manuscript in preparation (Purdue University / SECQUOIA).
- Forthcoming MINLP agent-swarms manuscript: S. Gusev and D. E. Bernal Neira, *"Automated research on the mathematics and algorithms of MINLP solvers with agent swarms"*, manuscript in preparation (Purdue University / SECQUOIA).

## AI disclosure

assisted: Python solver implementations, verification scripts, and submission packaging were drafted with Google Antigravity (Gemini 4 Neon), then reviewed, independently audited against raw portfolio CSVs and QOBLIB's Rust checker (`check_portfolio`), and verified by the authors. OpenAI Codex (GPT-6.3 Astra) assisted with validation hardening conventions.
