# Submission for network17

This directory contains the submission for the problem **network17**.

| Field | Value 1 |
| --- | --- |
| Problem | network17 |
| Submitter | Christopher Aleman |
| Affiliation | Axyndra Research |
| Date | 2026-12-16 |
| ====== |  |
| Reference | https://doi.org/10.5281/zenodo.24962918 |
| Best Objective Value | 428736 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Reference integer multicommodity flow model of d3ver0int.zpl, decomposed into a topology search over strongly connected 2-in/2-out digraphs using exact LP strong duality on GPU followed by exact HiGHS LP re-ranking/polishing and HiGHS MILP integral flow certification. |
| # Decision Variables | 4625 |
| # Binary Variables | 272 |
| # Integer Variables | 4353 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 22848 |
| Coefficients Type | Integer |
| Coefficients Range | 1 - 1000000 |
| ====== |  |
| Workflow | Zero-reference-leakage Cesaro-Dual-Screened Exact-LP Simulated Annealing + ILS (v5): compiles an O(N^2) C exact weak-LP-duality screener (Stage 1 O(N) strong connectivity, Stage 2 optimal-dual + 24-iter MWU, Stage 3 240-iter Cesaro-averaged MWU achieving 99.6-99.75% exact zero-false-negative rejection), paired with persistent warm-start HiGHS Dual Simplex (changeColsBounds incremental basis reuse), rich 2-ex/3-cycle/double-2ex/QAP-2/QAP-3 moves, exhaustive C-screened 2-opt+QAP steepest-descent polish, and exact HiGHS MILP integral flow certification. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 3 |
| # Feasible Runs | 3 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | NVIDIA DGX Spark Grace ARM CPU (16-20 cores for Cesaro-Dual-Screened Warm-HiGHS SA + HiGHS MILP) + prior RTX 4090 GPU Primal-Dual PT basin seeds. |
| ====== |  |
| Total Runtime | 421.88 |
| Time to Solution | 421.88 |
| CPU Runtime | 359.30 |
| GPU Runtime | 62.58 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | 2026-12-16 Cesaro-Dual-Screened Warm-HiGHS SA deepening: 434,728 -> 428,736 (MATCHES ALL-TIME #1 (428,736)). Zero reference leakage (fresh random starts + warm kicks strictly from our own prior solution). All d3ver0int.zpl constraints (c1, c2, c11, c14, c100) and exact integer flows independently verified. |
