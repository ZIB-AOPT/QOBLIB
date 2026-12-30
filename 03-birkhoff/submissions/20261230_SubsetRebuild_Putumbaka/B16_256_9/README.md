# Submission for B16_256_9

This directory contains the submission for the problem **B16_256_9**.

| Field | Value 1 |
| --- | --- |
| Problem | B16_256_9 |
| Submitter | Srikanth Putumbaka |
| Affiliation | Independent researcher |
| Date | 2026-12-30 |
| Reference | https://github.com/sriputumbaka/birkhoff-subset-rebuild |
| Best Objective Value | 71 |
| Optimality Bound | N/A |
| Modeling Approach | Exact integer decomposition search (matrix-only; no LP/QUBO model) |
| # Decision Variables | N/A |
| # Binary Variables | N/A |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | N/A |
| Coefficients Type | Integer |
| Coefficients Range | N/A |
| Workflow | Simulated annealing on partial matching decompositions. Bottleneck matching with Hungarian assignment for the first decomposition, then simulated annealing on partial matching decompositions; exact integer arithmetic. Commands: solver 3886370674 4675; anneal 3403059865 15000 11. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| Hardware Specifications | Apple M2 Pro, 12 CPU cores, 32 GiB RAM, macOS 26, single process; run on the second workstation |
| Total Runtime | 0.943 |
| Time to Solution | 0.943 |
| CPU Runtime | 0.943 |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| Remarks | k = 71 permutation matrices; verified with check_birkhoff at tolerance 0; replays identically from the recorded seeds. AI disclosure: generated (see submission README). |
