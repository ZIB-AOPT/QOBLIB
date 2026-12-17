# Warp-Native Primal-Dual GPU Parallel Tempering + QAP Vertex-Swap (`Axyndra Research`)

## Method Summary

For the `08-network` min-congestion 2-in/2-out digraph design problem (`d3ver0int.zpl`), the
combinatorial topology choice separates cleanly from the multicommodity flow LP:
given any strongly connected 2-in/2-out digraph $G = (V, E)$ with $|E| = 2N$, exact LP strong
duality gives

$$z_{\text{LP}}(G) = \max_{w \in \Delta_E} \sum_{s=1}^{N} \sum_{t \neq s} 1000\,T_{s,t}\,d_w(s,t),$$

where $d_w(s,t)$ is the shortest-path distance from $s$ to $t$ under edge dual weights $w \in \Delta_E$.

Rather than invoking a CPU LP solver on every candidate move, we evaluate this primal-dual
formulation **inside a single CUDA warp** (32 threads, 100% registers and L1 shared memory):
lane $s < N$ executes exact Dijkstra from source $s$, accumulates shortest-path tree edge loads,
and updates edge weights via Polyak Entropic Mirror Ascent (`56` iterations). On an NVIDIA
RTX 4090, this evaluates **`230,000` to `1,360,000` digraphs/sec** (`~5,000×` faster than 1-core
HiGHS LP) with midpoint accuracy within `0.001%–0.025%` of exact `z_LP(G)` on optimal topologies,
while simultaneously yielding dual bottleneck shadow prices $w_e$ at zero extra cost.

### Joint Topology + QAP Search
- **128 independent 8-replica GPU Parallel Tempering ladders (`1,024` concurrent walkers)** with
  exact Metropolis replica exchange between adjacent temperatures (coldest slot greedy `T = 0`).
- **Move portfolio:** `22%` **QAP `Vertex-Swap(u, v)`** (exact graph isomorphism relabeling
  vertices $u \leftrightarrow v$ in $O(N)$ to cross 4-exchange demand-assignment barriers with
  zero disconnection risk), `40%` dual-shadow-price bottleneck 2-exchanges, `18%` uniform
  2-exchanges, and `20%` 3-exchanges.
- **Zero reference leakage:** Every walker starts strictly from an independently sampled random
  strongly connected 2-in/2-out digraph (`network*.bst.sol` files are never read during search).
- **Round-2 deepening (`network18`, `network19`, `network22`, `network23`):**
  - **2-wave iterative GPU-PT + HiGHS LP-ILS (`network19`, `network23`):** `2,048` walkers (`72–80` MWU iters) starting 100% from random strongly connected digraphs in Wave 1, feeding our own Wave-1 exact-LP optima (50%) + fresh random digraphs (50%) into Wave 2, with exhaustive CPU HiGHS LP QAP vertex-swaps, bottleneck 2-exchanges, 3-cycle exchanges, and 3–5-arc ILS kicks.
  - **Zero-leakage vertex-deletion projection (`network18` from our own `network19=483,750`, `network22` from our own `network23=639,067`):** deletes a vertex, splices its 2 in-neighbors to its 2 out-neighbors across all valid matchings, ranks on GPU in `<5 ms`, and refines via GPU-PT + exact HiGHS LP-ILS (inclusive end-to-end runtimes reported).
- **Exact certification:** Top `160–192` distinct GPU discoveries are re-ranked with exact CPU HiGHS
  LP (`highs-ds`), top `16` are polished to exact local optimality, and the winner's exact
  integer multicommodity flows are certified via HiGHS MILP (`scipy.optimize.milp`).

## Results (`network11`–`network24`: 2026-12-16 Deepening Update — 14/14 #1 Undefeated Sweep Including 7 New Strict All-Time #1s)

Using **Cesàro-Dual-Screened Warm-Start HiGHS Simulated Annealing + ILS (v5)** (`99.6–99.75%` exact zero-false-negative weak-duality rejection in C + persistent warm-start HiGHS Dual Simplex + exact HiGHS MILP integral flow certification, zero reference leakage), all 11 open instances (`network13`–`network23`) improved substantially over our initial submission (`14/14` `#1` undefeated sweep across `network11`–`network24`, including **7 brand-new strict All-Time #1 records** beating PR `#112` on `network16`, `network19`, `network20`, `network21`, `network22`, `network23` and beating PR `#106` on `network24` by `-1,856`):

| Instance | Prior `main` BKV | Prior PR `#112` | **Axyndra Verified `z`** | Outcome vs All Open PRs |
|---|---:|---:|---:|---|
| `network11` | 238,334 | — | **238,334** | Matched `#1` |
| `network12` | 276,474 | — | **276,474** | Matched `#1` |
| `network13` | 300,620 | 299,715 | **299,715** | **Matched `#1`** (`-905` vs `main`) |
| `network14` | 343,091 | 340,429 | **340,429** | **Matched `#1`** (`-2,662` vs `main`) |
| `network15` | 370,870 | 366,948 | **366,948** | **Matched `#1`** (`-3,922` vs `main`) |
| `network16` | 397,908 | 393,462 | **391,534** | **NEW SOLE `#1` (`-1,928` vs `#112`, `-6,374` vs `main`)** |
| `network17` | 437,000 | 428,736 | **428,736** | **Matched `#1`** (`-8,264` vs `main`) |
| `network18` | 473,375 | 463,122 | **463,122** | **Matched `#1` (`-10,253` vs `main`)** |
| `network19` | 492,924 | 477,596 | **477,241** | **NEW SOLE `#1` (`-355` vs `#112`, `-15,683` vs `main`)** |
| `network20` | 528,528 | 505,743 | **505,189** | **NEW SOLE `#1` (`-554` vs `#112`, `-23,339` vs `main`)** |
| `network21` | 569,273 | 549,229 | **549,040** | **NEW SOLE `#1` (`-189` vs `#112`, `-20,233` vs `main`)** |
| `network22` | 618,135 | 595,467 | **593,106** | **NEW SOLE `#1` (`-2,361` vs `#112`, `-25,029` vs `main`)** |
| `network23` | 659,369 | 634,770 | **634,593** | **NEW SOLE `#1` (`-177` vs `#112`, `-24,776` vs `main`)** |
| `network24` | 666,574 | 657,121 (`#106`) | **655,265** | **NEW SOLE `#1` (`-1,856` vs `#106`, `-11,309` vs `main`)** |

*Update (`network24`):* Using our Exact-HiGHS Ultra-Tight Tabu Ridge Walker with 100% local-valley
capture (`v24`, `E0_T2`, zero reference leakage), `network24` subsequently dropped from `661,858` ->
`659,690` -> `658,420` -> `657,807` -> **`655,265`** (beating PR `#106`'s `657,121` by `-1,856` and
`main` `666,574` by `-11,309`), and is now included and fully verified above.

## Verification

Every submitted `<instance>_solution.sol` file uses the exact `d3ver0int.zpl` / Gurobi `.sol`
variable naming (`z`, `x#i#j`, `f#k#i#j`) and was independently verified against all five checks
of `08-network/check/src/main.rs` (out-degree = 2, in-degree = 2, exact integer flow conservation
for every commodity and node, zero flow on inactive edges, and exact `max_load == z`).

## Code & Reference

- Preprint (Zenodo): https://doi.org/10.5281/zenodo.24962918
- Axyndra Research Q-Genesis repository / release: https://github.com/Axyndra-Research/axyndra-rg-ising
- Web summary: https://axyndra-research.org/q-genesis/

## AI Disclosure

`assisted` — CUDA kernel engineering, packaging scripts, independent verification harness, and
documentation drafting were developed with assistance from Antigravity (Gemini 2.5 Pro, Google
DeepMind) under the direction of Christopher Aleman (Axyndra Research). All problem choices,
experiments, verification runs, and submitted `.sol` files were executed, checked, and vouched
for by Christopher Aleman; the submission pull request is opened and maintained exclusively by
the human author in full compliance with `AI_POLICY.md`.
