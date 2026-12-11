# Submission for network24

This directory contains the submission for the problem **network24**.

| Field | Value 1 |
| --- | --- |
| Problem | network24 |
| Submitter | Tarlan Bahadori |
| Affiliation | University of California, Riverside |
| Date | 2026-12-10 |
| ====== |  |
| Reference | https://github.com/tarlaun/qoblib-netdesign |
| Best Objective Value | 661089 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Reference integer multicommodity flow model d3ver0int.zpl, decomposed into a search over simple 2-in/2-out digraphs whose energy is the exact min-congestion multicommodity flow LP of the candidate topology; the LP dual (arc-length weights and shortest-path distances) is used as a lower bound that screens candidate topologies before an LP is solved |
| # Decision Variables | 13249 |
| # Binary Variables | 552 |
| # Integer Variables | 12697 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 64584 |
| Coefficients Type | Integer |
| Coefficients Range | 1 - 1000000 |
| ====== |  |
| Workflow | No pre-processing. Iterated simulated annealing with multi-start over 2-in/2-out digraphs: degree-preserving 2-exchanges (70%) and 3-exchanges (30%) of arc heads; the Metropolis threshold of each proposal is drawn first and a targeted dual ascent (at most 60 Polyak subgradient steps on arc weights, started from the transferred optimal duals of the current topology, each step n shortest-path trees) tries to prove that the candidate's LP value exceeds it; proven candidates are rejected without an LP, which never changes an accept/reject decision; exact LP values and bounds are cached under a Zobrist hash of the arc set. Surviving candidates are evaluated with the exact source-aggregated min-congestion LP (HiGHS dual simplex, warm-started). A cycle cools geometrically from 0.5% (first cycle of a basin, random start) or 0.3% (reheat from the basin incumbent) to 0.05% of the incumbent energy over 3000 resp. 500 search calls at n=24 (scaled by (2n/48)^2), is held until frozen and polished to a 2-exchange local optimum; a new random basin starts after 20 reheats without improvement. Published solutions are never read by the search. Post-processing: the integral routing of each run's best topology is recovered by solving d3ver0int.zpl with x fixed (Gurobi) and the solution is verified with 08-network/check. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 10 |
| # Feasible Runs | 10 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | Apple M3 Pro (Mac15,6), 11 cores (5 performance + 6 efficiency), 18 GB unified memory, macOS 27.0, arm64. Each run is single-threaded; five runs were executed at a time. |
| ====== |  |
| Total Runtime | 600.053 |
| Time to Solution | 417.197 |
| CPU Runtime | 595.882 |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Heuristic: no bound over topologies is produced, so the optimality bound is N/A. 10 independent runs (seeds 0-9) with a fixed wall-clock budget per run; runtimes are averages over the runs; time to solution is the average over runs of the time of each run's last improvement; successful runs are those reaching this submission's own best value (threshold 0). The objective is the maximum arc load recomputed from the integer flows. Verified with 08-network/check. |
