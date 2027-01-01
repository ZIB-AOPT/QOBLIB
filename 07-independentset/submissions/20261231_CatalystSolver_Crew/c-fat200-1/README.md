# Submission for c-fat200-1

| Field | Value 1 |
| --- | --- |
| Problem | c-fat200-1 |
| Submitter | Travis Crew |
| Affiliation | Strategic Innovations |
| Date | 2026-12-31 |
| Reference | https://solver.strategic-innovations.ai |
| Best Objective Value | 18 |
| Optimality Bound | N/A |
| Modeling Approach | QUBO |
| # Decision Variables | 200 |
| # Binary Variables | 200 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 1734 |
| Coefficients Type | integer |
| Coefficients Range | -1 / 2 |
| Workflow | QUBO formulation (-sum x_i + 2 sum_{(u,v)} x_u x_v) solved by native Rust sg_oksw_v8 + greedy MIS repair/extension |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 18 |
| Hardware Specifications | Apple Silicon ARM64 Mac (8 CPU threads, zero GPU/QPU) |
| Total Runtime | 5.005 |
| Time to Solution | N/A |
| CPU Runtime | 5.005 |
| GPU Runtime | 0.0 |
| QPU Runtime | 0.0 |
| Other HW Runtime | N/A |
| Remarks | Verified by official check_stableset (exit 0). Seed 20261231; matched ref=18: True. |
