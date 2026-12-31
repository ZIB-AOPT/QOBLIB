# Submission for C125-9

This directory contains the submission for the problem **C125-9**.

| Field | Value 1 |
| --- | --- |
| Problem | C125-9 |
| Submitter | Bruno Loureiro Desidera |
| Affiliation | Independent |
| Date | 2026-12-31 |
| ====== |  |
| Reference | MEA Annealer Engine v15.1 (proprietary LLVM-compiled Ising/QUBO solver) |
| Best Objective Value | 34 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Ising / QUBO formulation with uniform edge penalty (P=1.15), greedy conflict repair, and dynamic vertex-penalty plateau local search |
| # Decision Variables | 125 |
| # Binary Variables | 125 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 912 |
| Coefficients Type | Float |
| Coefficients Range | 0.2875 - 5.8250 |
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
| Total Runtime | 0.0559 |
| Time to Solution | 0.0225 |
| CPU Runtime | 0.0559 |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | 3 independent multi-threaded CPU runs; best=34; per-run=[34, 34, 34]. |
