# Submission for a400_t10_orig_b100_l1e-04

This directory contains the submission for the problem **a400_t10_orig_b100_l1e-04**.

| Field | Value 1 |
| --- | --- |
| Problem | a400_t10_orig_b100_l1e-04 |
| Submitter | Christopher Aleman |
| Affiliation | Axyndra Research |
| Date | 2026-12-08 |
| ====== |  |
| Reference | https://doi.org/10.5281/zenodo.24962918 |
| Best Objective Value | -2169138 |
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
| Workflow | 100% zero-reference-leakage hybrid solver (Portfolio v1): (1) Compute exact spectral eigendecomposition H_t = F_t^T F_t (rank r = 29) of each period's exact zround risk matrix; (2) Solve diverse per-day Rank-r piecewise-linearized Factor LPs via HiGHS (reusing sparse CSC constraint matrices); (3) Generate 192-320 multi-scale feasible integer roundings and polish in parallel on RTX 4090 via warp-native exact-int64 CUDA kernels combining full-T-period single-asset Chain-DP and exhaustive O(T*N^2) 2-asset hedged/swap sweeps (0-bit drift vs BigRational checker); (4) Stitch per-day elite pools via exact Viterbi Chain-DP; (5) Run 1-3 conditional neighbor-aligned Factor-LP waves and 3-10 GPU-LNS destroy-and-repair waves. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | NVIDIA GeForce RTX 4090 (24 GB GDDR6X, Ada Lovelace sm_89, headless compute eGPU) + Intel Core i7-14700HX (20 cores / 28 threads), 64 GB RAM, Windows 11 x86_64. |
| ====== |  |
| Total Runtime | 39.56 |
| Time to Solution | 37.91 |
| CPU Runtime | 25.89 |
| GPU Runtime | 13.67 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | First submission for open main instance a400_t10_orig_b100_l1e-04. Heuristic Spectral-Factor-LP (126 HiGHS LPs) + RTX 4090 warp-native exact-int64 polish + exact Viterbi Chain-DP + GPU-LNS waves (Optimality Bound is N/A). Zero reference leakage (built strictly from raw price/covariance files; any multi-run deepening warm-starts strictly from our own prior solution). Total Runtime is inclusive of raw file loading, spectral factorization, LP solves, and all GPU stages. Independently verified bit-exact in exact rational arithmetic matching 06-portfolio/check/src/main.rs. |
