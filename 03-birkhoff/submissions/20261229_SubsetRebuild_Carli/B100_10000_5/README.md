# Submission for B100_10000_5

This directory contains the submission for the problem **B100_10000_5**.

| Field | Value 1 |
| --- | --- |
| Problem | B100_10000_5 |
| Submitter | Ali Serdar Çarlı |
| Affiliation | Phi Spira |
| Date | 2026-12-29 |
| ====== |  |
| Reference | https://github.com/ZIB-AOPT/QOBLIB/tree/main/03-birkhoff/submissions/20261229_SubsetRebuild_Carli (method, parameters, source code) |
| Best Objective Value | 399 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | No global optimisation model: exact decomposition built by Birkhoff steps on the scaled integer matrix. The variable counts describe the reported decomposition: K integer weights and K permutations of length n. |
| # Decision Variables | 40299 |
| # Binary Variables | 0 |
| # Integer Variables | 40299 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | N/A |
| Coefficients Type | N/A |
| Coefficients Range | N/A |
| ====== |  |
| Workflow | Pre-processing: none. Start: 15 s of restarts of the constructive pass, no solution is read. Main loop until 600 s: choose a subset of 4 to K terms (mostly those of smallest weight), sum them and decompose the sum again with a randomised constructive pass (bottleneck weight, then an assignment problem that rewards zeroed entries, a logarithmic tie-breaker and crowded lines); accept if shorter, with probability 0.4 if equally long; after 8 s without a new best, rebuild a random part of the terms. Post-processing: exact integer verification. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 5 |
| # Feasible Runs | 5 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | Laptop, Intel Core i5-12450H (4 performance + 4 efficiency cores, 12 hardware threads), 32 GB RAM, Windows 11; ten runs at a time, one thread per run, below-normal priority; solver in Rust (rustc 1.95.0), no external crates |
| ====== |  |
| Total Runtime | 600.040 |
| Time to Solution | 369.016 |
| CPU Runtime | 577.238 |
| GPU Runtime | 0 |
| QPU Runtime | 0 |
| Other HW Runtime | 0 |
| ====== |  |
| Remarks | Exact decomposition (no tolerance), integer weights at the given scale. No lower bound was computed and no optimality is claimed. Five independent runs with the seeds 1, 2, 3, 4, 5, 600 s and one thread each, no information shared between runs. The submitted decomposition is the result of the run with seed 4. Length over the runs: 400, 400, 400, 399, 400; mean 399.8, median 400, std 0.45. Total Runtime, Time to Solution (start of the run until its final length was first reached) and CPU Runtime are means over the runs. The rules of the search were tuned on the 45 dense instances with n >= 24, this one included. The planted decomposition in the instance file is never read. |
