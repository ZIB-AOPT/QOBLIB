# Submission for a200_t15_orig_b050_l0

This directory contains the submission for the problem **a200_t15_orig_b050_l0**.

| Field | Value 1 |
| --- | --- |
| Problem | a200_t15_orig_b050_l0 |
| Submitter | Christopher Aleman |
| Affiliation | Axyndra Research |
| Date | 2026-12-08 |
| ====== |  |
| Reference | https://doi.org/10.5281/zenodo.24962918 |
| Best Objective Value | -2093494 |
| Optimality Bound | -2093494 |
| ====== |  |
| Modeling Approach | Exact multi-period integer linear program matching bqp_u3_c10.zpl at lambda = 0 (exact zround integer coefficients, explicit L/S unit counts in {0..3}, exact L1 rebalancing costs \|L_t - L_{t-1}\| + \|S_t - S_{t-1}\|, exact capital and budget bounds). |
| # Decision Variables | N/A |
| # Binary Variables | N/A |
| # Integer Variables | N/A |
| # Continuous Variables | N/A |
| # Non-Zero Coefficients | N/A |
| Coefficients Type | Integer |
| Coefficients Range | N/A |
| ====== |  |
| Workflow | Build exact zround integer linear objective and rebalancing constraints directly from raw stock_prices.txt.gz (zero reference leakage), then solve to proven global optimality (mip_rel_gap = 0.0) using HiGHS MILP (scipy.optimize.milp). Independently verified in exact rational arithmetic mirroring 06-portfolio/check/src/main.rs. |
| Algorithm Type | Deterministic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | NVIDIA GeForce RTX 4090 (24 GB GDDR6X, Ada Lovelace sm_89, headless compute eGPU) + Intel Core i7-14700HX (20 cores / 28 threads), 64 GB RAM, Windows 11 x86_64. |
| ====== |  |
| Total Runtime | 0.21 |
| Time to Solution | 0.21 |
| CPU Runtime | 0.21 |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | First submission for open main instance a200_t15_orig_b050_l0. Solved to proven global optimality via exact multi-period HiGHS MILP (mip_rel_gap = 0.0). Zero reference leakage (built strictly from raw price/covariance files; any multi-run deepening warm-starts strictly from our own prior solution). Total Runtime is inclusive of raw file loading, spectral factorization, LP solves, and all GPU stages. Independently verified bit-exact in exact rational arithmetic matching 06-portfolio/check/src/main.rs. |
