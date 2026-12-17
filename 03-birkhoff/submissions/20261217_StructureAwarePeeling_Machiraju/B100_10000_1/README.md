# Submission for B100_10000_1

This directory contains the submission for the problem **B100_10000_1**.

| Field | Value 1 |
| --- | --- |
| Problem | B100_10000_1 |
| Submitter | Karthikeya Machiraju, Sreekuttan L S |
| Affiliation | Bloq Quantum, Bloq Quantum |
| Date | 2026-12-17 |
| ====== |  |
| Reference | https://arxiv.org/abs/2612.22172 |
| Best Objective Value | 422 |
| Optimality Bound | 100 |
| ====== |  |
| Modeling Approach | No global optimisation model: constructive exact peeling (repeatedly subtract a weighted permutation from the residual). Small instances additionally use an exact model over support permutations (MILP with HiGHS, CP-SAT). Variable counts describe the emitted decomposition: K integer weights and K permutations of length n, K(n+1) integers in total. |
| # Decision Variables | 42622 |
| # Binary Variables | 0 |
| # Integer Variables | 42622 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | N/A |
| Coefficients Type | N/A |
| Coefficients Range | N/A |
| ====== |  |
| Workflow | Regime check from the matrix alone (share of repeated values). Sparse: frequent-value peeling - likely weights read from repeated residual values, Hungarian assignment with consistency costs and an ownership penalty for cells holding another weight. Dense: max-min (bottleneck) peeling with a residual-sum tie-break. Best of a short peel portfolio, then large neighbourhood search re-decomposing groups of 4-24 overlapping terms (randomised peels or exact MILP on small supports), whole-matrix MILP for n<=7, targeted re-runs at 3-5x budget with new seeds, and a CP-SAT exact model warm-started from the incumbent on small instances. Every decomposition is exact by construction and verified with an integer checker and check_birkhoff at tolerance 0. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | AMD Ryzen AI 9 HX 370 (12 cores, 24 threads), 31 GB RAM, Windows 11. Python 3.11, numpy 1.26.4, scipy 1.13.1 (HiGHS), OR-Tools 9.10. Instances ran in parallel, 6-9 worker processes with one BLAS thread each; CP-SAT used 4-6 threads. |
| ====== |  |
| Total Runtime | 3962.23 |
| Time to Solution | 1861.59 |
| CPU Runtime | 3962.23 |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Exact reconstruction verified (integer checker and check_birkhoff, tolerance 0). Best found in workflow stage 'targeted_v3'. Runtimes are process CPU seconds summed over every workflow stage run on this instance (CP-SAT counted as wall time x threads); per-instance wall-clock time was not recorded. Optimality Bound is the row/column non-zero count bound (each permutation covers one cell per row), valid for real-valued weights. Algorithm Type is Stochastic because the peel portfolio and the neighbourhood search are randomised (fixed seeds, CPU-time budgets). # Runs is 1: the decomposition comes from one adaptive multi-stage campaign, not from repeated independent trials, so no run statistics are reported. |
