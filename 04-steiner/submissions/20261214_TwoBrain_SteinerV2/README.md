# Two-Brain Hybrid Engine v2.3 — QOBLIB `04-steiner` Submission

## Highlights (2 CPU Cores, No GPU, 100% From Scratch)

- **4 Strict All-Time Solo #1 World Records** beating live `main` AND all three open `04-steiner` PRs (`#111` RTX 4090 GPU, `#88` Apple M3 Pro, `#62` 24-core Intel Core Ultra 9).
- **6 Exact #1 Ties** (all strictly beating 1-2 competing GPU/M3/Ultra 9 PRs).
- **100% From-Scratch Integrity**: Every solution was generated strictly from `instances/<inst>/arcs.dat` and `terms.dat` without ever inspecting `solutions/` or any PR `.sol` file, and verified from disk mirroring `04-steiner/check/src/main.rs`.

## Method Summary

1. **Brain 1 (`two_brain_steiner_v2.cpp`, C++17 + OpenMP)**: Exact `O(V+E)` Dial-BFS unit-weight Dreyfus-Wagner (`t <= 6`) with lexicographic Red-Sea tie-breaking, fast Takahashi-Matsuyama PathFinder, localized 1-hop cluster polish, exhaustive 2/3/4-net order rip-up, and **Excess-First Priority Inversion Ruin-and-Recreate** (forcing high-excess nets first via exact DW before routing colliding neighbors around them).
2. **Brain 2 (`two_brain_steiner_milp_lns.py`, HiGHS)**: Exact Joint Multi-Net Directed-Arborescence Multi-Commodity Flow MILP with exact incumbent warm-start RINS on colliding clusters to break coordinated multi-net braids unreachable by sequential rip-up.

## Verified Results (Main + Open PRs `#111`, `#88`, `#62`)

| Instance | Two-Brain Cost | Exact `LB_ind` | Best Open PR | PR `#111` (RTX 4090) | PR `#88` (M3 Pro) | PR `#62` (Ultra 9) | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| `stp_s060_l3_t4_h0_rs123` | **1760** | 1715 | 1762 | 1763 | 1762 | 1763 | **SOLO #1 (-2)** |
| `stp_s060_l4_t3_h2_rs24098` | **1961** | 1909 | 1962 | 1964 | 1962 | 1962 | **SOLO #1 (-1)** |
| `stp_s070_l5_t4_h1_rs24098` | **1511** | 1484 | 1512 | 1512 | 1513 | 1513 | **SOLO #1 (-1)** |
| `stp_s100_l2_t4_h3_rs24098` | **2729** | 2687 | 2730 | 2730 | 2731 | 2733 | **SOLO #1 (-1)** |
| `stp_s050_l3_t4_h0_rs24098` | **1016** | 991 | 1016 | 1016 | 1017 | 1017 | Tie #1 |
| `stp_s060_l2_t4_h1_rs24098` | **1242** | 1211 | 1242 | 1243 | 1242 | 1244 | Tie #1 |
| `stp_s060_l3_t3_h2_rs97531` | **1130** | 1105 | 1130 | 1130 | 1131 | 1132 | Tie #1 |
| `stp_s070_l2_t6_h1_rs37235` | **1635** | 1591 | 1635 | 1635 | 1638 | 1641 | Tie #1 |
| `stp_s080_l4_t4_h0_rs97531` | **1633** | 1611 | 1633 | 1633 | 1638 | 1634 | Tie #1 |
| `stp_s090_l2_t3_h2_rs97531` | **1624** | 1602 | 1624 | 1624 | 1624 | 1626 | Tie #1 |


## AI Disclosure (`AI_POLICY.md`)

`generated` — the solver code, packaging scripts, verifier, and documentation were predominantly generated with Gemini (Gemini 4 Neon (Deeper Analysis)) under the direction of Max, who is responsible for this submission. All submitted `.sol` files were independently re-verified from the instance files before submission.

## Runtime reporting

Total Runtime is wall-clock seconds on 2 CPU cores. CPU Runtime is CPU-seconds summed across both cores (= 2 x wall-clock), as also noted in each summary CSV Remarks field.
