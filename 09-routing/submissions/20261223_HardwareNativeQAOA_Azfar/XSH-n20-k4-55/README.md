# Submission for XSH-n20-k4-55

This directory contains the submission for the problem **XSH-n20-k4-55**.

| Field | Value 1 |
| --- | --- |
| Problem | XSH-n20-k4-55 |
| Submitter | Talha Azfar |
| Affiliation | Rensselaer Polytechnic Institute |
| Date | 2026-12-23 |
| ====== |  |
| Reference | [Method, timing and validation](../README.md) |
| Best Objective Value | 617 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Exact local Ising models of binary cycle orientations. Maxima per logical model across trials; raw h and J, no offset or padding. |
| # Decision Variables | 3 |
| # Binary Variables | 3 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 5 |
| Coefficients Type | continuous |
| Coefficients Range | [-47.75, 47.75] |
| ====== |  |
| Workflow | Rank full-load partitions by bounds, retain 16. For each distinct customer group measure eight orientation circuits (p=3, two shots). Compare partitions using only measured route orders. No repair. |
| Algorithm Type | Stochastic |
| Paradigm | Quantum Hardware |
| # Runs | 5 |
| # Feasible Runs | 5 |
| # Successful Runs | 5 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | IBM Quantum ibm_chicago (120-qubit Nighthawk); Intel Core i9-13900K (24 cores, 32 threads), Ubuntu 22.04.5 LTS; single controller, BLAS and Rayon threads set to 1. |
| ====== |  |
| Total Runtime | 17.367320554 |
| Time to Solution | 17.367319957 |
| CPU Runtime | 1.667729798 |
| GPU Runtime | N/A |
| QPU Runtime | 0.0384447488 |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | First best trial 1. Shared 55-case job: mean total wall, process CPU and IBM circuit times in seconds for the whole batch, not standalone or additive. TTS to validated case return from batch start. Excludes queue and local compilation. No proof. |
