# SubsetRebuild: shorter exact Birkhoff decompositions, from scratch

Submitter: Ali Serdar Çarlı (Phi Spira). Date: 2026-12-29. Problem: 03, minimum Birkhoff decomposition. Paradigm: classical.

Exact decompositions for 42 of the 45 dense instances with n >= 24 (`B24_576`, `B32_1024`, `B48_2304`, `B64_4096`, `B100_10000`). On each of them the decomposition is strictly shorter than the best exact one in the table and in every open submission (main at commit `55384509a` and all 61 open pull requests, read on 2026-12-29). **No existing solution was used in this folder.** Results that start from the RCS solutions of András Czégel are kept apart, in [`20261229_SubsetRebuildFromRCS_Carli`](../20261229_SubsetRebuildFromRCS_Carli).

We do not claim optimality, and we do not claim that the method is better than others; see *Limits*.

## Method

All arithmetic is exact, on the scaled integer matrix. The solver never reads the planted `weights` and `permutations` of the instance files.

1. **Constructive pass.** Repeatedly subtract `w * P` from the residual. `w` is the bottleneck value (the largest threshold that still admits a perfect matching). Among the permutations inside `R >= w`, an assignment problem picks the one with the largest sum of: a reward for entries that become zero, a logarithmic potential, a reward for zeroing entries in crowded rows and columns, and random noise.
2. **Start.** 15 s of restarts of this pass with different rule parameters.
3. **Subset rebuild.** Choose a subset of 4 to K terms of the current decomposition, mostly the terms of smallest weight, add them up, and decompose the sum again with one full constructive pass. A shorter result is accepted, an equally long one with probability 0.4. The subset size, the kind of subset and the rule parameters are drawn with weights that follow their success so far in the same run.
4. **Perturbation.** After 8 s without a new best, a random 10 to 43 % of the terms is rebuilt and accepted even if it is slightly longer; the best decomposition is kept.

## Relation to RCS (attribution)

The method builds on ideas of **RCS (Recover, Certify, Search) by András Czégel**: [article](https://arxiv.org/abs/2610.25837), [code](https://github.com/tg90000/rcs-birkhoff) (MIT licence), [pull request 95](https://github.com/ZIB-AOPT/QOBLIB/pull/95). We took the zeroing rule with a logarithmic tie-breaker and the idea of a large neighbourhood search over groups of terms from there. The code was written anew. What differs here: groups of up to all terms instead of small groups, a complete constructive pass as the repair step, and the reward for crowded lines. Before this work, the shortest exact decomposition of all 45 instances was the one of RCS.

## Runs

Five independent runs per instance with the seeds 1 to 5, 600 s wall clock and one thread each. The runs share nothing: each has its own random stream and its own statistics. The rules were frozen before these runs started, and all 45 instances were run, also those that failed. Runtimes in the CSV files are means over the five runs; the objective time series contain all five.

The five runs are below the previous best on 42 of the 45 instances. Every submitted decomposition is the result of one of these runs. `# Successful Runs` counts the runs that reached the submitted length (threshold 0).

All runs, also for the instances that are not submitted, are listed in [`misc/runs.csv`](misc/runs.csv).

## Hardware and software

Laptop, Intel Core i5-12450H (4 performance + 4 efficiency cores, 12 hardware threads), 32 GB RAM, Windows 11; ten runs at a time, one thread per run, below-normal priority; solver in Rust (rustc 1.95.0), no external crates.

## Limits

- No lower bound was computed. `Optimality Bound` is `N/A` everywhere.
- The rules were tuned on these same 45 instances. The results show that shorter decompositions exist, not how the method performs on new instances.
- Hardware and time budgets differ from those of other submissions, so the runtimes are not a controlled comparison. For reference, the RCS files report a mean CPU time of about 3,200 s per run on these instances, over five runs.
- Runs are not reproducible bit by bit: the perturbation and the operator weights depend on the clock. The seeds fix only the random stream.
- Instances where the from-scratch search is not below the previous best: `B24_576_4`, `B24_576_9`, `B32_1024_6`. Neither is the warm start on: `B24_576_4`, `B24_576_9`.

## Verification

Every solution passes `03-birkhoff/check` at tolerance 0, and a separate verifier in exact integer arithmetic, [`misc/verify.py`](misc/verify.py). It recomputes the matrix of the instance file, and also rejects non-integer weights and repeated permutations.

## Files

- `<instance>/`: summary, solution, objective time series of the five runs.
- [`misc/solver`](misc/solver): source code (Rust, standard library only). Build with `cargo build --release`; the usage is at the top of `src/main.rs`.
- [`misc/runs.csv`](misc/runs.csv): every run, from scratch and from the RCS solutions.

## AI disclosure

generated — the solver code, the scripts and this text are predominantly AI-generated, with Claude Code (Anthropic). Claude Sonnet 5.6 wrote the search program; Claude Opus 5.6 wrote the program for the independent runs, the verifier, the run protocol, the packaging script and the documentation. No AI model takes part in the optimisation itself: the solver is an ordinary program and calls no model. The submitter directed the work, ran the official checker on every solution in this folder and takes responsibility for the submission.

## Results

| Instance | table on `main` | lowest open submission (RCS) | this work | K over the five runs | submitted solution from |
|---|---|---|---|---|---|
| B24_576_1 | 107 | 98 | **97** | 97, 98, 97, 98, 98 | run with seed 1 |
| B24_576_2 | 104 | 98 | **97** | 98, 98, 98, 98, 97 | run with seed 5 |
| B24_576_3 | 106 | 98 | **97** | 97, 97, 98, 97, 98 | run with seed 1 |
| B24_576_5 | 106 | 98 | **97** | 97, 97, 97, 98, 97 | run with seed 1 |
| B24_576_6 | 104 | 98 | **97** | 97, 97, 97, 98, 97 | run with seed 1 |
| B24_576_7 | 104 | 98 | **97** | 97, 97, 98, 97, 97 | run with seed 1 |
| B24_576_8 | 106 | 98 | **97** | 97, 98, 97, 97, 98 | run with seed 1 |
| B24_576_10 | 104 | 98 | **97** | 97, 97, 97, 97, 98 | run with seed 1 |
| B32_1024_1 | 163 | 150 | **149** | 149, 149, 149, 149, 149 | run with seed 1 |
| B32_1024_2 | 159 | 151 | **149** | 150, 149, 150, 149, 149 | run with seed 2 |
| B32_1024_3 | 157 | 149 | **147** | 148, 148, 147, 149, 148 | run with seed 3 |
| B32_1024_4 | 160 | 150 | **148** | 149, 148, 149, 149, 148 | run with seed 2 |
| B32_1024_5 | 155 | 150 | **149** | 150, 149, 150, 149, 149 | run with seed 2 |
| B32_1024_7 | 160 | 150 | **149** | 149, 149, 149, 149, 149 | run with seed 1 |
| B32_1024_8 | 158 | 151 | **149** | 149, 149, 149, 149, 149 | run with seed 1 |
| B32_1024_9 | 158 | 150 | **148** | 150, 148, 149, 148, 148 | run with seed 2 |
| B32_1024_10 | 160 | 150 | **148** | 149, 149, 148, 149, 149 | run with seed 3 |
| B48_2304_1 | 211 | 200 | **198** | 198, 198, 199, 199, 199 | run with seed 1 |
| B48_2304_2 | 213 | 199 | **198** | 198, 198, 198, 198, 199 | run with seed 1 |
| B48_2304_3 | 208 | 199 | **198** | 198, 198, 198, 198, 198 | run with seed 1 |
| B48_2304_4 | 210 | 200 | **198** | 198, 199, 199, 199, 199 | run with seed 1 |
| B48_2304_5 | 211 | 200 | **198** | 198, 198, 198, 199, 199 | run with seed 1 |
| B48_2304_6 | 208 | 199 | **197** | 197, 197, 198, 198, 198 | run with seed 1 |
| B48_2304_7 | 208 | 199 | **197** | 198, 198, 199, 198, 197 | run with seed 5 |
| B48_2304_8 | 211 | 200 | **197** | 198, 197, 198, 197, 197 | run with seed 2 |
| B48_2304_9 | 210 | 199 | **196** | 199, 198, 198, 196, 198 | run with seed 4 |
| B48_2304_10 | 211 | 200 | **197** | 197, 198, 197, 199, 198 | run with seed 1 |
| B64_4096_1 | 253 | 244 | **240** | 241, 241, 241, 240, 242 | run with seed 4 |
| B64_4096_2 | 254 | 242 | **239** | 239, 239, 240, 241, 240 | run with seed 1 |
| B64_4096_3 | 252 | 243 | **239** | 240, 239, 241, 240, 239 | run with seed 2 |
| B64_4096_4 | 251 | 243 | **240** | 240, 240, 240, 242, 241 | run with seed 1 |
| B64_4096_5 | 260 | 243 | **240** | 241, 241, 241, 240, 242 | run with seed 4 |
| B64_4096_6 | 253 | 243 | **240** | 240, 242, 241, 240, 240 | run with seed 1 |
| B64_4096_7 | 257 | 244 | **241** | 241, 242, 241, 241, 241 | run with seed 1 |
| B64_4096_8 | 258 | 243 | **239** | 241, 241, 241, 239, 240 | run with seed 4 |
| B64_4096_9 | 255 | 242 | **238** | 240, 238, 240, 240, 238 | run with seed 2 |
| B64_4096_10 | 254 | 243 | **240** | 241, 241, 242, 240, 241 | run with seed 4 |
| B100_10000_1 | 422 | 404 | **399** | 399, 400, 400, 400, 400 | run with seed 1 |
| B100_10000_2 | 425 | 406 | **400** | 400, 403, 402, 401, 401 | run with seed 1 |
| B100_10000_3 | 425 | 404 | **399** | 402, 399, 401, 401, 401 | run with seed 2 |
| B100_10000_4 | 424 | 404 | **399** | 399, 401, 403, 401, 399 | run with seed 1 |
| B100_10000_5 | 423 | 403 | **399** | 400, 400, 400, 399, 400 | run with seed 4 |
