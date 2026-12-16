# Submission for a050_t10_s01_b020_l1e-02

This directory contains the submission for the problem **a050_t10_s01_b020_l1e-02**.

| Field | Value 1 |
| --- | --- |
| Problem | a050_t10_s01_b020_l1e-02 |
| Submitter | Christopher Aleman |
| Affiliation | Axyndra Research |
| Date | 2026-12-16 |
| ====== |  |
| Reference | https://doi.org/10.5281/zenodo.24962918 |
| Best Objective Value | -15251 |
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
| Hardware Specifications | NVIDIA GeForce RTX 4090 (24 GB GDDR6X, Ada Lovelace sm_89) + Intel Core i7-14700HX, 64 GB RAM. |
| ====== |  |
| Total Runtime | 146.06 |
| Time to Solution | 146.06 |
| CPU Runtime | 48.62 |
| GPU Runtime | 97.44 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Unconditioned-Pool GPU Viterbi + Full-Horizon RTX 4090 PT deepening: -10,614 -> -15,251 (new strict all-time #1, beating prior best PR #105 -11,605 by -3,646 and main -2,248 by -13,003). Zero reference leakage; independently verified in exact rational arithmetic. |
