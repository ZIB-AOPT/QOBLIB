# Submission for network22

This directory contains the submission for the problem **network22**.

| Field | Value 1 |
| --- | --- |
| Problem | network22 |
| Submitter | Christopher Aleman |
| Affiliation | Axyndra Research |
| Date | 2026-12-08 |
| ====== |  |
| Reference | https://doi.org/10.5281/zenodo.24962918 |
| Best Objective Value | 600719 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Reference integer multicommodity flow model of d3ver0int.zpl, decomposed into a topology search over strongly connected 2-in/2-out digraphs using exact LP strong duality on GPU followed by exact HiGHS LP re-ranking/polishing and HiGHS MILP integral flow certification. |
| # Decision Variables | 10165 |
| # Binary Variables | 462 |
| # Integer Variables | 9703 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 50358 |
| Coefficients Type | Integer |
| Coefficients Range | 1 - 1000000 |
| ====== |  |
| Workflow | Zero-reference-leakage vertex-deletion projection from our own random-start Round-2 optimum at N+1 (splicing the deleted vertex's 2 in-neighbors to its 2 out-neighbors and ranking all valid projections on GPU in <5 ms), followed by Warp-native RTX 4090 GPU Primal-Dual Parallel Tempering (2,048 walkers, 72-76 MWU iters), exact CPU HiGHS LP QAP/2-exchange/3-cycle/ILS polishing (top 16), and HiGHS MILP integral flow certification. Reported runtime includes both the upstream random-start N+1 generation and the N+1->N projection/refinement stage. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 3 |
| # Feasible Runs | 3 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | NVIDIA GeForce RTX 4090 (24 GB GDDR6X, Ada Lovelace sm_89, headless compute eGPU) + Intel Core i7-14700HX (20 cores / 28 threads, 16 CPU workers for HiGHS LP/MILP), 64 GB RAM, Windows 11 x86_64. |
| ====== |  |
| Total Runtime | 336.80 |
| Time to Solution | 336.80 |
| CPU Runtime | 126.80 |
| GPU Runtime | 210.00 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | New best-known solution improving prior QOBLIB BKV 618135 by 17416 (2.82%). Heuristic search, so Optimality Bound is N/A. Projected from our own random-start network23 optimum via exact vertex-deletion splice + RTX 4090 GPU-PT (60s GPU) + exact HiGHS LP QAP/2-exch/3-cycle/ILS polish (35s CPU) + HiGHS MILP flow certification; reported runtime (336.8s) includes upstream network23 random-start generation (241.8s). Objective recomputed directly from exact integer flows; all d3ver0int.zpl constraints verified. |
