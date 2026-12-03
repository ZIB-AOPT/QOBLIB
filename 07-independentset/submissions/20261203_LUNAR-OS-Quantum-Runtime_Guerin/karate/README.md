# Submission for karate (karate (stable set))

Solver: LUNAR-OS Quantum Runtime v1.0 (Proprietary, closed source). Hardware: IBM Quantum Heron r2 ibm_marrakesh. Job IDs: see `IBM_JOB_IDS.csv` at the submission root and the root README. AI disclosure: assisted (see root README).

| Field | Value |
| --- | --- |
| Problem | karate |
| Submitter | Marc Guérin |
| Affiliation | Marc Guérin, 23, independent developer, Switzerland |
| Date | Dec. 3, 2026 |
| Best Objective Value | 20 |
| Optimality Bound | 20 |
| Modeling Approach | Maximum stable set as QUBO (penalty 2 per edge, -1 per node) |
| # Decision Variables | 34 |
| # Non-Zero Coefficients | 112 |
| # Runs | 3 |
| # Feasible Runs | 3 |
| # Successful Runs | 3 |
| Success Threshold | 0 |
| Total Runtime | 2.387 |
| CPU Runtime | 0.0536 |
| QPU Runtime | 2.333 |
| Remarks | Only 3 runs (jobs dc8odoniuias73adodg0 with 512 shots, dc8oriku51gc73d3l5og and dc8p0reuqakc73dqp880 with 256 shots): fewer than the 5 recommended because of the 600 s open-plan QPU quota. Final size 20 in all 3 runs, but obtained by the CPU L5 1/2-bit polish; the CPU-only start state was already 20. Best raw feasible QPU shot: 13, 15, 16. The QPU shots do carry real signal (mean encoded energy -3.75 vs about +21 random) but add nothing to the final result. CPU runtime includes the 47 ms CPU start-state solve. QPU runtime = billed 3+2+2 s over 3 runs (shared jobs). |

The final optimum comes from the CPU polish step; see the honest note in the root README.
