# Submission for B3_3_10 (Birkhoff B3_3_10 (qbench_03_sparse))

Solver: LUNAR-OS Quantum Runtime v1.0 (Proprietary, closed source). Hardware: IBM Quantum Heron r2 ibm_marrakesh. Job IDs: see `IBM_JOB_IDS.csv` at the submission root and the root README. AI disclosure: assisted (see root README).

| Field | Value |
| --- | --- |
| Problem | B3_3_10 |
| Submitter | Marc Guérin |
| Affiliation | Marc Guérin, 23, independent developer, Switzerland |
| Date | Dec. 3, 2026 |
| Best Objective Value | 3 |
| Optimality Bound | N/A |
| Modeling Approach | Selection of permutation matrices as QUBO (6 binary variables, 13 terms); integer weights solved classically by a linear system (Python host script) |
| # Decision Variables | 6 |
| # Non-Zero Coefficients | 13 |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| Total Runtime | 3.011 |
| CPU Runtime | 0.0112 |
| QPU Runtime | 3.000 |
| Remarks | One run only (job dc8ojfniuias73adom80, shared with labs025 and the portfolio). The CPU alone already finds k=3 and a 4-qubit circuit finds it trivially (uniform random would too): trivial instance, no quantum contribution. The 126-variable official model was not encoded; only this 6-variable selection core. Weights are computed by a classical linear solve. |

The final optimum comes from the CPU polish step; see the honest note in the root README.
