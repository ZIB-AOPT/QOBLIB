# SubsetRebuildFromRCS: improvements of RCS solutions

Submitter: Ali Serdar Çarlı (Phi Spira). Date: 2026-12-29. Problem: 03, minimum Birkhoff decomposition. Paradigm: classical.

**These decompositions are improvements of solutions by András Czégel.** Every run starts from the decomposition of the same instance in the RCS submission `20261020_RecoverCertifySearch_Czegel` ([pull request 95](https://github.com/ZIB-AOPT/QOBLIB/pull/95), [article](https://arxiv.org/abs/2610.25837), [code](https://github.com/tg90000/rcs-birkhoff)) and shortens it. Without that submission these results would not exist. Please cite RCS when you use them.

The folder has 7 instances. On 1 of them only this warm start is below the previous best; on the other 6, the from-scratch search in [`20261229_SubsetRebuild_Carli`](../20261229_SubsetRebuild_Carli) is also below it, but the warm start is shorter still. Previous best: main at commit `55384509a` and all 61 open pull requests, read on 2026-12-29.

We do not claim optimality, and nothing here shows that our method is better than RCS: it continues from the point where RCS stopped, with a different neighbourhood.

## Method and runs

The search is the one of [`20261229_SubsetRebuild_Carli`](../20261229_SubsetRebuild_Carli) (method, limits, source code), without its constructive start. Five independent runs per instance with the seeds 1 to 5, 600 s wall clock and one thread each, all from the same RCS solution. Runtimes are means over the five runs and do not include the time that RCS spent on the starting solution (its files report a mean CPU time of about 3,200 s per run, over five runs). The rules were frozen before these runs, but had been tuned on the same instances.

Every submitted decomposition is the result of one of these runs. The 23 instances of this arm were chosen before the runs: those where, in preliminary experiments, the warm start had given a shorter decomposition than the from-scratch search.

## Verification

Every solution passes `03-birkhoff/check` at tolerance 0 and the separate exact verifier in the other folder.

## AI disclosure

generated — the solver code, the scripts and this text are predominantly AI-generated, with Claude Code (Anthropic). Claude Sonnet 5.6 wrote the search program; Claude Opus 5.6 wrote the program for the independent runs, the verifier, the run protocol, the packaging script and the documentation. No AI model takes part in the optimisation itself: the solver is an ordinary program and calls no model. The submitter directed the work, ran the official checker on every solution in this folder and takes responsibility for the submission.

## Results

"Terms kept from RCS" counts the terms (weight and permutation) of the submitted decomposition that are unchanged terms of the starting solution.

| Instance | table on `main` | lowest open submission (RCS) | this work | terms kept from RCS | K over the five runs | submitted solution from |
|---|---|---|---|---|---|---|
| B24_576_2 | 104 | 98 | **96** | 43 of 96 | 96, 97, 97, 97, 97 | run with seed 1 |
| B32_1024_6 | 159 | 149 | **148** | 111 of 148 | 148, 148, 148, 148, 148 | run with seed 1 |
| B48_2304_1 | 211 | 200 | **196** | 74 of 196 | 198, 196, 198, 197, 197 | run with seed 2 |
| B48_2304_2 | 213 | 199 | **196** | 94 of 196 | 197, 197, 197, 196, 196 | run with seed 4 |
| B48_2304_5 | 211 | 200 | **197** | 111 of 197 | 197, 198, 198, 198, 197 | run with seed 1 |
| B48_2304_7 | 208 | 199 | **196** | 128 of 196 | 197, 196, 196, 196, 196 | run with seed 2 |
| B100_10000_3 | 425 | 404 | **398** | 224 of 398 | 399, 400, 400, 400, 398 | run with seed 5 |
