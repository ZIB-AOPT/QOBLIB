# Submission for XSH-n20-k4-27

This directory contains the submission for the problem **XSH-n20-k4-27**.

| Field | Value 1 |
| --- | --- |
| Problem | XSH-n20-k4-27 |
| Submitter | Talha Azfar |
| Affiliation | Rensselaer Polytechnic Institute |
| Date | 2027-01-01 |
| ====== |  |
| Reference | [Protocol and trial records](../README.md) |
| Best Objective Value | 540 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Conditional binary route costs; per-parent maxima across all rounds and trials |
| # Decision Variables | 15 |
| # Binary Variables | 15 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 84 |
| Coefficients Type | integer |
| Coefficients Range | [-272, 734] |
| ====== |  |
| Workflow | Demand-only packing; 64 parents; p=3 QAOA; 1000 shots each; within-route 2-opt after five flat rounds; reference or 100 rounds |
| Algorithm Type | Stochastic |
| Paradigm | Quantum Hardware |
| # Runs | 5 |
| # Feasible Runs | 5 |
| # Successful Runs | 5 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | IBM ibm_chicago (120 qubits); Intel Core i9-13900K; 62 GiB usable; up to two workers; software in README |
| ====== |  |
| Total Runtime | 802.232250979 |
| Time to Solution | 802.232250979 |
| CPU Runtime | 146.805138035 |
| GPU Runtime | N/A |
| QPU Runtime | 57.610144102 |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Hybrid. Trial 1: 2-opt at final improvement. Threshold relative to own best. TTS to each run minimum. No proof. |
