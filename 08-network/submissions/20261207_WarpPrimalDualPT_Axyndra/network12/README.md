# Submission for network12

This directory contains the submission for the problem **network12**.

| Field | Value 1 |
| --- | --- |
| Problem | network12 |
| Submitter | Christopher Aleman |
| Affiliation | Axyndra Research |
| Date | 2026-12-07 |
| ====== |  |
| Reference | https://github.com/Axyndra-Research/axyndra-rg-ising |
| Best Objective Value | 276474 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Reference integer multicommodity flow model of d3ver0int.zpl, decomposed into a topology search over strongly connected 2-in/2-out digraphs using exact LP strong duality on GPU followed by exact HiGHS LP re-ranking/polishing and HiGHS MILP integral flow certification. |
| # Decision Variables | 1585 |
| # Binary Variables | 132 |
| # Integer Variables | 1453 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 7788 |
| Coefficients Type | Integer |
| Coefficients Range | 1 - 1000000 |
| ====== |  |
| Workflow | Warp-native RTX 4090 GPU Primal-Dual Parallel Tempering (128 independent 8-replica ladders = 1,024 concurrent walkers) evaluating the exact LP dual z_LP(G) = max_{w in Delta_E} sum_{s,t} 1000*T[s,t]*d_w(s,t) via warp-parallel Dijkstra and Polyak Entropic Mirror Ascent (56 iters, 230k-1.36M graphs/s). Joint move portfolio: 22% QAP Vertex-Swap(u,v) graph isomorphisms, 40% dual-shadow-price bottleneck 2-exchanges, 18% uniform 2-exchanges, 20% 3-exchanges. Every walker starts from an independently sampled random 2-in/2-out digraph (published solutions are never read). Top 160 distinct candidates are re-evaluated with exact CPU HiGHS LP, top 16 are polished to 2-exchange/vertex-swap local optimality, and the winner's exact integer flows are certified with HiGHS MILP. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | NVIDIA GeForce RTX 4090 (24 GB GDDR6X, Ada Lovelace sm_89, headless compute eGPU) + Intel Core i7-14700HX (20 cores / 28 threads, 16 CPU workers for HiGHS LP/MILP), 64 GB RAM, Windows 11 x86_64. |
| ====== |  |
| Total Runtime | 41.18 |
| Time to Solution | 41.18 |
| CPU Runtime | 21.15 |
| GPU Runtime | 20.03 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Matches published QOBLIB BKV 276474 from pure random starts. Heuristic search, so Optimality Bound is N/A. Evaluated 20,739,144 digraphs on RTX 4090 (1,035,334/s) + 5,166 exact HiGHS LPs + HiGHS MILP flow certification. Objective recomputed directly from exact integer flows; all d3ver0int.zpl constraints verified. |
