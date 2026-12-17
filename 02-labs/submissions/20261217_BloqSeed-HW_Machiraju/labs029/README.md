# Submission for labs029

This directory contains the submission for the problem **labs029**.

| Field | Value 1 |
| --- | --- |
| Problem | labs029 |
| Submitter | Karthikeya Machiraju, Sreekuttan L S |
| Affiliation | Bloq Quantum, Bloq Quantum |
| Date | 2026-12-17 |
| ====== |  |
| Reference | https://arxiv.org/abs/2612.22202 |
| Best Objective Value | 62 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | HUBO restricted to centered skew-symmetric sequences ((N-1)/2 binary variables), pruned to the largest-magnitude terms |
| # Decision Variables | 14 |
| # Binary Variables | 14 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 293 |
| Coefficients Type | integer |
| Coefficients Range | {-24, 24} |
| ====== |  |
| Workflow | Pre-processing: the LABS energy for N = 29 is restricted to centered skew-symmetric sequences and written as a polynomial in 14 spins (one qubit each; 293 terms of weight one to four); only the K = 30 terms with the largest \|coefficient\| are kept. Main algorithm: one first-order Trotter step of a continuous-time quantum walk from \|+>^14: phase layer exp(-i theta H_K) with theta = 0.1/N, then mixer exp(i beta sum_i X_i) with beta = 0.2; no variational optimisation. The commuting Z-rotations are synthesised with Qiskit's rustiq plugin and transpiled at optimisation level 3 (best of three seeds; 146/148 two-qubit gates). Run on ibm_kingston and ibm_fez with dynamical decoupling and Pauli twirling; no readout mitigation. Post-processing: none; each measured bitstring is mapped to its skew-symmetric sequence and scored, and the lowest-energy raw sample of each run is reported. |
| Algorithm Type | Stochastic |
| Paradigm | Quantum Hardware |
| # Runs | 6 |
| # Feasible Runs | 6 |
| # Successful Runs | 5 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | QPU: ibm_kingston and ibm_fez (IBM Heron), Qiskit Runtime SamplerV2 |
| ====== |  |
| Total Runtime | 1.76 |
| Time to Solution | N/A |
| CPU Runtime | N/A |
| GPU Runtime | N/A |
| QPU Runtime | 1.76 |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | LABS is unconstrained, so every run is feasible. A run is one interleaved repeat on one processor (3 repeats on each of ibm_kingston and ibm_fez); Best Objective Value is the lowest raw sample over all runs. With Success Threshold 0, # Successful Runs counts runs whose best sample equals this Best Objective Value; for reference, the QOBLIB proven optimum is 62, reached in 5 of 6 runs. The circuit can only output skew-symmetric sequences. Each job also contained matched-control circuits (same gates, random coefficient signs) and other lengths; QPU Runtime is the job's QPU time apportioned by the shot share of one run's circuit, averaged over runs (an estimate). Total Runtime equals QPU Runtime: classical scoring time was not recorded and is negligible. Optimality Bound is N/A because the method derives no bound. Time is reported in seconds. |
