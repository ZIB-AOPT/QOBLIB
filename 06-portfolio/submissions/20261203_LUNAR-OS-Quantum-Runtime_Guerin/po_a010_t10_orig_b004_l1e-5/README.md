# Submission for po_a010_t10_orig_b004_l1e-5 (po_a010_t10_orig, budget 4, lambda 1e-5)

Solver: LUNAR-OS Quantum Runtime v1.0 (Proprietary, closed source). Hardware: IBM Quantum Heron r2 ibm_marrakesh. Job IDs: see `IBM_JOB_IDS.csv` at the submission root and the root README. AI disclosure: assisted (see root README).

| Field | Value |
| --- | --- |
| Problem | po_a010_t10_orig_b004_l1e-5 |
| Submitter | Marc Guérin |
| Affiliation | Marc Guérin, 23, independent developer, Switzerland |
| Date | Dec. 3, 2026 |
| Best Objective Value | -90777 |
| Optimality Bound | N/A |
| Modeling Approach | Official UQO QUBO (budget 4, lambda 1e-5); exact L5 persistence fixed 30 variables; 32-variable core sent to QPU, 678 variables frozen |
| # Decision Variables | 710 |
| # Non-Zero Coefficients | 25228 |
| # Runs | 3 |
| # Feasible Runs | 3 |
| # Successful Runs | 2 |
| Success Threshold | 0 |
| Total Runtime | 65.074 |
| CPU Runtime | 62.407 |
| QPU Runtime | 2.667 |
| Remarks | Feasible, objective -90777 recomputed by the official checker; best known is -103821, so the gap is 12.6%. 3 runs (jobs dc8odoniuias73adodg0, dc8ofisu51gc73d3kjrg, dc8ojfniuias73adom80): polished best -86916, -90777, -90777. In run 2 a RAW QPU shot reached -90777 (better than the CPU state of that moment, -88336); the polish of the CPU-only state alone also reaches -90777, and so do uniform random shots, so no QPU-specific gain is claimed. CPU runtime = mean over 3 runs of the tabu start state (45 s, 97 s, 45 s on 8 emulated CPU) plus about 70 ms verify+polish. QPU runtime = billed 3+2+3 s over 3 runs (shared jobs). |

The final optimum comes from the CPU polish step; see the honest note in the root README.
