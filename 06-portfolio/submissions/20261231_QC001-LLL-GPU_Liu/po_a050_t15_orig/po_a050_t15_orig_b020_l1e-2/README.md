# Submission for po_a050_t15_orig_b020_l1e-2

This directory contains the submission for the problem **po_a050_t15_orig_b020_l1e-2**.

| Field | Value 1 |
| --- | --- |
| Problem | po_a050_t15_orig_b020_l1e-2 |
| Submitter | Rui Liu |
| Affiliation | Beijing Langkong Quantum Technology Co., Ltd. |
| Date | 2026-12-31 |
| ====== |  |
| Reference | QC001-LLL-GPU (Multi-Permutation LLL-CVP + GPU Nullspace Parallel Tempering + Viterbi LNS); see submission root README.md |
| Best Objective Value | -84973 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Integer Quadratic Program (Canonical Dominance Form, lo*sh=0, z in {-3..+3}^n) |
| # Decision Variables | 750 |
| # Binary Variables | 0 |
| # Integer Variables | 750 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 39935 |
| Coefficients Type | Integer |
| Coefficients Range | Linear: -8277 - 6532; Quadratic: -14620 - 163044 |
| ====== |  |
| Workflow | Exact rational Zimpl parameter parsing -> Multi-Permutation LLL Lattice Basis Reduction on Cholesky(R_t+alpha*I) -> Joint/Conditional Continuous QP + Randomized Klein Nearest-Plane CVP -> GPU Parallel Tempering with LLL Nullspace Jumps (1,024 replicas) -> Exact Pool Viterbi + 2-Asset Multi-Period Viterbi & 3-Asset Conditional Polish |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0.0001 |
| ====== |  |
| Hardware Specifications | 1x NVIDIA GeForce RTX 4090 (48GB) + 8 CPU threads (Dual Intel Xeon Gold 6530, 64C/128T, 1.0 TiB ECC DDR5 RAM) |
| ====== |  |
| Total Runtime | 191.61 |
| Time to Solution | 191.61 |
| CPU Runtime | 26.80 |
| GPU Runtime | 164.81 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Strictly improves prior QOBLIB BKS by 53,469 (-31504 -> -84973). Verified in exact rational arithmetic matching check_portfolio. |
