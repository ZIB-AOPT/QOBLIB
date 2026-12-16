# Submission for stp_s100_l2_t4_h3_rs24098

This directory contains the submission for the problem **stp_s100_l2_t4_h3_rs24098**.

| Field | Value 1 |
| --- | --- |
| Problem | stp_s100_l2_t4_h3_rs24098 |
| Submitter | Christopher Aleman |
| Affiliation | Axyndra Research |
| Date | 2026-12-16 |
| ====== |  |
| Reference | https://doi.org/10.5281/zenodo.24962918 |
| Best Objective Value | 2728 |
| Optimality Bound | 2687 |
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
| Hardware Specifications | NVIDIA GeForce RTX 4090 (24 GB GDDR6X) + NVIDIA GeForce RTX 3090 (24 GB GDDR6X, Ampere sm_86). |
| ====== |  |
| Total Runtime | 104.44 |
| Time to Solution | 104.44 |
| CPU Runtime | 30.10 |
| GPU Runtime | 74.34 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Deepened Steiner-v3 GPU Exact-DW + multi-cluster ruin-and-recreate: 2730 -> 2728 (new strict all-time #1 (beats prior best PR value 2729 by -1)). Optimality Bound 2687 is the exact independent-net Dreyfus-Wagner lower bound LB_ind. Zero reference leakage (warm-seeded strictly from our own prior solution). Independently verified mirroring 04-steiner/check/src/main.rs. |
