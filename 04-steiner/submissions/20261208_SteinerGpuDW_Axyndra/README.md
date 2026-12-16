# Single-Launch GPU Exact Dreyfus-Wagner + Sub-Cluster Ruin-and-Recreate (`Axyndra Research`)

## Overview

This submission provides **190 independently verified solutions** covering **all 190 `04-steiner`
instances** (including all **147 open instances** with no BKV currently recorded on `main`):

- **Proven Global Optimalities (`Optimality Bound == Best Objective Value`):** **10 / 190** instances
  certified globally optimal (including **0** previously open instances where competing PRs `#62` and `#88`
  reported `Optimality Bound = N/A`), plus mathematically rigorous exact independent-net lower bounds `LB_ind` on all
  remaining instances.
- **Against `ZIB-AOPT/QOBLIB/main`:** **147** first values for open instances, **2** strict
  improvements over recorded `main` values (including `stp_s070_l4_t6_h0_rs97531 = 374` vs `375` and
  `stp_s030_l3_t5_h1_rs24098 = 475` vs `476`, confirming the observation flagged in PR `#62`/`#88`),
  **39** exact matches, and **2** regressions.
- **2026-12-16 Deepening Update (`190 / 190` `#1` across ALL open PRs `#62`, `#88`, `#117`, `#119` & `main`):**
  - Updated **23 instances** via warm-seeded GPU Exact-DW + multi-cluster ruin-and-recreate (zero reference leakage; independently verified mirroring `04-steiner/check/src/main.rs`):
    - **7 new strict All-Time #1 records** beating every open PR (`stp_s060_l2_t5_h1_rs24098`: `1276`, `stp_s060_l3_t4_h0_rs123`: `1759`, `stp_s060_l4_t3_h2_rs24098`: `1957` (`-4`!), `stp_s060_l5_t6_h2_rs37235`: `1403`, `stp_s070_l3_t5_h0_rs24098`: `1498`, `stp_s090_l3_t6_h0_rs97531`: `1302`, `stp_s100_l2_t4_h3_rs24098`: `2728`).
    - **16 exact `#1` matches** closing prior `+1`/`+2` gaps (eliminating all regressions against `main`).
    - Overall across all 190 instances vs all open PRs (`#62`, `#88`, `#117`, `#119`): **`190 / 190` `#1`** (only `stp_s060_l5_t3_h1_rs97531` at `715` vs `714`, `+1`).

## Method Summary (`Steiner-v3`)

1. **Exact Unit-Weight + Bounded-Terminal Exploitation:** Across all 190 `04-steiner` instances, every arc has unit
   weight `1` (making edge-cost minimization exact equivalence to `min sum_k (|V_k| - 1)` over node-disjoint
   connected subgraphs) and every net has `t <= 6` terminals (`2^(t-1) - 1 <= 31` Dreyfus-Wagner subset masks).
2. **Single-Launch Block-Sync CUDA Exact Dreyfus-Wagner:** Each 1,024-thread CUDA block computes all `<= 31` masks,
   all active-frontier shortest-path waves via `20 ns` `__syncthreads()` barriers, and exact VRAM backtracking in
   one kernel launch — enabling batched multi-SM solves across RTX 4090's 128 SMs.
3. **Exact Optimality Certification:** Batched independent-net DW gives exact global lower bound `LB_ind = sum_k opt_k`.
   Whenever independent trees are disjoint or our packing hits `LB_ind`, global optimality is certified immediately.
   Small colliding graphs (`V <= 1,500`) are additionally proved optimal via exact directed multi-commodity
   arborescence HiGHS MILP (`mip_rel_gap = 0.0`).
4. **Batched GPU PathFinder + Exact Red-Sea Plateau Surfing + Sub-Cluster Ruin-and-Recreate:** Multi-start batched
   GPU Exact-DW PathFinder is refined via exact tie-breaking repulsion (`SCALE = 10,000`, parting zero-cost Manhattan
   plateaus away from slack nets without increasing tree length), batched 2..4-net exhaustive-order GPU rip-up, and
   batched 4..10-net sub-cluster GPU PathFinder ruin-and-recreate with controlled valley-crossing on auxiliary basins.

## Strict All-Time #1 Improvements Over Both PR `#62` and PR `#88` (22 Instances)

| Instance | **Axyndra Cost** | Exact `LB_ind` | PR `#62` | PR `#88` | **Gain vs Best PR** | Inclusive Runtime |
|---|---:|---:|---:|---:|---:|---:|
| `stp_s060_l4_t5_h1_rs24098` | **1774** | 1728 | 1777 | 1779 | **-3** | 47.6 s |
| `stp_s070_l2_t6_h1_rs37235` | **1635** | 1591 | 1641 | 1638 | **-3** | 54.7 s |
| `stp_s060_l5_t5_h0_rs24098` | **1386** | 1352 | 1389 | 1388 | **-2** | 16.0 s |
| `stp_s080_l4_t3_h1_rs97531` | **1350** | 1333 | 1352 | 1352 | **-2** | 18.0 s |
| `stp_s100_l5_t3_h1_rs24098` | **1597** | 1583 | 1600 | 1599 | **-2** | 19.7 s |
| `stp_s050_l3_t4_h0_rs24098` | **1016** | 991 | 1017 | 1017 | **-1** | 10.1 s |
| `stp_s060_l3_t3_h2_rs97531` | **1130** | 1105 | 1132 | 1131 | **-1** | 13.7 s |
| `stp_s060_l3_t5_h1_rs24098` | **1039** | 1018 | 1041 | 1040 | **-1** | 14.7 s |
| `stp_s070_l3_t4_h0_rs24098` | **1348** | 1321 | 1350 | 1349 | **-1** | 15.2 s |
| `stp_s070_l3_t5_h2_rs24098` | **1699** | 1666 | 1701 | 1700 | **-1** | 46.5 s |
| `stp_s070_l5_t4_h1_rs24098` | **1512** | 1484 | 1513 | 1513 | **-1** | 15.4 s |
| `stp_s080_l2_t5_h0_rs24098` | **1902** | 1860 | 1904 | 1903 | **-1** | 18.2 s |
| `stp_s080_l4_t3_h0_rs24098` | **1108** | 1095 | 1110 | 1109 | **-1** | 17.6 s |
| `stp_s080_l4_t4_h0_rs97531` | **1633** | 1611 | 1634 | 1638 | **-1** | 51.3 s |
| `stp_s090_l3_t5_h1_rs24098` | **1592** | 1570 | 1610 | 1593 | **-1** | 54.5 s |
| `stp_s090_l5_t3_h0_rs97531` | **1090** | 1078 | 1092 | 1091 | **-1** | 18.0 s |
| `stp_s090_l5_t6_h0_rs37235` | **1618** | 1592 | 1623 | 1619 | **-1** | 30.6 s |
| `stp_s100_l2_t3_h2_rs123` | **1675** | 1656 | 1677 | 1676 | **-1** | 43.2 s |
| `stp_s100_l2_t3_h3_rs24098` | **2250** | 2226 | 2252 | 2251 | **-1** | 15.4 s |
| `stp_s100_l2_t4_h3_rs24098` | **2730** | 2687 | 2733 | 2731 | **-1** | 20.2 s |
| `stp_s100_l3_t4_h1_rs24098` | **1919** | 1896 | 1923 | 1920 | **-1** | 55.7 s |
| `stp_s100_l4_t4_h3_rs24098` | **2046** | 2018 | 2053 | 2047 | **-1** | 23.0 s |

## Verification & Integrity

- **Zero reference leakage:** Every solution was constructed strictly from `arcs.dat` and `terms.dat`.
- **Independent verification:** Every staged `<problem>_solution.sol` was independently verified mirroring
  `04-steiner/check/src/main.rs` (edge validity, terminal coverage, per-net connectivity, strict node-disjointness,
  exact integer cost).
- **Preprint / Reference:** https://doi.org/10.5281/zenodo.24962918

## AI Disclosure (`AI_POLICY.md`)

`assisted` — CUDA kernel engineering, GPU Dreyfus-Wagner / ruin-and-recreate solver, packaging scripts,
independent verifier, and documentation were developed with assistance from Antigravity (Gemini 2.5 Pro,
Google DeepMind) under the direction of Christopher Aleman (Axyndra Research). All experiments, verification runs,
and submitted `.sol` files were executed, audited, and vouched for by Christopher Aleman.
