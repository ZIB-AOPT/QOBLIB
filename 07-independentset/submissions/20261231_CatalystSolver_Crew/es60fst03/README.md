# Submission for es60fst03

| Field | Value 1 |
| --- | --- |
| Problem | es60fst03 |
| Submitter | Travis Crew |
| Affiliation | Strategic Innovations |
| Date | 2026-12-31 |
| Reference | https://solver.strategic-innovations.ai |
| Best Objective Value | 55 |
| Optimality Bound | N/A |
| Modeling Approach | QUBO |
| # Decision Variables | 113 |
| # Binary Variables | 113 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 255 |
| Coefficients Type | integer |
| Coefficients Range | -1 / 2 |
| Workflow | QUBO formulation (-sum x_i + 2 sum_{(u,v)} x_u x_v) solved by native Rust sg_oksw_v8 + greedy MIS repair/extension |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 1 |
| # Feasible Runs | 1 |
| # Successful Runs | 1 |
| Success Threshold | 55 |
| Hardware Specifications | Apple Silicon ARM64 Mac (8 CPU threads, zero GPU/QPU) |
| Total Runtime | 5.005 |
| Time to Solution | N/A |
| CPU Runtime | 5.005 |
| GPU Runtime | 0.0 |
| QPU Runtime | 0.0 |
| Other HW Runtime | N/A |
| Remarks | Verified by official check_stableset (exit 0). Seed 20261231; matched ref=55: True. |
