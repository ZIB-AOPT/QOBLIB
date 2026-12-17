# Structure-aware exact peeling

**Submitters:** Karthikeya Machiraju, Sreekuttan L S (Bloq Quantum research team)
**Date:** 2026-12-17
**Paradigm:** Classical
**Reference:** https://arxiv.org/abs/2612.22172

Exact decompositions for all 375 QOBLIB-03 instances. Every decomposition passes
`03-birkhoff/check` at the default tolerance of 0.

## Method

Every decomposition is built by **peeling**: repeatedly subtract a weighted permutation
`w·P` with `R[i, P(i)] ≥ w` from the residual `R`. The residual keeps equal row and column
sums, so by Birkhoff's theorem a next permutation always exists and the loop ends with an
exact decomposition. The method decides which `(w, P)` to take.

- **Regime check.** The share of nonzero entries whose value repeats separates sparse
  (0.59–0.91) from dense (at most 0.2) instances; the cut-off is 0.4. Only the matrix is used;
  the generating permutations stored in the instance files are never read.
- **Sparse instances: frequent-value peeling.** About 37% of cells are covered by a single
  generating term, so the most frequent residual values are likely weights. For each likely
  weight `w`, a Hungarian assignment picks the permutation of lowest cost, where cells equal
  to `w` are free, cells whose remainder is another likely weight (or a sum of two) are cheap,
  and an **ownership penalty** discourages cells whose value is itself another weight (they
  belong to a different term). Proposals are ranked by unexplained cells, then zeroed cells.
- **Dense instances: max–min peeling.** The largest threshold admitting a permutation
  (binary search, assignment tests), then the permutation zeroing the most cells with the
  smallest residual sum (tie-break weight 2–5).
- **Improvement.** Large neighbourhood search: groups of 4–24 overlapping terms are summed and
  re-decomposed (randomised peels, or an exact MILP over support permutations when small);
  accepted if shorter, equal-size moves accepted with probability 0.3. Whole-matrix MILP for
  n ≤ 7, targeted re-runs at 3–5× budget with new seeds, and an OR-Tools CP-SAT model
  warm-started from the incumbent on small instances.

CPU budgets per instance (process seconds): 30 (sparse n ≤ 16, dense 8–16), 60 + 30 MILP
(dense n ≤ 7), 60 (sparse 24–48), 180 (dense 24–48), 90 / 300 (n = 64), 180 / 420 (n = 100).
Each CSV reports the CPU time summed over every stage run on that instance and names the
stage that produced the best decomposition.

## Runs

`Algorithm Type` is Stochastic: the peel portfolio and the neighbourhood search are randomised,
with fixed seeds and CPU-time budgets. `# Runs` is 1 for every instance. Each decomposition
comes from one adaptive multi-stage campaign, not from repeated independent trials, so no run
statistics are reported.

## Results

Against the best exact entry per instance on QOBLIB-03 (main at commit `5538450`, unchanged
from 2026-11-10 to 2026-12-17): 206 better, 160 tied, 9 worse. On the sparse families of size
32 and above every instance improves, with K equal to n (for example a mean of 100 against
279.9 on B100_100).

`Optimality Bound` is the row/column nonzero count, which is valid for real-valued weights:
each permutation covers one cell per row. It equals the reported K, which proves optimality,
on 23 instances (sizes 3–6, sparse).

## Reproduction

Python 3.11 with numpy 1.26.4, scipy 1.13.1 and OR-Tools 9.10. The solver code and the
experiment records are available from the authors on request.

## AI disclosure

assisted — the authors wrote the original solver codebase; it was then changed and extended
together with Claude Code (Claude Opus 5.5, Anthropic), which also drafted the export script
and the text of this README and the CSVs. The authors reviewed every change, verified every
reported result with the official checker, and take responsibility for the submission.
