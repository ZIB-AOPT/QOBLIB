# QC001-TopoLiftCD: Non-Abelian Voltage-Graph Lift + Exact 2-Hop Coordinate Descent

New verified solution for `topology_65536_6` achieving **diameter `8`** (improving `main`
BKV `9` by `-1`; Moore lower bound `7`). Generated entirely from scratch with **no
published solution graphs read or used**.

## Verification

- Official checker (`10-topology/check/target/release/check_topology 65536 6 8`):
  `Graph topology_65536_6_solution has 65536 nodes, 196608 edges, max degree 6, diameter 8, ok`
  `VALID: Solution successfully verified` (exit code `0`).
- Independently cross-checked by full 65,536-source parallel BFS before export.

## Method Summary

1. **Base Multigraph & Group**: `b = 4` base multigraph (1 loop + 11 cross-edges, 12 base edges total)
   lifted over the non-abelian semidirect product group `G = Z_256 |>_11 Z_64` (order `16,384`, `N = 4 × 16,384 = 65,536`).
2. **Stage 1 (Multi-Restart Voltage SA)**: Optimized `(diam, total_excess(>8), sum_d)` using exact
   `b = 4` BFS evaluations per move; reached `diam = 9` with `total_excess(>8) = 2` (fibers 2 & 3 already at
   eccentricity `8`, fibers 0 & 1 each with 1 vertex at distance `9`) at `137.9s`.
3. **Stage 2 (Exhaustive 1-Voltage & 2-Hop Coordinate Descent)**: Scanned all `12 × 16,384 = 196,608`
   single-voltage neighbors in parallel (`5.7s` on 112 CPU threads), then scanned the top 7 `excess ≤ 2`
   neighbors — immediately hitting **exact diameter `8`** at `P1-hop2[0/7]` (`e[0] → g=6485`).

## Hardware

- CPU: AMD Ryzen Threadripper PRO 7985WX (64C/128T, 112 threads used, 0 GPU)
- Memory / OS: 512 GB host RAM / 196 GiB WSL2, Ubuntu 24.04, GCC 13

## AI Disclosure

AI Disclosure: assisted

An AI coding assistant helped write C++ solver boilerplate, packaging/verification scripts,
and draft documentation. All solver algorithms are purely classical graph search and
combinatorial optimization (zero LLM calls inside the solver). Verified by the official
`10-topology/check` Rust checker and `misc/ci/check_submission.py`.
