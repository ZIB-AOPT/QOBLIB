# Submission for po_a400_t10_orig_b100_l1e-2

This directory contains the submission for the problem **po_a400_t10_orig_b100_l1e-2**.

| Field | Value 1 |
| --- | --- |
| Problem | po_a400_t10_orig_b100_l1e-2 |
| Submitter | Rui Liu |
| Affiliation | Beijing Langkong Quantum Technology Co., Ltd. |
| Date | 2026-12-31 |
| ====== |  |
| Reference | QC001-SubspaceLLL-GPU (Active-Set Subspace-LLL CVP + Shared-Memory GPU PT + Viterbi LNS); see submission root README.md |
| Best Objective Value | -1790909 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Integer Quadratic Program (Canonical Dominance Form, lo*sh=0, z in {-3..+3}^n) |
| # Decision Variables | 4000 |
| # Binary Variables | 0 |
| # Integer Variables | 4000 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 1611632 |
| Coefficients Type | Integer |
| Coefficients Range | Linear: -15242 - 8886; Quadratic: -110962 - 929687 |
| ====== |  |
| Workflow | Exact rational Zimpl parameter parsing -> Full-Dimension Joint T-Day FISTA QP -> Active-Set Subspace-LLL (K=64) Klein CVP -> Full-Dimension 128-Thread-Block Shared-Memory GPU Parallel Tempering (512 replicas, sparse LLL nullspace jumps) -> Exact Pool Viterbi + Restricted 2-Asset Multi-Period Viterbi + Conditional Subspace-LLL LNS |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0.0001 |
| ====== |  |
| Hardware Specifications | 1x NVIDIA GeForce RTX 4090 (48GB) + 8 CPU threads (Dual Intel Xeon Gold 6530, 64C/128T, 1.0 TiB ECC DDR5 RAM) |
| ====== |  |
| Total Runtime | 51.21 |
| Time to Solution | 51.21 |
| CPU Runtime | 31.21 |
| GPU Runtime | 20.00 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | First-ever QOBLIB solution for po_a400_t10_orig_b100_l1e-2 (n=400, T=10, B=100, lambda=0.01). Double-verified in exact rational arithmetic matching check_portfolio. |
