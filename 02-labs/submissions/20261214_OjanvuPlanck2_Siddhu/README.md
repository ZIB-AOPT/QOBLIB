# Ojanvu Planck 2 Cloud Submission for QOBLIB 02-labs

## Summary

This submission reports live hardware runs of the Low Autocorrelation Binary Sequences (LABS) problem on **Ojanvu Planck 2** (`alpha`, room-temperature optical quantum-classical hybrid processor) via Ojanvu Quantum Cloud (`https://cloud.ojanvu.com`, endpoint `/v1/solve/qubo`).

All 9 submitted instances (`N = 3..10` and `N = 14`) achieved the **exact known optimal LABS energy** directly from raw single-shot hardware QUBO outputs with **zero classical post-processing**, using Rosenberg quadratization with symmetry fixing (`s_0 = s_1 = +1`).

## Method & Hardware

- **Hardware:** Ojanvu Planck 2 (`alpha`, `qpu_254f9eac3455`, room-temperature optical processor, 512-variable native all-to-all QUBO core, <= 50 W ambient power).
- **Formulation:** Exact Rosenberg quadratization of the quartic LABS autocorrelation objective `E(s) = sum_{k=1}^{N-1} C_k(s)^2` with symmetry fixing `x_0 = x_1 = 0`, producing `m = (N-2) + (N-2)(N-3)/2` binary QUBO variables (`m = 1..78`, all fitting natively inside Planck 2).
- **Execution:** 1,000 shots and 60 annealing steps per instance over `POST /v1/solve/qubo` (`https://api.ojanvu.com`), taking 2.49s to 3.17s end-to-end per instance. No classical local search or post-processing was applied to the returned spin strings.
- **Independent Verification:** QOBLIB maintainers who wish to verify runs independently can request free early cloud access at `https://cloud.ojanvu.com/`.

## Results

| Instance | N | QUBO Variables | Best Objective | Known Optimal | Total Runtime [s] | Ojanvu Cloud Job ID |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `labs003` | 3 | 1 | 1 | 1 | 2.490 | `oj_job_a2717b995d554d19` |
| `labs004` | 4 | 3 | 2 | 2 | 2.760 | `oj_job_767da97f96bd4a0a` |
| `labs005` | 5 | 6 | 2 | 2 | 2.660 | `oj_job_d56c9cbb581141ee` |
| `labs006` | 6 | 10 | 7 | 7 | 2.630 | `oj_job_1ac5e134bcf9433a` |
| `labs007` | 7 | 15 | 3 | 3 | 2.660 | `oj_job_ced4a43b5bb64b6b` |
| `labs008` | 8 | 21 | 8 | 8 | 2.880 | `oj_job_efb569f0d83b4f4a` |
| `labs009` | 9 | 28 | 12 | 12 | 3.170 | `oj_job_e40bc67726dd4113` |
| `labs010` | 10 | 36 | 13 | 13 | 2.790 | `oj_job_e91be4744031484b` |
| `labs014` | 14 | 78 | 19 | 19 | 3.030 | `oj_job_2f02831c43bb482e` |

## AI Disclosure

- **Category:** `assisted`
- **Details:** Google Antigravity (Gemini) assisted with formatting helper scripts and drafting this README. All 9 LABS instances were solved live on physical Ojanvu Planck 2 hardware via Ojanvu Quantum Cloud (`cloud.ojanvu.com`), verified with the official QOBLIB checker, and reviewed by Siddhu Chelluru.
