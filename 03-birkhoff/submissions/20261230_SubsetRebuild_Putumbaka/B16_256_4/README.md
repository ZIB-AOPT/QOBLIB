# Submission for B16_256_4

This directory contains the submission for the problem **B16_256_4**.

| Field | Value 1 |
| --- | --- |
| Problem | B16_256_4 |
| Submitter | Srikanth Putumbaka |
| Affiliation | Independent researcher |
| Date | 2026-12-30 |
| Reference | https://github.com/sriputumbaka/birkhoff-subset-rebuild |
| Best Objective Value | 72 |
| Optimality Bound | N/A |
| Modeling Approach | Exact integer decomposition search (matrix-only; no LP/QUBO model) |
| # Decision Variables | N/A |
| # Binary Variables | N/A |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | N/A |
| Coefficients Type | Integer |
| Coefficients Range | N/A |
| Workflow | Subset rebuild with weight perturbations. Bottleneck matching with Hungarian assignment for the first decomposition, then subset rebuilds with optional integer weight shifts; exact integer arithmetic. Commands: solver 188481312 11902; polish 4027352195 15000 1. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| Hardware Specifications | Apple M2 Pro, 12 CPU cores, 32 GiB RAM, macOS 26, single process; run on the second workstation |
| Total Runtime | 2.294 |
| Time to Solution | 2.294 |
| CPU Runtime | 2.294 |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| Remarks | k = 72 permutation matrices; verified with check_birkhoff at tolerance 0; replays identically from the recorded seeds. AI disclosure: generated (see submission README). |
