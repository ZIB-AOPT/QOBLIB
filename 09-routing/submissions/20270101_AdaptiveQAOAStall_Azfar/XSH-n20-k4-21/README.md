# Submission for XSH-n20-k4-21

This directory contains the submission for the problem **XSH-n20-k4-21**.

| Field | Value 1 |
| --- | --- |
| Problem | XSH-n20-k4-21 |
| Submitter | Talha Azfar |
| Affiliation | Rensselaer Polytechnic Institute |
| Date | 2027-01-01 |
| ====== |  |
| Reference | [Protocol and trial records](../README.md) |
| Best Objective Value | 842 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Conditional binary route costs; per-parent maxima across all rounds and trials |
| # Decision Variables | 15 |
| # Binary Variables | 15 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 88 |
| Coefficients Type | integer |
| Coefficients Range | [-240, 836] |
| ====== |  |
| Workflow | Demand-only packing; 64 parents; p=3 QAOA; 1000 shots each; within-route 2-opt after five flat rounds; reference or 100 rounds |
| Algorithm Type | Stochastic |
| Paradigm | Quantum Hardware |
| # Runs | 5 |
| # Feasible Runs | 5 |
| # Successful Runs | 2 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | IBM ibm_chicago (120 qubits); Intel Core i9-13900K; 62 GiB usable; up to two workers; software in README |
| ====== |  |
| Total Runtime | 1865.661758063 |
| Time to Solution | 241.521900163 |
| CPU Runtime | 336.556002152 |
| GPU Runtime | N/A |
| QPU Runtime | 132.005643930 |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Hybrid. Trial 1: whole shot without 2-opt. Threshold relative to own best. TTS to each run minimum. No proof. |
