# Submission for po_a010_t15_orig_b004_l1e-2

This directory contains the submission for the problem **po_a010_t15_orig_b004_l1e-2**.

| Field | Value 1 |
| --- | --- |
| Problem | po_a010_t15_orig_b004_l1e-2 |
| Submitter | Rui Liu |
| Affiliation | Beijing Langkong Quantum Technology Co., Ltd. |
| Date | 2026-12-31 |
| ====== |  |
| Reference | QC001-ExactDP-GPU (Canonical Dominance + Exhaustive GPU Viterbi DP); see submission root README.md |
| Best Objective Value | -1500 |
| Optimality Bound | -1500 |
| ====== |  |
| Modeling Approach | Integer Quadratic Program (Canonical Dominance Form, lo*sh=0, z in {-3..+3}^n) |
| # Decision Variables | 150 |
| # Binary Variables | 0 |
| # Integer Variables | 150 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 2180 |
| Coefficients Type | Integer |
| Coefficients Range | Linear: -5444 - 4596; Quadratic: -11828 - 163044 |
| ====== |  |
| Workflow | Exact rational Zimpl parameter parsing -> Canonical Dominance Reduction (lo*sh=0) -> Exhaustive GPU Viterbi Dynamic Programming over all 8,341 feasible daily states -> Exact rational verification |
| Algorithm Type | Deterministic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | 1x NVIDIA GeForce RTX 4090 (48GB), Dual Intel Xeon Gold 6530 (64C/128T), 1.0 TiB ECC DDR5 RAM |
| ====== |  |
| Total Runtime | 0.0240 |
| Time to Solution | 0.0240 |
| CPU Runtime | N/A |
| GPU Runtime | 0.0240 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Mathematically proven global optimum certified by exhaustive GPU Viterbi DP over all 8,341 canonical daily states (proof of canonical dominance lo*sh=0 in root README.md). Verified in exact rational arithmetic matching check_portfolio. |
