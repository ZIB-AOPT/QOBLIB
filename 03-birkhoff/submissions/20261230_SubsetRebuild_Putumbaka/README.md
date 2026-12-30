# Subset rebuild, B16_256_9 in 72 permutation matrices

One instance of 03-birkhoff: **B16_256_9**, exact decomposition with **72** permutation matrices
(merged best known 76; best value among the pull requests open on 30 Dec 2026 is 73).

## Method
Bottleneck matching on the residual matrix with Hungarian assignment that favours small remainders and
cleared entries, followed by repeated rebuilds of random subsets of terms (seed 3886370674, 4675 rounds,
0.95 s). Exact integer arithmetic throughout. The solution reconstructs the scaled matrix exactly
(`check_birkhoff --tolerance 0`: VALID, 72 permutation matrices) and passes an independent exact checker.

## AI disclosure
generated — the solver code and verification scripts were generated with OpenAI Codex (GPT-6); the write-up was drafted with Claude (Anthropic). Both reviewed by the submitter, who verified the result with the official checker.

## Reference
https://github.com/sriputumbaka/birkhoff-subset-rebuild (solver.cpp, the seeded replay, checker output; hardware and software versions below).

Hardware and software: Apple M2 Pro, 12 CPU cores, 32 GiB RAM, macOS 26.3.1, Apple clang 17, -O3 -std=c++20; seed 3886370674, 4675 rounds, 0.95 s wall time, single process.
