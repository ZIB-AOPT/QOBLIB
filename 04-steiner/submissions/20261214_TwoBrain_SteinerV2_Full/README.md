# Two-Brain v2.3 — QOBLIB `04-steiner` full-suite submission (130 instances)

Companion to [PR #117](https://github.com/ZIB-AOPT/QOBLIB/pull/117), which submitted
10 instances (4 solo best-known + 6 ties). This submission covers **130 further
instances** from the same solver campaign: **6 solo best-known results and 124 ties**
against `main` plus open PRs #111, #88 and #62 (as of 2026-12-14). Together with
PR #117 that is 10 solo best-known + 130 ties = 140 instances at best-known level.
No instance in this package duplicates PR #117.

## Solo best-known results

| Instance | Objective | Previous best | Previous holder(s) | LB_ind |
|---|---:|---:|---|---:|
| `stp_s040_l3_t4_h0_rs97531` | **672** | 673 | pr62+pr88+pr111 | 652 |
| `stp_s040_l4_t5_h0_rs24098` | **902** | 903 | pr88+pr111 | 875 |
| `stp_s060_l3_t5_h1_rs24098` | **1038** | 1039 | pr111 | 1018 |
| `stp_s070_l5_t4_h2_rs24098` | **1259** | 1260 | pr88+pr111 | 1236 |
| `stp_s080_l3_t5_h0_rs24098` | **1638** | 1639 | pr62+pr111 | 1607 |
| `stp_s090_l3_t6_h0_rs97531` | **1303** | 1304 | pr62+pr111 | 1282 |

The remaining 124 instances tie the previous best-known value. Per-instance
objectives, previous holders and `LB_ind` are in each summary CSV Remarks field.
No optimality is claimed: `Optimality Bound` is `N/A` in every CSV; `LB_ind` is an
exact independent-net lower bound reported in Remarks only.

## Method

Classical heuristic ("Two-Brain" v2.3), no quantum hardware, no GPU:

1. Exact unit-weight Dreyfus-Wagner (Dial-BFS, t <= 6) for independent-net lower
   bounds and lexicographic tie-breaking.
2. Takahashi-Matsuyama path finding with localised cluster polish, exhaustive
   small-net rip-up, and excess-first ruin-and-recreate.
3. Multi-seed campaign with resume-from-incumbent runs (the HiGHS MILP polish
   stage of Two-Brain was not used for these 130 solutions).

Solutions were generated from the instance files (`arcs.dat` / `terms.dat`) only
and independently re-verified (node-disjoint, terminals connected, cost
recomputed) before submission. Solver code:
https://github.com/twobrain-solver/twobrain-steiner-solver

## AI disclosure

`generated` — the solver code, packaging scripts, verifier, and documentation
were predominantly generated with Gemini (Gemini 4 Neon (Deeper Analysis)) under
the direction of Max, who is responsible for this submission.

## Runtime reporting

Runs were executed single-threaded, 4 solver processes in parallel on a shared
Intel Xeon Platinum 8321HC x86_64 Linux CPU (no GPU). Each CSV reports the
wall-clock seconds of the single winning run for that instance as Total Runtime
and CPU Runtime; instances were part of a multi-seed campaign, so total campaign
time per instance was higher. `Success Threshold` is 0 with 1 run / 1 feasible /
1 successful run (the winning run). Happy to adjust if the committee prefers a
different convention.
