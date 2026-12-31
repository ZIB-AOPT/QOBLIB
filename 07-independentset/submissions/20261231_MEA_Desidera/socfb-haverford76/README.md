# Submission for socfb-haverford76

This directory contains the submission for the problem **socfb-haverford76**.

| Field | Value 1 |
| --- | --- |
| Problem | socfb-haverford76 |
| Submitter | Bruno Loureiro Desidera |
| Affiliation | Independent |
| Date | 2026-12-31 |
| ====== |  |
| Reference | MEA Annealer Engine v15.1 (proprietary LLVM-compiled Ising/QUBO solver) |
| Best Objective Value | 282 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Ising / QUBO formulation with uniform edge penalty (P=1.15), greedy conflict repair, and dynamic vertex-penalty plateau local search |
| # Decision Variables | 1446 |
| # Binary Variables | 1446 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 61035 |
| Coefficients Type | Float |
| Coefficients Range | -0.2125 - 107.3125 |
| ====== |  |
| Workflow | Hybrid Ising simulated annealing (cos*exp schedule, T0=1.2) compiled via Numba LLVM across 16 CPU threads, followed by greedy conflict repair, (1,2)-swap, and reservoir-sampled dynamic local search. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 3 |
| # Feasible Runs | 3 |
| # Successful Runs | 3 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | AMD Ryzen Laptop CPU (16 logical threads), 24 GB DDR4-3200 RAM, Windows 11, Python 3.11 + Numba LLVM |
| ====== |  |
| Total Runtime | 0.4707 |
| Time to Solution | 0.2764 |
| CPU Runtime | 0.4707 |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | 3 independent multi-threaded CPU runs; best=282; per-run=[282, 282, 282]. |
