# Submission for po_a010_t15_orig_b004_l1e-5

This directory contains the submission for the problem **po_a010_t15_orig_b004_l1e-5**.

| Field | Value 1 |
| --- | --- |
| Problem | po_a010_t15_orig_b004_l1e-5 |
| Submitter | David E. Bernal Neira, Sergey Gusev |
| Affiliation | Purdue University, Purdue University |
| Date | 2026-12-14 |
| ====== |  |
| Reference | https://github.com/SECQUOIA/qubo-dp-qoblib |
| Best Objective Value | -162439.0 |
| Optimality Bound | -162439.0 |
| ====== |  |
| Modeling Approach | QUBO (exact twin-count layered state formulation) |
| # Decision Variables | 1065 |
| # Binary Variables | 1065 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 37911 |
| Coefficients Type | Integer |
| Coefficients Range | -960000080 - 40960000000 |
| ====== |  |
| Workflow | Load raw .qs.xz QUBO; verify exact penalty decomposition and 3-unit twin symmetry; solve via exact twin-count layered DP with O(20\|S\|) L1 distance transform; certify global infeasibility exclusion via spectral bound and verify reconstructed bitstring. |
| Algorithm Type | Deterministic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0.0 |
| ====== |  |
| Hardware Specifications | AMD EPYC 7643 (48 cores, 96 threads), 994 GiB RAM, Oracle Linux 9.9 x86_64 |
| ====== |  |
| Total Runtime | 0.0530 |
| Time to Solution | 0.0530 |
| CPU Runtime | 0.0530 |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Exact global QUBO optimum proved by Twin-Count Layered DP (\|S\|=10606, T=15); infeasibility exclusion LB=9334887.69; variable counts, # Non-Zero Coefficients, and signed Coefficients Range refer to the aggregated expanded raw QUBO; canonical .sol generated via 06-portfolio/misc/lp_sol_to_canonical.py. |
