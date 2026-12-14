# Submission for po_a200_t15_orig_b050_l1e-6

This directory contains the submission for the problem **po_a200_t15_orig_b050_l1e-6**.

| Field | Value 1 |
| --- | --- |
| Problem | po_a200_t15_orig_b050_l1e-6 |
| Submitter | David E. Bernal Neira, Sergey Gusev |
| Affiliation | Purdue University, Purdue University |
| Date | 2026-12-14 |
| ====== |  |
| Reference | https://github.com/SECQUOIA/qubo-dp-qoblib |
| Best Objective Value | -2074025.0 |
| Optimality Bound | -2074025.0 |
| ====== |  |
| Modeling Approach | 6x-sparser explicit-v_t net-position spectral-shift OA-MILP over bqp_u3_c10.zpl |
| # Decision Variables | 26215 |
| # Binary Variables | 18000 |
| # Integer Variables | 0 |
| # Continuous Variables | 8215 |
| # Non-Zero Coefficients | N/A |
| Coefficients Type | Continuous |
| Coefficients Range | N/A |
| ====== |  |
| Workflow | Load raw stock_prices and covariance_matrices with exact Zimpl rounding; form A x A net-position risk matrices R_t and PSD spectral shifts H_t = R_t + delta_t I (shifting every period with lambda_min(R_t) < 1e-3); run sparse Kelley LP cuts, 1D-DP primal coordinate polish, and iterative HiGHS 1.16.1 OA-MILP rounds (4 threads) with strict VALID_MIP_DUAL_STATUSES checks; verify canonical .sol with check_portfolio. |
| Algorithm Type | Deterministic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0.0 |
| ====== |  |
| Hardware Specifications | AMD EPYC 7643 (48 cores, 96 threads), 994 GiB RAM, Oracle Linux 9.9 x86_64 |
| ====== |  |
| Total Runtime | 69.1267 |
| Time to Solution | N/A |
| CPU Runtime | N/A |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Global optimum certified via HiGHS 1.16.1 floating-point Spectral-Shift OA-MILP dual bound (4 threads, strict VALID_MIP_DUAL_STATUSES check, without an independently replayable exact rational dual certificate; 32 Kelley LP + 3 OA rounds, conservatively floored HiGHS dual LB=-2074025.0908, margin above UB*-1=0.9092; incumbent timestamp not separately logged, Time to Solution=N/A); verified by 06-portfolio/check (check_portfolio). |
