# Submission for network19

This directory contains the submission for the problem **network19**.

| Field | Value 1 |
| --- | --- |
| Problem | network19 |
| Submitter | Christopher Aleman |
| Affiliation | Axyndra Research |
| Date | 2026-12-08 |
| ====== |  |
| Reference | https://doi.org/10.5281/zenodo.24962918 |
| Best Objective Value | 483750 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Reference integer multicommodity flow model of d3ver0int.zpl, decomposed into a topology search over strongly connected 2-in/2-out digraphs using exact LP strong duality on GPU followed by exact HiGHS LP re-ranking/polishing and HiGHS MILP integral flow certification. |
| # Decision Variables | 6499 |
| # Binary Variables | 342 |
| # Integer Variables | 6157 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 32148 |
| Coefficients Type | Integer |
| Coefficients Range | 1 - 1000000 |
| ====== |  |
| Workflow | Two-wave iterative Warp-native RTX 4090 GPU Primal-Dual Parallel Tempering (256 independent 8-replica ladders = 2,048 concurrent walkers; 72-80 Polyak Entropic Mirror Ascent iterations) with exact CPU HiGHS LP re-ranking (top 192), exact LP QAP/2-exchange/3-cycle/ILS polishing (top 16), and HiGHS MILP integral flow certification. Wave 1 starts 100% from independently sampled random strongly connected 2-in/2-out digraphs (zero reference leakage); Wave 2 seeds 50% of ladders from our own Wave-1 polished optima and 50% from fresh random digraphs. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 2 |
| # Feasible Runs | 2 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | NVIDIA GeForce RTX 4090 (24 GB GDDR6X, Ada Lovelace sm_89, headless compute eGPU) + Intel Core i7-14700HX (20 cores / 28 threads, 16 CPU workers for HiGHS LP/MILP), 64 GB RAM, Windows 11 x86_64. |
| ====== |  |
| Total Runtime | 156.50 |
| Time to Solution | 156.50 |
| CPU Runtime | 66.50 |
| GPU Runtime | 90.00 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | New best-known solution improving prior QOBLIB BKV 492924 by 9174 (1.86%). Heuristic search, so Optimality Bound is N/A. 2-wave GPU-PT (2,048 walkers, 72-80 MWU iters; 90.0s GPU) + exact HiGHS LP QAP/2-exch/3-cycle/ILS polish + HiGHS MILP flow certification (Wave 1 z=486,786 -> Wave 2 z=483,750; pure random starts). Objective recomputed directly from exact integer flows; all d3ver0int.zpl constraints verified. |
