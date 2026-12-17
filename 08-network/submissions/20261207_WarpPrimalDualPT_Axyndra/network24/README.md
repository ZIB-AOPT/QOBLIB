# Submission for network24

This directory contains the submission for the problem **network24**.

| Field | Value 1 |
| --- | --- |
| Problem | network24 |
| Submitter | Christopher Aleman |
| Affiliation | Axyndra Research |
| Date | 2026-12-16 |
| ====== |  |
| Reference | https://doi.org/10.5281/zenodo.24962918 |
| Best Objective Value | 655265 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Reference integer multicommodity flow model of d3ver0int.zpl, decomposed into a topology search over strongly connected 2-in/2-out digraphs using exact LP strong duality on GPU/CPU followed by exact HiGHS LP re-ranking/polishing and HiGHS MILP integral flow certification. |
| # Decision Variables | 13249 |
| # Binary Variables | 552 |
| # Integer Variables | 12697 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 65688 |
| Coefficients Type | Integer |
| Coefficients Range | 1 - 1000000 |
| ====== |  |
| Workflow | Zero-reference-leakage Cesaro-Dual-Screened Exact-LP Ultra-Tight Tabu Ridge Walker (v20-v24) with 100% local-valley capture: compiles an O(N^2) C exact weak-LP-duality screener paired with persistent warm-start HiGHS Dual Simplex (changeColsBounds incremental basis reuse), exhaustive 2-opt/QAP/Bottleneck-3-Cycle steepest-descent Tabu (tenure=2..4, visited-graph hash ring, immediate exhaustive polish of every virgin local valley), and exact HiGHS MILP integral flow certification. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 6 |
| # Feasible Runs | 6 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | NVIDIA DGX Spark (20 Grace ARM CPU cores for Cesaro-Dual-Screened Warm-HiGHS Tabu/SA + HiGHS MILP, plus RTX 3090 24GB & GB10 GPUs for Primal-Dual PT basin exploration). |
| ====== |  |
| Total Runtime | 2840.00 |
| Time to Solution | 2840.00 |
| CPU Runtime | 2480.00 |
| GPU Runtime | 360.00 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | 2026-12-16 v24 Exact-HiGHS Ultra-Tight Tabu Ridge Walker with 100% local-valley capture (E0_T2, tenure=2) following v11/v16/v20/v21 basin escalation (665,223 -> 662,045 -> 661,858 -> 659,690 -> 658,420 -> 657,807 -> 655,265): NEW STRICT ALL-TIME #1 (beats prior best PR #106 657,121 by -1,856 and main 666,574 by -11,309). Zero reference leakage. All d3ver0int.zpl constraints (out-deg=2, in-deg=2, exact integer flow conservation, max_load==z) independently verified. |
