# Submission for topology_65536_6

Diameter 8 for `topology_65536_6` (n = 65,536, max degree 6). Listed best known: 9.

| Field | Value |
| --- | --- |
| Problem | topology_65536_6 |
| Submitter | Kalid Azad |
| Affiliation | Independent |
| Date | 2026-12-05 |
| Reference | Closed source; method and parameters are in this README |
| Best Objective Value | 8 |
| Optimality Bound | 7 (Moore lower bound) |
| Modeling Approach | Direct algebraic search over non-abelian voltage-graph lifts (no MIP or QUBO model): K=2 base graph lifted by a semidirect product Γ = Z_512 ⋊_7 Z_64 of order 32768 |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 5 |
| # Feasible Runs | 5 |
| # Successful Runs | 3 |
| Success Threshold | 0 |
| Hardware Specifications | Apple M5 Max (18 cores), 128 GB RAM, macOS 26.6.2; single-threaded C99 binary, Apple clang 21.0.0 -O3 |
| Total Runtime | 63.05 s (wall, mean of 5 runs) |
| Time to Solution | 24.50 s (wall, mean of the 3 runs reaching diameter 8) |
| CPU Runtime | 61.59 s (user + sys, mean of 5 runs) |

## Method

Random K=2, d=6 voltage lift over Γ. Simulated annealing over lift edges and group generators toward diameter 8, using an exact K-source, symmetry-reduced BFS per step (w_far=1.0, w_near=1e-6, T0=5.0, Tmin=0.65, geometric cooling 0.9985, round_len=1500), precomputed lookup tables, and a 120 s wall budget per run. The solver is closed source.

Per-seed results (`--mode lift --n 65536 --d 6 --target 8 --k 2 --m 512 --q 64 --r 7 --sec 120`):

| Seed | Diameter | Iterations | Wall (s) | CPU (s) |
| --- | --- | --- | --- | --- |
| 1 | 8 | 17,415 | 18.69 | 18.31 |
| 2 | 8 | 45,397 | 49.40 | 48.66 |
| 3 | 8 | 5,073 | 5.42 | 5.40 |
| 4 | 9 (best_far=2) | 117,248 | 120.14 | 119.54 |
| 5 | 9 (best_far=2) | 65,408 | 121.58 | 116.02 |

The Optimality Bound of 7 is the Moore bound: M(6,6) = 23437 < 65536 ≤ 117187 = M(6,7). It is not an optimality proof.

## Verification

- `check_topology 65536 6 8` (QOBLIB `10-topology/check`) on the included seed-1 graph: `VALID`, 65536 nodes, 196608 edges, max degree 6, diameter 8.
- `misc/ci/check_submission.py --strict-problem-match`: `1/1 instances passed, 0 failed`.

## AI Disclosure

- **Label:** `generated`
- **Tools:** Gemini 4 Neon (`gemini-4-neon`), Claude Opus 5.5 (`claude-opus-5-5`)
- **Produced by the AI:** the search method (voltage-lift simulated annealing) and this write-up. The AI used the submitter's private solver, which the submitter built over several years, to run the search on this instance.
- **Responsible submitter:** Kalid Azad, who prompted the AI to apply the solver to this problem, ran the five seeded runs on the hardware above, and verified the graph with the checkers under Verification.
