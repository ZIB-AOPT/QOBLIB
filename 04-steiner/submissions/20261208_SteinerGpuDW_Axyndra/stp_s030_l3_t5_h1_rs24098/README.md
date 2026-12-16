# Submission for stp_s030_l3_t5_h1_rs24098

This directory contains the submission for the problem **stp_s030_l3_t5_h1_rs24098**.

| Field | Value 1 |
| --- | --- |
| Problem | stp_s030_l3_t5_h1_rs24098 |
| Submitter | Christopher Aleman |
| Affiliation | Axyndra Research |
| Date | 2026-12-08 |
| ====== |  |
| Reference | https://doi.org/10.5281/zenodo.24962918 |
| Best Objective Value | 475 |
| Optimality Bound | 459 |
| ====== |  |
| Modeling Approach | Unit-weight node-disjoint Steiner tree packing on the shipped 3D switchbox arc graph: exploits exact unit edge weights (cost == sum_k (\|V_k\| - 1)) and max <= 6 terminals per net (2^(t-1)-1 <= 31 Dreyfus-Wagner masks), paired with exact independent-net lower bounds LB_ind and directed multi-commodity arborescence HiGHS MILP for small-grid global optimality proofs. |
| # Decision Variables | N/A |
| # Binary Variables | N/A |
| # Integer Variables | N/A |
| # Continuous Variables | N/A |
| # Non-Zero Coefficients | N/A |
| Coefficients Type | Integer |
| Coefficients Range | 1 |
| ====== |  |
| Workflow | 100% zero-reference-leakage Steiner-v3 GPU+Exact hybrid: (1) Compute exact global lower bound LB_ind via single-launch block-sync CUDA Dreyfus-Wagner; (2) Run batched multi-start GPU Exact-DW PathFinder (negotiated congestion) across RTX 4090 SMs; (3) Apply exact Red-Sea tie-breaking repulsion (SCALE=10000) to part zero-cost Manhattan plateaus, interleaved with batched GPU 2..4-net exhaustive-order rip-up and batched 4..10-net sub-cluster GPU PathFinder ruin-and-recreate with controlled valley-crossing on auxiliary basins. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 2 |
| # Feasible Runs | 2 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | NVIDIA GeForce RTX 4090 (24 GB GDDR6X, Ada Lovelace sm_89, headless compute eGPU) + Intel Core i7-14700HX (20 cores / 28 threads), 64 GB RAM, Windows 11 x86_64. |
| ====== |  |
| Total Runtime | 33.08 |
| Time to Solution | 33.08 |
| CPU Runtime | 2.09 |
| GPU Runtime | 30.99 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Improves recorded main value (476) to 475 (-1). Note: main records 476 as optimal; this 475 packing passes all node-disjointness and connectivity checks. Optimality Bound 459 is the exact independent-net Dreyfus-Wagner global lower bound LB_ind (no optimality claimed). Zero reference leakage (built strictly from arcs.dat and terms.dat). Total Runtime is inclusive of file loading, LB_ind computation, and all GPU/CPU stages. Independently verified mirroring 04-steiner/check/src/main.rs. |
