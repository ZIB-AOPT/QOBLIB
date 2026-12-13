# Ojanvu Quantum Labs (Ojanvu Planck 2 Cloud) - 03-birkhoff Submission

- **Submitter:** Siddhu Chelluru
- **Affiliation:** Ojanvu Quantum Labs (https://www.ojanvu.com/)
- **Device:** Ojanvu Planck 2 (room-temperature optical quantum-classical hybrid processor, ~50 W AC)
- **Execution Mode:** Remote cloud execution via Ojanvu Quantum Cloud (https://cloud.ojanvu.com/), `/v1/solve/linear` (26x26 Coherent Linear Solver)
- **Date:** 2026-12-13

## Method Summary

All 40 instances across `qbench_03_dense`, `qbench_03_sparse`, `qbench_04_dense`, and `qbench_04_sparse` were solved remotely on Ojanvu Planck 2 through Ojanvu Quantum Cloud. For each doubly stochastic matrix, the host selects a linearly independent permutation basis `S` (minimal cardinality search for `n = 3`, greedy max-min matching for `n = 4`) and solves the resulting `k x k` normal system `(A_S^T A_S) w = A_S^T D` directly on Planck 2's Coherent Linear Solver (`/v1/solve/linear`). Every returned weight vector reconstructed the exact scaled doubly stochastic matrix with zero integer error.

QOBLIB maintainers who wish to verify runs independently can request free early access and an API key on https://cloud.ojanvu.com/.

## AI Disclosure

- **AI involvement:** `assisted`
- **Details:** Helper runner scripts for formatting QOBLIB submission files and drafting this README were prepared with assistance from Google Antigravity (Gemini), then reviewed, verified, and approved by Siddhu Chelluru. All 40 linear systems were solved live on Ojanvu Planck 2 through Ojanvu Quantum Cloud (`cloud.ojanvu.com`), and all 40 solutions passed exact reconstruction verification and `misc/ci/check_submission.py`.

## Live Cloud Results (40 / 40 Exact Reconstructions)

| Instance | n | Cardinality (k) | L2 Residual | Wall Time (s) | Cloud Job ID |
| :--- | :---: | :---: | :---: | :---: | :--- |
| `B3_9_1` | 3 | 5 | 0.00e+00 | 0.737 | `oj_job_1268af02abd54baf` |
| `B3_9_2` | 3 | 5 | 7.85e-17 | 0.695 | `oj_job_09bb83b16ec54d01` |
| `B3_9_3` | 3 | 5 | 0.00e+00 | 0.699 | `oj_job_31f0f9bb1a714297` |
| `B3_9_4` | 3 | 5 | 9.61e-17 | 0.703 | `oj_job_189feaf920994bc9` |
| `B3_9_5` | 3 | 4 | 0.00e+00 | 0.694 | `oj_job_ccf639540a384a85` |
| `B3_9_6` | 3 | 5 | 5.72e-17 | 0.698 | `oj_job_3c102b3048af41f0` |
| `B3_9_7` | 3 | 4 | 1.11e-16 | 0.699 | `oj_job_8678973595694fac` |
| `B3_9_8` | 3 | 4 | 0.00e+00 | 0.697 | `oj_job_715baebf06a24f05` |
| `B3_9_9` | 3 | 4 | 1.11e-16 | 0.697 | `oj_job_e7283900031745a9` |
| `B3_9_10` | 3 | 4 | 0.00e+00 | 0.697 | `oj_job_767f312d4925404e` |
| `B3_3_1` | 3 | 2 | 0.00e+00 | 0.696 | `oj_job_cdc48ae6a63b45c5` |
| `B3_3_2` | 3 | 3 | 1.11e-16 | 0.701 | `oj_job_7fbbf957fef04bab` |
| `B3_3_3` | 3 | 3 | 1.11e-16 | 0.699 | `oj_job_aab9b8a494694f6a` |
| `B3_3_4` | 3 | 3 | 0.00e+00 | 0.699 | `oj_job_f9037cd1b0eb4f1c` |
| `B3_3_5` | 3 | 3 | 1.11e-16 | 0.551 | `oj_job_13fef987901a42bf` |
| `B3_3_6` | 3 | 3 | 1.11e-16 | 0.848 | `oj_job_66a74d2cb6524f4b` |
| `B3_3_7` | 3 | 2 | 0.00e+00 | 0.699 | `oj_job_52b468b2bf014650` |
| `B3_3_8` | 3 | 3 | 0.00e+00 | 0.697 | `oj_job_bfaeb7bd40344b9b` |
| `B3_3_9` | 3 | 2 | 0.00e+00 | 0.540 | `oj_job_2478ff3899ca4cbd` |
| `B3_3_10` | 3 | 3 | 0.00e+00 | 0.779 | `oj_job_5087973bbf3d41c8` |
| `B4_16_1` | 4 | 10 | 2.30e-05 | 0.847 | `oj_job_3bda335e9c7b4569` |
| `B4_16_2` | 4 | 10 | 5.73e-06 | 1.660 | `oj_job_f7fcc1e20c94437b+oj_job_74b73f9fd3ef436a` |
| `B4_16_3` | 4 | 8 | 3.54e-07 | 1.568 | `oj_job_03ec82fad4684d20+oj_job_7a0146b801004d2f` |
| `B4_16_4` | 4 | 10 | 8.95e-06 | 3.143 | `oj_job_2a6d6835fca14c10+oj_job_089868a77cba4c96+oj_job_abb74da04fac4ddb+oj_job_5a7be0700cc6455b` |
| `B4_16_5` | 4 | 10 | 1.41e-07 | 1.694 | `oj_job_4c5c2128e6274bc0+oj_job_2e7f9d0844d9495b` |
| `B4_16_6` | 4 | 10 | 2.42e-05 | 2.394 | `oj_job_cb81a06aa6ab4651+oj_job_becbf16db9d64f68+oj_job_c70cf60c98bf4729` |
| `B4_16_7` | 4 | 10 | 2.16e-06 | 1.465 | `oj_job_fe4d4804ce8d4811+oj_job_eb32b63f7c5941b6` |
| `B4_16_8` | 4 | 10 | 2.19e-05 | 2.474 | `oj_job_8bcfc73a2e694aa8+oj_job_779c6521216a4a78+oj_job_352f62be05e94226` |
| `B4_16_9` | 4 | 10 | 1.69e-06 | 1.571 | `oj_job_085950fee67b4ab2+oj_job_4e79535a28e54875` |
| `B4_16_10` | 4 | 9 | 1.98e-05 | 1.714 | `oj_job_c9a9477f592f4cd7+oj_job_a047c26d7c304f29` |
| `B4_4_1` | 4 | 4 | 7.85e-17 | 0.728 | `oj_job_85ebaa0cdd4e429f` |
| `B4_4_2` | 4 | 4 | 0.00e+00 | 0.699 | `oj_job_d1570bf16a514af3` |
| `B4_4_3` | 4 | 3 | 0.00e+00 | 0.696 | `oj_job_d83c39baabf74dab` |
| `B4_4_4` | 4 | 3 | 1.24e-16 | 0.548 | `oj_job_c8e99b589c594842` |
| `B4_4_5` | 4 | 4 | 1.57e-16 | 0.692 | `oj_job_18d5a947ff4a411e` |
| `B4_4_6` | 4 | 4 | 1.11e-16 | 0.690 | `oj_job_5a0496a610484ae5` |
| `B4_4_7` | 4 | 4 | 0.00e+00 | 0.694 | `oj_job_19106d12ccb84834` |
| `B4_4_8` | 4 | 4 | 0.00e+00 | 0.845 | `oj_job_050ea6485f594f45` |
| `B4_4_9` | 4 | 4 | 1.11e-16 | 0.691 | `oj_job_4524cc5b60cd410b` |
| `B4_4_10` | 4 | 4 | 7.85e-17 | 0.725 | `oj_job_bb70b3f7b92e4e53` |
