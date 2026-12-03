# Submission for labs025 (LABS N = 25)

Solver: LUNAR-OS Quantum Runtime v1.0 (Proprietary, closed source). Hardware: IBM Quantum Heron r2 ibm_marrakesh. Job IDs: see `IBM_JOB_IDS.csv` at the submission root and the root README. AI disclosure: assisted (see root README).

| Field | Value |
| --- | --- |
| Problem | labs025 |
| Submitter | Marc Guérin |
| Affiliation | Marc Guérin, 23, independent developer, Switzerland |
| Date | Dec. 3, 2026 |
| Best Objective Value | 36 |
| Optimality Bound | 36 |
| Modeling Approach | PUBO (native-k, 2-body + 4-body terms); symmetry lock s0=s1=+1 gives 23 qubits |
| # Decision Variables | 25 |
| # Non-Zero Coefficients | 1222 |
| # Runs | 8 |
| # Feasible Runs | 8 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| Total Runtime | 1.396 |
| CPU Runtime | 0.0212 |
| QPU Runtime | 1.375 |
| Remarks | Run = one 512-shot QPU lot followed by CPU verification+polish. Result per run = best energy after polishing the QPU shots: 60,60,36,64,52,48,44,52. E=36 reached in 1 of 8 runs (job dc8ojfniuias73adom80); raw QPU shots were far from optimal (best raw 96) and WORSE than uniform random on average (mean energy ~400 vs ~300). The same polish on uniform random shots reached 36 in 1 of 40 batches (control, 0 s QPU), so the optimum cannot be attributed to the QPU. CPU-only start state: 48. QPU runtime = billed seconds of 4 shared jobs (3+2+3+3 s) divided by 8 runs; jobs also carried other instances, so not separable per instance. CPU runtime = mean emulated verify+polish time per run (about 9.7 ms) plus about 11.5 ms for the exact filter. Total = QPU+CPU, queue excluded. |

The final optimum comes from the CPU polish step; see the honest note in the root README.
