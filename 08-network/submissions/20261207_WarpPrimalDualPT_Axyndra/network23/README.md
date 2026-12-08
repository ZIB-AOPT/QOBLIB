# Submission for network23

This directory contains the submission for the problem **network23**.

| Field | Value 1 |
| --- | --- |
| Problem | network23 |
| Submitter | Christopher Aleman |
| Affiliation | Axyndra Research |
| Date | 2026-12-07 |
| ====== |  |
| Reference | https://github.com/Axyndra-Research/axyndra-rg-ising |
| Best Objective Value | 645643 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Reference integer multicommodity flow model of d3ver0int.zpl, decomposed into a topology search over strongly connected 2-in/2-out digraphs using exact LP strong duality on GPU followed by exact HiGHS LP re-ranking/polishing and HiGHS MILP integral flow certification. |
| # Decision Variables | 11639 |
| # Binary Variables | 506 |
| # Integer Variables | 11133 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 57684 |
| Coefficients Type | Integer |
| Coefficients Range | 1 - 1000000 |
| ====== |  |
| Workflow | Warp-native RTX 4090 GPU Primal-Dual Parallel Tempering (128 independent 8-replica ladders = 1,024 concurrent walkers) evaluating the exact LP dual z_LP(G) = max_{w in Delta_E} sum_{s,t} 1000*T[s,t]*d_w(s,t) via warp-parallel Dijkstra and Polyak Entropic Mirror Ascent (56 iters, 230k-1.36M graphs/s). Joint move portfolio: 22% QAP Vertex-Swap(u,v) graph isomorphisms, 40% dual-shadow-price bottleneck 2-exchanges, 18% uniform 2-exchanges, 20% 3-exchanges. Every walker starts from an independently sampled random 2-in/2-out digraph (published solutions are never read). Top 160 distinct candidates are re-evaluated with exact CPU HiGHS LP, top 16 are polished to 2-exchange/vertex-swap local optimality, and the winner's exact integer flows are certified with HiGHS MILP. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 2 |
| # Feasible Runs | 2 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | NVIDIA GeForce RTX 4090 (24 GB GDDR6X, Ada Lovelace sm_89, headless compute eGPU) + Intel Core i7-14700HX (20 cores / 28 threads, 16 CPU workers for HiGHS LP/MILP), 64 GB RAM, Windows 11 x86_64. |
| ====== |  |
| Total Runtime | 121.63 |
| Time to Solution | 121.63 |
| CPU Runtime | 34.07 |
| GPU Runtime | 87.56 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | New best-known solution improving prior QOBLIB BKV 659369 by 13726 (2.08%). Heuristic search, so Optimality Bound is N/A. Evaluated 20,363,264 digraphs on RTX 4090 (232,552/s) + 6,463 exact HiGHS LPs + HiGHS MILP flow certification. Objective recomputed directly from exact integer flows; all d3ver0int.zpl constraints verified. |
