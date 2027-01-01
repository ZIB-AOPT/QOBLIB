# Submission for farm

| Field | Value 1 |
| --- | --- |
| Problem | farm |
| Submitter | Travis Crew |
| Affiliation | Strategic Innovations |
| Date | 2026-12-31 |
| Reference | https://solver.strategic-innovations.ai |
| Best Objective Value | 10 |
| Optimality Bound | N/A |
| Modeling Approach | QUBO |
| # Decision Variables | 17 |
| # Binary Variables | 17 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 56 |
| Coefficients Type | integer |
| Coefficients Range | -1 / 2 |
| Workflow | QUBO formulation (-sum x_i + 2 sum_{(u,v)} x_u x_v) solved by native Rust sg_oksw_v8 + greedy MIS repair/extension |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 10 |
| Hardware Specifications | Apple Silicon ARM64 Mac (8 CPU threads, zero GPU/QPU) |
| Total Runtime | 5.006 |
| Time to Solution | N/A |
| CPU Runtime | 5.006 |
| GPU Runtime | 0.0 |
| QPU Runtime | 0.0 |
| Other HW Runtime | N/A |
| Remarks | Verified by official check_stableset (exit 0). Seed 20261231; matched ref=10: True. |
