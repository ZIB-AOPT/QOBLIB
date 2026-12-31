# Submission for C500-9

This directory contains the submission for the problem **C500-9**.

| Field | Value 1 |
| --- | --- |
| Problem | C500-9 |
| Submitter | Touya Ubukata |
| Affiliation | Ubukata Research |
| Date | 2027-01-01 |
| ====== |  |
| Reference | Proprietary Rydberg-Blockade Quantum-Simulator MIS Solver (closed-source) |
| Best Objective Value | 57 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Neutral-atom Rydberg blockade Hamiltonian mapping to Maximum Independent Set |
| # Decision Variables | 500 |
| # Binary Variables | 500 |
| # Integer Variables | 0 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 12418 |
| Coefficients Type | Binary |
| Coefficients Range | 0 - 1 |
| ====== |  |
| Workflow | Rydberg blockade Ising encoding -> proprietary quantum-simulator trajectory sampling -> exact independence verification |
| Algorithm Type | Stochastic |
| Paradigm | Quantum Simulator |
| # Runs | 2 |
| # Feasible Runs | 2 |
| # Successful Runs | 2 |
| Success Threshold | 0.0 |
| ====== |  |
| Hardware Specifications | Single desktop CPU (AMD64 Family 26 Model 68 Stepping 0, AuthenticAMD) |
| ====== |  |
| Total Runtime | 2.5463 |
| Time to Solution | 2.5463 |
| CPU Runtime | 2.5463 |
| GPU Runtime | N/A |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Verified by official check_stableset (exit 0); reference BKV=57 \| Submitter handle: @ubunbun18 |
