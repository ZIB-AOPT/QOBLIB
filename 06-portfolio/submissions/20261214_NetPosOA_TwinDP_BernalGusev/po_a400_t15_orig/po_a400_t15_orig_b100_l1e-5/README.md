# Submission for po_a400_t15_orig_b100_l1e-5

This directory contains the submission for the problem **po_a400_t15_orig_b100_l1e-5**.

| Field | Value 1 |
| --- | --- |
| Problem | po_a400_t15_orig_b100_l1e-5 |
| Submitter | David E. Bernal Neira, Sergey Gusev |
| Affiliation | Purdue University, Purdue University |
| Date | 2026-12-14 |
| ====== |  |
| Reference | https://github.com/SECQUOIA/qubo-dp-qoblib |
| Best Objective Value | -3894063.0 |
| Optimality Bound | -3906776.2695 |
| ====== |  |
| Modeling Approach | 6x-sparser explicit-v_t net-position spectral-shift OA-MILP over bqp_u3_c10.zpl |
| # Decision Variables | 52415 |
| # Binary Variables | 36000 |
| # Integer Variables | 0 |
| # Continuous Variables | 16415 |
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
| Total Runtime | 128.2043 |
| Time to Solution | N/A |
| CPU Runtime | N/A |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Time-limited Spectral-Shift OA-MILP (HiGHS 1.16.1, 4 threads, cap=120.0 s, 150 Kelley LP + 2 OA rounds); conservatively floored HiGHS dual lower bound -3906776.2695 (gap=0.33%); incumbent timestamp not separately logged (Time to Solution=N/A); verified by 06-portfolio/check (check_portfolio). |
