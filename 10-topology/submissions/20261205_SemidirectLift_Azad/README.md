# Submission: topology_65536_6

Diameter 8 for `topology_65536_6` (n = 65,536, max degree 6). Listed best known: 9. The graph is in `topology_65536_6/`; details and per-seed results are in `topology_65536_6/README.md`.

## Results

Five seeded runs (`--seed 1` to `--seed 5`), single-threaded, 120 s wall budget each.

| Seed | Diameter | Wall (s) | CPU (s) |
| :---: | :---: | ---: | ---: |
| 1 | 8 | 18.69 | 18.31 |
| 2 | 8 | 49.40 | 48.66 |
| 3 | 8 | 5.42 | 5.40 |
| 4 | 9 | 120.14 | 119.54 |
| 5 | 9 | 121.58 | 116.02 |

Means over all 5 runs: total wall 63.05 s, CPU 61.59 s. Time to solution (seeds 1-3, wall): 24.50 s.

The included graph is seed 1. It passes `check_topology 65536 6 8` (`VALID`) and `misc/ci/check_submission.py --strict-problem-match` (`1/1 instances passed`).

Optimality is not established. The Moore lower bound for d = 6 is 7.

## AI Disclosure

- **Label:** `generated`
- **Tools:** Gemini 4 Neon (`gemini-4-neon`), Claude Opus 5.5 (`claude-opus-5-5`)
- **Produced by the AI:** the search method (voltage-lift simulated annealing) and the write-up. The AI used the submitter's private solver to run the search on this instance.
- **Responsible submitter:** Kalid Azad.
