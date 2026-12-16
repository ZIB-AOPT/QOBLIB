# Submission for a050_t10_s02_b020_l1e-02

This directory contains the submission for the problem **a050_t10_s02_b020_l1e-02**.

| Field | Value 1 |
| --- | --- |
| Problem | a050_t10_s02_b020_l1e-02 |
| Submitter | Christopher Aleman |
| Affiliation | Axyndra Research |
| Date | 2026-12-16 |
| ====== |  |
| Reference | https://doi.org/10.5281/zenodo.24962918 |
| Best Objective Value | -70439 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Reference binary quadratic model of bqp_u3_c10.zpl in exact zround int64 arithmetic, decomposed via exact low-rank spectral covariance factorization (rank r = 29) into piecewise-linearized Factor-LP relaxations paired with warp-native GPU exact-int64 2-asset/3-asset-triplet/multi-day-window polish, Block-Gibbs single-day PT (with 4-asset atomic swaps), and exact Viterbi Chain-DP multi-period stitching. |
| # Decision Variables | N/A |
| # Binary Variables | N/A |
| # Integer Variables | N/A |
| # Continuous Variables | N/A |
| # Non-Zero Coefficients | N/A |
| Coefficients Type | Integer |
| Coefficients Range | N/A |
| ====== |  |
| Workflow | 100% zero-reference-leakage hybrid solver (Portfolio v2): combines Rank-29 Spectral-Factor-LP multi-scale rounding and conditional neighbor-aligned LP waves with five warp-native exact-int64 RTX 4090 CUDA kernels (full-T single-asset Chain-DP, exhaustive 2-asset hedged/swap polish, 3-asset hedged-triplet polish, multi-day contiguous-window [t1..t2] 2-asset polish, and forward-backward Block-Gibbs conditional single-day Parallel Tempering with 4-asset atomic swaps), coupled to neighbor-conditioned elite pools, GPU-LNS waves, and exact Viterbi Chain-DP stitching. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 4 |
| # Feasible Runs | 4 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | NVIDIA GeForce RTX 4090 (24 GB GDDR6X) + NVIDIA DGX Spark GB10 (121 GiB unified memory, sm_121). |
| ====== |  |
| Total Runtime | 863.44 |
| Time to Solution | 863.44 |
| CPU Runtime | 200.81 |
| GPU Runtime | 662.63 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Synthetic Multi-Day Zero-Turnover Highway Viterbi + Spectral-Factor-LP GPU Hybrid deepening: -65,697 -> -70,439 (matches all-time #1 across all open PRs; completes 192/192 undefeated sweep of 06-portfolio). Zero reference leakage; independently verified in exact rational arithmetic. |
