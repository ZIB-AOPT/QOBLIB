# Submission for frb50-23-3

This directory contains the submission for the problem **frb50-23-3**.

| Field | Value 1 |
| --- | --- |
| Problem | frb50-23-3 |
| Submitter | Bruno Loureiro Desidera |
| Affiliation | Independent |
| Date | 2026-12-31 |
| ====== |  |
| Reference | MEA Annealer Engine v15.1 (proprietary LLVM-compiled Ising/QUBO solver) |
| Best Objective Value | 48 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Ising / QUBO formulation with uniform edge penalty (P=1.15), greedy conflict repair, and dynamic vertex-penalty plateau local search |
| # Decision Variables | 1150 |
| # Binary Variables | 1150 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 82218 |
| Coefficients Type | Float |
| Coefficients Range | 0.2875 - 58.1500 |
| ====== |  |
| Workflow | Hybrid Ising simulated annealing (cos*exp schedule, T0=1.2) compiled via Numba LLVM across 16 CPU threads, followed by greedy conflict repair, (1,2)-swap, and reservoir-sampled dynamic local search. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 3 |
| # Feasible Runs | 3 |
| # Successful Runs | 2 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | AMD Ryzen Laptop CPU (16 logical threads), 24 GB DDR4-3200 RAM, Windows 11, Python 3.11 + Numba LLVM |
| ====== |  |
| Total Runtime | 0.6120 |
| Time to Solution | 0.3721 |
| CPU Runtime | 0.6120 |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | 3 independent multi-threaded CPU runs; best=48; per-run=[48, 48, 47]. |
