# Ojanvu Planck 2 Submission for 06-portfolio (Multi-Period Portfolio Optimization)

Submitter: Siddhu Chelluru (Ojanvu Quantum Labs), 2026-12-15.

## Method Summary

All 16 QOBLIB multi-period portfolio instances from `po_a003_t02` through `po_a010_t10` (24 to 400 binary variables under 2-bit per-direction integer encoding for `ub = 3`) fit natively inside the 512-variable all-to-all dense core of the **Ojanvu Planck 2** room-temperature quantum computer (`https://cloud.ojanvu.com`, Python SDK `ojanvu` v1.0.10).

All instances are evaluated under the default reference model parameters (`parameter_u3_c10.zpl`: `cash = 1,000,000`, `unit = 100,000`, `C = 10`, `ub = 3`, `delta = 0.001`, `nu = 0.0001`, `rho = 0.000025`, `lambda = 0.0001`, budgets from `instances/manifest.json`). For each instance, we run 3 live seeded QUBO solves on Planck 2 (400 shots/run), enforce exact per-period capital/budget feasibility on the decoded positions, and apply bounded deterministic coordinate descent under the exact rational Zimpl objective.

Every live cloud execution is backed by a publicly verifiable SHA-256 Job ID at `https://cloud.ojanvu.com/verify?job=<job_id>`.

## Results Summary (`lambda = 0.0001`, `C = 10`, `ub = 3`)

| Instance | Assets | Periods | Budget (B) | Binary Vars | Best Objective | Runs Hitting Best | Mean QPU Time (s) | Mean CPU Polish (s) |
| :--- | ---: | ---: | ---: | ---: | ---: | :---: | ---: | ---: |
| po_a003_t02_orig | 3 | 2 | 3 | 24 | -1995 | 3 / 3 | 2.62 | 0.003 |
| po_a003_t02_s00 | 3 | 2 | 3 | 24 | -10928 | 3 / 3 | 2.66 | 0.003 |
| po_a003_t02_s01 | 3 | 2 | 3 | 24 | -28610 | 3 / 3 | 2.60 | 0.002 |
| po_a003_t02_s02 | 3 | 2 | 3 | 24 | -1495 | 2 / 3 | 2.60 | 0.007 |
| po_a004_t04_orig | 4 | 4 | 4 | 64 | -7702 | 3 / 3 | 2.55 | 0.035 |
| po_a004_t04_s00 | 4 | 4 | 4 | 64 | -24700 | 1 / 3 | 2.44 | 0.035 |
| po_a004_t04_s01 | 4 | 4 | 4 | 64 | -8764 | 1 / 3 | 2.54 | 0.031 |
| po_a004_t04_s02 | 4 | 4 | 4 | 64 | -23478 | 1 / 3 | 2.75 | 0.028 |
| po_a005_t04_orig | 5 | 4 | 4 | 80 | -7670 | 1 / 3 | 2.62 | 0.037 |
| po_a005_t04_s00 | 5 | 4 | 4 | 80 | -34040 | 1 / 3 | 2.61 | 0.045 |
| po_a005_t04_s01 | 5 | 4 | 4 | 80 | -10457 | 1 / 3 | 2.60 | 0.032 |
| po_a005_t04_s02 | 5 | 4 | 4 | 80 | -14402 | 1 / 3 | 2.62 | 0.041 |
| po_a010_t10_orig | 10 | 10 | 4 | 400 | -61076 | 1 / 3 | 5.22 | 0.200 |
| po_a010_t10_s00 | 10 | 10 | 4 | 400 | -128472 | 1 / 3 | 4.86 | 0.191 |
| po_a010_t10_s01 | 10 | 10 | 4 | 400 | -70924 | 1 / 3 | 5.04 | 0.203 |
| po_a010_t10_s02 | 10 | 10 | 4 | 400 | -38196 | 1 / 3 | 4.98 | 0.192 |

## AI disclosure

assisted - benchmark harness, exact rational evaluator, and submission packaging scripts were drafted with Google Antigravity (Gemini), then reviewed, executed live on Ojanvu Planck 2 hardware, and verified by Siddhu Chelluru.
