# Submission for po_a400_t10_orig_b100_l0

This directory contains the submission for the problem **po_a400_t10_orig_b100_l0**.

| Field | Value 1 |
| --- | --- |
| Problem | po_a400_t10_orig_b100_l0 |
| Submitter | David E. Bernal Neira, Sergey Gusev |
| Affiliation | Purdue University, Purdue University |
| Date | 2026-12-14 |
| ====== |  |
| Reference | https://github.com/SECQUOIA/qubo-dp-qoblib |
| Best Objective Value | -2695464.0 |
| Optimality Bound | -2695464.0 |
| ====== |  |
| Modeling Approach | Exact unary net-position MILP (lambda = 0) over bqp_u3_c10.zpl |
| # Decision Variables | 34400 |
| # Binary Variables | 24000 |
| # Integer Variables | 0 |
| # Continuous Variables | 10400 |
| # Non-Zero Coefficients | N/A |
| Coefficients Type | Integer |
| Coefficients Range | N/A |
| ====== |  |
| Workflow | Load raw stock_prices with exact Zimpl rounding; formulate unary binary long/short positions with exact L1 rebalancing auxiliaries; solve with HiGHS 1.16.1 (4 threads, strict VALID_MIP_DUAL_STATUSES check) and verify canonical .sol with check_portfolio. |
| Algorithm Type | Deterministic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0.0 |
| ====== |  |
| Hardware Specifications | AMD EPYC 7643 (48 cores, 96 threads), 994 GiB RAM, Oracle Linux 9.9 x86_64 |
| ====== |  |
| Total Runtime | 2.1683 |
| Time to Solution | N/A |
| CPU Runtime | N/A |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Global optimum certified via HiGHS 1.16.1 linear MILP (lambda = 0, 4 threads, conservatively floored dual LB=-2695464.0000, margin above UB*-1=1.0000, without an independently replayable exact rational dual certificate; incumbent timestamp not separately logged, Time to Solution=N/A); verified by 06-portfolio/check (check_portfolio). |
