# Dual-bound-screened iterated annealing over network topologies

The problem separates into a combinatorial choice of the 2-in/2-out digraph and a
routing problem on it. For a fixed digraph the routing is a min-congestion
multicommodity flow, which is a linear program, so the search moves over
topologies only and scores each one with the exact LP (the same decomposition as
the earlier parallel-tempering submission in this folder). What is different here
is that almost no LP is ever solved.

**Screening by LP duality.** For a fixed digraph with arc set A, the LP optimum
equals

    z(A) = max { sum_{s,t} T[s][t] * dist_w(s,t)  :  w >= 0, sum_a w_a = 1 },

where dist_w is the shortest-path distance under arc lengths w. Any weight vector
therefore gives a lower bound on z(A) at the cost of n shortest-path trees
(about 10 microseconds for n = 24). When the annealer proposes a neighbour, the
Metropolis threshold `thr = z_current - temp * ln(u)` is drawn first. The optimal
duals of the current topology are transferred to the neighbour arc by arc, and at
most 60 Polyak subgradient steps aimed at `thr` try to push the bound above it.
If the bound exceeds `thr`, the exact LP value does too, and the proposal is
rejected without solving an LP. The test is one-sided and exact: it never changes
an accept/reject decision, it only avoids paying for decisions that are already
determined. Exact LP values and the best bounds found are cached under a Zobrist
hash of the arc set, so a repeated proposal costs a table lookup.
Over the whole campaign 0.039 % of all proposals needed an LP.

**Search.** Moves are degree-preserving 2-exchanges `(a->b),(c->d) => (a->d),(c->b)`
(70 %) and 3-exchanges (30 %); proposals that create a loop or a parallel arc are
discarded, and a digraph that is not strongly connected has an infinite bound.
A cycle cools geometrically from a start temperature to 0.05 % of the incumbent
energy; the cooling clock counts search calls (one call ends with one exact LP,
or with 500 proposals that were all screened out), so the schedule does not
depend on the speed of the machine. The cycle then holds the final temperature
until no new cycle minimum appears within a fixed number of proposals, and is
polished to a 2-exchange local optimum. A basin starts from a random
strongly connected 2-in/2-out digraph (start temperature 0.5 %, 3000 ticks) and continues
with reheats from the basin incumbent (0.3 %, 500 ticks); after 20 reheats
without improvement a new random basin is started. Tick counts are for n = 24 and
scale with (2n/48)^2. The published solutions are never read by the search.

**Exact LP.** Source-aggregated arc-flow formulation, solved with the HiGHS dual
simplex warm-started from the basis of the current topology.

**Integral routing.** The topology of each run's best LP value is turned into a
solution of the reference model `d3ver0int.zpl` by fixing `x` and solving the
integer flow problem (Gurobi; the reported objective is the recomputed maximum
arc load). In every run the integer objective equals the ceiling of 1000 times
the LP value, which is the value recorded in the time series.

## Protocol

Ten independent runs per instance (seeds 0 to 9), each on a single core, five
runs at a time on the machine below. Wall-clock budget per run: 30 s for
n <= 10, 120 s for n = 11..14, 300 s for n = 15..18, 600 s for n = 19..24. No run
was discarded or repeated. Each objective time series holds one entry per run,
recorded whenever the incumbent improves, with a final entry at the end of the
run. Time to solution is the time of a run's last improvement.

## Results

Objective values are scaled by 1000 as in the reference model. "Previous best"
is the best-known value in `08-network/solutions/README.md` at commit `5538450`.

| Instance | Previous best | This submission (best of 10) | Change | Median | Worst | Runs at best | Runs below previous best | Mean time to solution (s) | Run time (s) |
| :-- | --: | --: | --: | --: | --: | --: | --: | --: | --: |
| network05 | 65500 (optimal) | 65500 | +0.00 % | 65500 | 65500 | 10/10 | 0/10 | 0.0 | 30 |
| network06 | 101000 (optimal) | 101000 | +0.00 % | 101000 | 101000 | 10/10 | 0/10 | 0.0 | 30 |
| network07 | 142400 (optimal) | 142400 | +0.00 % | 142400 | 142400 | 10/10 | 0/10 | 8.0 | 30 |
| network08 | 170231 (optimal) | 170231 | +0.00 % | 170231 | 170231 | 10/10 | 0/10 | 0.4 | 30 |
| network09 | 196750 (optimal) | 196750 | +0.00 % | 196750 | 196750 | 10/10 | 0/10 | 0.7 | 30 |
| network10 | 210800 (optimal) | 210800 | +0.00 % | 210800 | 210800 | 10/10 | 0/10 | 2.2 | 30 |
| network11 | 238334 (best known) | 238334 | +0.00 % | 238334 | 238334 | 10/10 | 0/10 | 14.8 | 120 |
| network12 | 276474 (best known) | 276474 | +0.00 % | 276474 | 277527 | 9/10 | 0/10 | 58.7 | 120 |
| network13 | 300620 (best known) | 299715 | -0.30 % | 299715 | 301000 | 9/10 | 9/10 | 73.8 | 120 |
| network14 | 343091 (best known) | 340429 | -0.78 % | 341175 | 342364 | 1/10 | 10/10 | 65.6 | 120 |
| network15 | 370870 (best known) | 366948 | -1.06 % | 368108 | 369084 | 4/10 | 10/10 | 156.2 | 300 |
| network16 | 397908 (best known) | 393462 | -1.12 % | 394695 | 396236 | 2/10 | 10/10 | 114.9 | 300 |
| network17 | 437000 (best known) | 428736 | -1.89 % | 430529 | 431884 | 4/10 | 10/10 | 125.6 | 300 |
| network18 | 473375 (best known) | 463122 | -2.17 % | 466755 | 469234 | 1/10 | 10/10 | 165.0 | 300 |
| network19 | 492924 (best known) | 477596 | -3.11 % | 479232 | 482963 | 1/10 | 10/10 | 364.4 | 600 |
| network20 | 528528 (best known) | 505743 | -4.31 % | 508210 | 511130 | 1/10 | 10/10 | 308.5 | 600 |
| network21 | 569273 (best known) | 549229 | -3.52 % | 554115 | 555520 | 1/10 | 10/10 | 341.9 | 600 |
| network22 | 618135 (best known) | 595467 | -3.67 % | 596912 | 600839 | 1/10 | 10/10 | 261.4 | 600 |
| network23 | 659369 (best known) | 634770 | -3.73 % | 637526 | 640658 | 1/10 | 10/10 | 380.9 | 600 |
| network24 | 663688 (best known) | 661089 | -0.39 % | 666554 | 672140 | 1/10 | 1/10 | 417.2 | 600 |

Strictly better than the previous best-known value on 12 instances: network13, network14, network15, network16, network17, network18, network19, network20, network21, network22, network23, network24.
Equal to the previous value on 8: network05, network06, network07, network08, network09, network10, network11, network12.
No instance ends above its previous value.

All 20 solution files pass `08-network/check`. No optimality is claimed
for any instance: the method produces no lower bound on the optimum over
topologies, so `Optimality Bound` is `N/A` throughout.

## Software and hardware

Python 3.12.0, NumPy 2.5.5, HiGHS 1.15.1 (highspy) for all LPs, C core compiled
with Apple clang 15.0.0 (`-O3 -march=native`), Gurobi 13.0.2 only for the final
integer routing of each run. Apple M3 Pro (Mac15,6), 11 cores (5 performance +
6 efficiency), 18 GB memory, macOS 27.0, arm64.

Code, raw per-run logs and the exact command line: https://github.com/tarlaun/qoblib-netdesign

## AI disclosure

generated — the method design, the solver code (C and Python), the packaging scripts and this write-up were produced by Claude Code (model Claude Fable 5.2, Anthropic) working at the submitter's request. All runs were executed on the submitter's machine, every solution file passes 08-network/check, and the submitter has reviewed the submission and vouches for it.
