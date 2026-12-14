# Submission for po_a004_t04_orig_b004_l1e-6

This directory contains the submission for the problem **po_a004_t04_orig_b004_l1e-6**.

| Field | Value 1 |
| --- | --- |
| Problem | po_a004_t04_orig_b004_l1e-6 |
| Submitter | David E. Bernal Neira, Sergey Gusev |
| Affiliation | Purdue University, Purdue University |
| Date | 2026-12-14 |
| ====== |  |
| Reference | https://github.com/SECQUOIA/qubo-dp-qoblib |
| Best Objective Value | -13911.0 |
| Optimality Bound | -13911.0 |
| ====== |  |
| Modeling Approach | Exact net-position twin-count layered DP over bqp_u3_c10.zpl (v = long - short in {-3..3}) |
| # Decision Variables | 16 |
| # Binary Variables | 0 |
| # Integer Variables | 16 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | N/A |
| Coefficients Type | Integer |
| Coefficients Range | N/A |
| ====== |  |
| Workflow | Load raw stock_prices and covariance_matrices with exact Zimpl round-half-away-from-zero arithmetic; solve exact multi-period twin-count layered DP with O(A\|S\|) two-pass L1 distance transform; verify canonical .sol with check_portfolio. |
| Algorithm Type | Deterministic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0.0 |
| ====== |  |
| Hardware Specifications | AMD EPYC 7643 (48 cores, 96 threads), 994 GiB RAM, Oracle Linux 9.9 x86_64 |
| ====== |  |
| Total Runtime | 0.0019 |
| Time to Solution | 0.0019 |
| CPU Runtime | 0.0019 |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Exact global optimum proved by Twin-Count Layered DP (\|S\|=313, T=4); verified by 06-portfolio/check (check_portfolio). |
