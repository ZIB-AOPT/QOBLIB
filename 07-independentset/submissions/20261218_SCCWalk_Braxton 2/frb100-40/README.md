# Submission for frb100-40

This directory contains the submission for the problem **frb100-40** (updated 2026-12-19 with verified size-98 best-known solution).

| Field | Value 1 (30-min runs) | Value 2 (Overnight run) |
| --- | --- | --- |
| Problem | frb100-40 | frb100-40 |
| Submitter | Stan Braxton | Stan Braxton |
| Affiliation | Green Collar Industries Inc. | Green Collar Industries Inc. |
| Date | 2026-12-18 | 2026-12-19 |
| Reference | https://greencollarindustries.com | https://greencollarindustries.com |
| Best Objective Value | 97 | 98 |
| Optimality Bound | N/A | N/A |
| Modeling Approach | Direct graph search (no MIP or QUBO model): minimum vertex cover local search where the stable set is the complement of the vertex cover | Direct graph search (no MIP or QUBO model): minimum vertex cover local search where the stable set is the complement of the vertex cover |
| # Decision Variables | 4000 | 4000 |
| # Binary Variables | 4000 | 4000 |
| # Integer Variables | 0 | 0 |
| # Continuous Variables | 0 | 0 |
| # Non-Zero Coefficients | N/A | N/A |
| Coefficients Type | N/A | N/A |
| Coefficients Range | N/A | N/A |
| Workflow | Greedy initial vertex cover followed by L2-resident NuMVC / Strong Configuration Checking (SCCWalk) two-stage exchange with edge weighting and multiplicative forgetting (rho = 0.30, gamma in {V/2, V/4}) across 6 independent portfolio threads; stable set extracted as complement of best cover and independently verified with QOBLIB check_stableset. | Greedy initial vertex cover followed by L2-resident NuMVC / Strong Configuration Checking (SCCWalk) two-stage exchange with edge weighting and multiplicative forgetting (rho = 0.30, gamma in {V/2, V/4}) across 4 independent portfolio threads; winning T01 (SCC-2E, gamma = V/4) found stable set size 98 at 12301.51 s, independently verified with QOBLIB check_stableset v2.0. |
| Algorithm Type | Stochastic | Stochastic |
| Paradigm | Classical | Classical |
| # Runs | 6 | 4 |
| # Feasible Runs | 6 | 4 |
| # Successful Runs | 3 | 1 |
| Success Threshold | 0 | 0 |
| Hardware Specifications | Apple M5 Pro (15 CPU cores), 24 GB unified memory, macOS 26.5.2; C++20 compiled with Apple clang 21.0.0 (-O3 -mcpu=native -pthread); 6 concurrent single-threaded runs on performance cores | Apple M5 Pro (15 CPU cores), 24 GB unified memory, macOS 26.5.2; C++20 compiled with Apple clang 21.0.0 (-O3 -mcpu=native -pthread); 4 concurrent single-threaded runs on performance cores |
| Total Runtime | 1800.00 | 27100.00 |
| Time to Solution | 356.28 | 12301.51 |
| CPU Runtime | 1800.00 | 27100.00 |
| GPU Runtime | N/A | N/A |
| QPU Runtime | N/A | N/A |
| Other HW Runtime | N/A | N/A |
| Remarks | 6 independent runs (base seed 20261218, 1800.0 s budget): 3/6 runs reached 97 (fastest 236.16 s) and 3/6 reached 96. | 4 independent runs (base seed 2026121904, run stopped at ~27100 s after hitting size 98): T00 (SCC-1E) hit 97 at 122.29 s; T01 (SCC-2E) hit new best-known size 98 at 12301.51 s (9949.54M steps). Solution independently verified by QOBLIB check_stableset v2.0 (size 98, 0 conflicts). |
