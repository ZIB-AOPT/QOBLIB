# Submission for a050_t15_orig_b020_l1e-02

This directory contains the submission for the problem **a050_t15_orig_b020_l1e-02**.

| Field | Value 1 |
| --- | --- |
| Problem | a050_t15_orig_b020_l1e-02 |
| Submitter | Christopher Aleman |
| Affiliation | Axyndra Research |
| Date | 2026-12-08 |
| ====== |  |
| Reference | https://doi.org/10.5281/zenodo.24962918 |
| Best Objective Value | -84973 |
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
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | NVIDIA GeForce RTX 4090 (24 GB GDDR6X, Ada Lovelace sm_89, headless compute eGPU) + Intel Core i7-14700HX (20 cores / 28 threads), 64 GB RAM, Windows 11 x86_64. |
| ====== |  |
| Total Runtime | 43.21 |
| Time to Solution | 37.11 |
| CPU Runtime | 20.42 |
| GPU Runtime | 22.79 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Improves main BKV (-31504) by -53469 on a050_t15_orig_b020_l1e-02. Heuristic Portfolio v2 (420 HiGHS LPs + RTX 4090 exact-int64 2-asset/triplet/window polish + Block-Gibbs single-day PT + exact Viterbi Chain-DP + LNS; Optimality Bound is N/A). Zero reference leakage (built strictly from raw price/covariance files; any multi-run deepening warm-starts strictly from our own prior solution). Total Runtime is inclusive of raw file loading, spectral factorization, LP solves, and all GPU stages. Independently verified bit-exact in exact rational arithmetic matching 06-portfolio/check/src/main.rs. |
