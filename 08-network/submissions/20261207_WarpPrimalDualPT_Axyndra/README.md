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
- **Exact certification:** Top `160` distinct GPU discoveries are re-ranked with exact CPU HiGHS
  LP (`highs-ds`), top `16` are polished to exact 2-exchange/vertex-swap local optimality, and
  the winner's exact integer multicommodity flows are certified via HiGHS MILP (`scipy.optimize.milp`).

## Results (`network11`–`network23`: 10 New Best-Known Values + 3 Matched BKVs)

| Instance | Prior QOBLIB BKV | **Axyndra Verified `z`** | Outcome | GPU Evaluations (Rate) | Total Wall-Clock |
|---|---:|---:|---|---:|---:|
| `network11` | 238,334 | **238,334** | Matched BKV | 17,841,249 (1,188,484/s) | 35.6 s |
| `network12` | 276,474 | **276,474** | Matched BKV | 20,739,144 (1,035,334/s) | 41.2 s |
| `network13` | 300,620 | **300,620** | Matched BKV | 17,507,935 (873,381/s) | 42.5 s |
| `network14` | 343,091 | **341,300** | **New BKV (-1791, -0.52%)** | 15,409,152 (770,063/s) | 42.2 s |
| `network15` | 370,870 | **370,770** | **New BKV (-100, -0.03%)** | 43,705,327 (698,629/s) | 90.2 s |
| `network16` | 397,908 | **395,847** | **New BKV (-2061, -0.52%)** | 40,347,648 (645,037/s) | 93.5 s |
| `network17` | 437,000 | **434,728** | **New BKV (-2272, -0.52%)** | 30,187,520 (482,379/s) | 95.2 s |
| `network18` | 473,375 | **470,500** | **New BKV (-2875, -0.61%)** | 10,413,056 (415,972/s) | 48.8 s |
| `network19` | 492,924 | **489,952** | **New BKV (-2972, -0.60%)** | 11,126,784 (370,608/s) | 54.9 s |
| `network20` | 528,528 | **516,871** | **New BKV (-11657, -2.21%)** | 10,077,184 (334,601/s) | 55.3 s |
| `network21` | 569,273 | **560,581** | **New BKV (-8692, -1.53%)** | 21,076,992 (280,520/s) | 110.3 s |
| `network22` | 618,135 | **604,115** | **New BKV (-14020, -2.27%)** | 22,336,512 (254,977/s) | 123.2 s |
| `network23` | 659,369 | **645,643** | **New BKV (-13726, -2.08%)** | 20,363,264 (232,552/s) | 121.6 s |

*Honest boundary disclosure:* `network24` was also tested under the same pipeline and reached
`z = 676,868` vs the curated `663,688` reference (`+13,180`), and is therefore omitted from this
record-improving submission.

## Verification

Every submitted `<instance>_solution.sol` file uses the exact `d3ver0int.zpl` / Gurobi `.sol`
variable naming (`z`, `x#i#j`, `f#k#i#j`) and was independently verified against all five checks
of `08-network/check/src/main.rs` (out-degree = 2, in-degree = 2, exact integer flow conservation
for every commodity and node, zero flow on inactive edges, and exact `max_load == z`).

## Code & Reference

- Axyndra Research Q-Genesis repository / release: https://github.com/Axyndra-Research/axyndra-rg-ising
- Web summary: https://axyndra-research.org/q-genesis/

## AI Disclosure

assisted — CUDA kernel engineering, packaging scripts, independent verification harness, and
documentation drafting were developed with assistance from Antigravity (Google DeepMind) under
the direction of Christopher Aleman (Axyndra Research). All problem choices, experiments,
verification runs, and submitted `.sol` files were executed and audited locally by the author.
