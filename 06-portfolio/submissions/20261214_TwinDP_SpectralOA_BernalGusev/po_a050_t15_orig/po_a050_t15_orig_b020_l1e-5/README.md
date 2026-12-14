# Submission for po_a050_t15_orig_b020_l1e-5

This directory contains the submission for the problem **po_a050_t15_orig_b020_l1e-5**.

| Field | Value 1 |
| --- | --- |
| Problem | po_a050_t15_orig_b020_l1e-5 |
| Submitter | David E. Bernal Neira, Sergey Gusev |
| Affiliation | Purdue University, Purdue University |
| Date | 2026-12-14 |
| ====== |  |
| Reference | https://github.com/SECQUOIA/qubo-dp-qoblib |
| Best Objective Value | -736833.0 |
| Optimality Bound | -736833.0 |
| ====== |  |
| Modeling Approach | QUBO (exact twin-symmetry spectral-shift outer-approximation MILP) |
| # Decision Variables | 4665 |
| # Binary Variables | 4665 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 700944 |
| Coefficients Type | Integer |
| Coefficients Range | -3840000000 - 40960000000 |
| ====== |  |
| Workflow | Verify exact penalty decomposition and 3-unit twin symmetry on the raw .qs.xz QUBO; shift every period with lambda_min(M_t) < 1e-3 by max(0, -lambda_min(M_t)) + 1e-3 and linearize exactly; apply Kelley LP cuts and iterative HiGHS 1.16.1 OA-MILP rounds (4 threads) with strict dual-status checks; verify the reconstructed primal bitstring against the raw QUBO. |
| Algorithm Type | Deterministic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0.0 |
| ====== |  |
| Hardware Specifications | AMD EPYC 7643 (48 cores, 96 threads), 994 GiB RAM, Oracle Linux 9.9 x86_64 |
| ====== |  |
| Total Runtime | 14.2500 |
| Time to Solution | N/A |
| CPU Runtime | N/A |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Global QUBO optimality certified via HiGHS 1.16.1 floating-point OA-MILP dual bound (4 threads, strict VALID_MIP_DUAL_STATUSES check, without an independently replayable exact rational dual certificate; 4 OA rounds, conservatively floored HiGHS dual LB=-736833.1179, margin above UB*-1=0.8821, infeasibility exclusion LB=7261843.7; incumbent timestamp not separately logged, Time to Solution=N/A). Variable counts, # Non-Zero Coefficients, and signed Coefficients Range refer to the aggregated expanded raw QUBO (n=4665 binaries); the OA-MILP reformulation uses 1500 twin-count variables, 1400 L1 transition variables, 15 epigraph variables, plus 300 binary unary-shift variables per shifted period. |
