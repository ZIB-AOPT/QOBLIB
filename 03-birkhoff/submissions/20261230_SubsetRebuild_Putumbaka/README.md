# Subset rebuild and annealing, six dense 16x16 instances

Six instances of 03-birkhoff, exact decompositions with fewer permutation matrices than any value on record or in an open pull request on 30 Dec 2026:

| instance | permutation matrices | best known (merged) | best in open PRs |
|---|---:|---:|---:|
| B16_256_1 | 72 | 76 | 73 |
| B16_256_2 | 72 | 76 | 73 |
| B16_256_3 | 72 | 75 | 73 |
| B16_256_4 | 72 | 76 | 73 |
| B16_256_6 | 72 | 76 | 73 |
| B16_256_9 | 71 | 76 | 73 |

## Method
A first decomposition repeatedly subtracts a maximum bottleneck perfect matching, using Hungarian assignment to favour small residuals and cleared entries, then rebuilds random subsets of terms. A second stage either rebuilds subsets with optional integer weight shifts (polish) or removes a group of light terms and uses simulated annealing on the remaining mass and row and column costs before completing the residual (anneal). Exact integer arithmetic throughout; all weights are positive integers. Each solution passes `check_birkhoff --tolerance 0`. Seeds and commands are in each summary CSV; every run replays identically. No optimality is claimed. The approach draws on the matching-based methods in earlier submissions (Gupta; Czégel, #95; Çarlı, #136).

## AI disclosure
generated — the solver code and verification scripts were generated with OpenAI Codex (GPT-6); the write-up was drafted with Claude (Anthropic). Both reviewed by the submitter, who verified every result with the official checker.

## Reference
https://github.com/sriputumbaka/birkhoff-subset-rebuild (solver.cpp, polish.cpp, anneal.cpp, seeded replays, checker output).

Hardware and software: Apple M2 Pro, 12 CPU cores, 32 GiB RAM, macOS 26.3.1, Apple clang 17, -O3 -std=c++20; single process per run. Runtimes in the summary CSVs are the measured replay times.
