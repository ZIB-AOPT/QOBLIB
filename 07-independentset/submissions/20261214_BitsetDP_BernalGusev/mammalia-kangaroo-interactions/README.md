# Submission for mammalia-kangaroo-interactions

This directory contains the submission for the problem **mammalia-kangaroo-interactions**.

| Field | Value 1 |
| --- | --- |
| Problem | mammalia-kangaroo-interactions |
| Submitter | David E. Bernal Neira, Sergey Gusev |
| Affiliation | Purdue University, Purdue University |
| Date | 2026-12-14 |
| ====== |  |
| Reference | https://github.com/SECQUOIA/qubo-dp-qoblib |
| Best Objective Value | 4.0 |
| Optimality Bound | 4.0 |
| ====== |  |
| Modeling Approach | QUBO / Maximum Independent Set (unblocked suffix bitset DP) |
| # Decision Variables | 17 |
| # Binary Variables | 17 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 108 |
| Coefficients Type | Integer |
| Coefficients Range | -1 - 2 |
| ====== |  |
| Workflow | Load QUBO .qs.xz graph; run 400-restart randomized greedy warm-start; order vertices by reverse degeneracy; run exact unblocked-suffix bitset DP pruned by greedy bitset clique-cover upper bounds. |
| Algorithm Type | Deterministic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0.0 |
| ====== |  |
| Hardware Specifications | AMD EPYC 7643 (48 cores, 96 threads), 994 GiB RAM, Oracle Linux 9.9 x86_64 |
| ====== |  |
| Total Runtime | 0.000530 |
| Time to Solution | N/A |
| CPU Runtime | 0.000530 |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Exact global optimum proved via state-merged search with clique-cover bounding (peak DP states=1); incumbent discovery timestamp not separately logged (Time to Solution=N/A); # Non-Zero Coefficients and signed Coefficients Range refer to aggregated expanded QUBO (-sum x_v + 2 sum_{(u,v) in E} x_u x_v); verified by 07-independentset/check (check_stableset). |
