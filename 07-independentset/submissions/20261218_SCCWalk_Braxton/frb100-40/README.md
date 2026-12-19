# Submission for frb100-40

This directory contains the submission for the problem **frb100-40**.

| Field | Value |
| --- | --- |
| Problem | frb100-40 |
| Submitter | Stan Braxton |
| Affiliation | Green Collar Industries Inc. |
| Date | 2026-12-18 |
| Reference | https://greencollarindustries.com |
| Best Objective Value | 97 |
| Optimality Bound | N/A |
| Modeling Approach | Direct graph search (no MIP or QUBO model): minimum vertex cover local search where the stable set is the complement of the vertex cover |
| # Decision Variables | 4000 |
| # Binary Variables | 4000 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | N/A |
| Coefficients Type | N/A |
| Coefficients Range | N/A |
| Workflow | Greedy initial vertex cover followed by L2-resident NuMVC / Strong Configuration Checking (SCCWalk) two-stage exchange with edge weighting and multiplicative forgetting (rho = 0.30, gamma in {V/2, V/4}) across 6 independent portfolio threads (3 SCC + 3 CC, 1E/2E uncovered-edge sampling); stable set extracted as complement of best cover and independently verified with QOBLIB check_stableset. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 6 |
| # Feasible Runs | 6 |
| # Successful Runs | 3 |
| Success Threshold | 0 |
| Hardware Specifications | Apple M5 Pro (15 CPU cores), 24 GB unified memory, macOS 26.5.2; C++20 compiled with Apple clang 21.0.0 (-O3 -mcpu=native -pthread); 6 concurrent single-threaded runs on performance cores |
| Total Runtime | 1800.00 |
| Time to Solution | 356.28 |
| CPU Runtime | 1800.00 |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| Remarks | 6 independent runs (base seed 20261218, 1800.0 s wall-clock budget per run): 3/6 runs reached the standing best-known stable set size 97 (T5 CC-1E: 97 at 236.16 s; T0 SCC-1E: 97 at 791.36 s; T2 SCC-1E: 97 at 807.11 s) and 3/6 runs reached 96 (T1 SCC-2E: 96 at 80.15 s; T3 CC-1E: 96 at 101.65 s; T4 CC-2E: 96 at 121.25 s). Mean time to each run's best = 356.28 s; mean time to 97 across successful runs = 611.54 s; fastest time to 97 = 236.16 s. Solution independently verified by QOBLIB check_stableset v2.0 (size 97, 0 conflicts). |
