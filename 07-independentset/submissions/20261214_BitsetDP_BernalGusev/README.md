# Exact Bitset Suffix-Merging DP for 07-independentset

Submitted by David E. Bernal Neira, Sergey Gusev (SECQUOIA Research Group, Purdue University).

## Summary

This submission provides exact global optima for 30 `07-independentset` instances using `bitset_dp_mis.cpp` (C++20, `g++ 11.5.0 -O3 -march=native`), which combines exact state merging over 256-bit unblocked future-suffix bitsets, reverse-degeneracy vertex ordering, and greedy bitset clique-cover upper-bound pruning via state-merged search with clique-cover bounding (completing without triggering the state cap).

## Hardware, Software, and Hyperparameters

- **Hardware:** AMD EPYC 7643 (48 cores, 96 threads), 994 GiB RAM, Oracle Linux 9.9 x86_64.
- **Software:** `g++ 11.5.0` (`-O3 -std=c++20 -march=native`).
- **Hyperparameters:** `max_states = 2,000,000`, `order = deg` (reverse degeneracy), 400 greedy warm-start restarts (fixed seed 42).
- **Full code and technical report:** https://github.com/SECQUOIA/qubo-dp-qoblib

## References and Forthcoming Manuscripts

- Companion code and technical report: https://github.com/SECQUOIA/qubo-dp-qoblib
- Forthcoming preprocessing manuscript: D. E. Bernal Neira and S. Gusev, *"Certified Polynomial-Time Preprocessing and Coercive-Field Reductions for Binary Quadratic Optimization"*, manuscript in preparation (Purdue University / SECQUOIA).
- Forthcoming MINLP agent-swarms manuscript: S. Gusev and D. E. Bernal Neira, *"Automated research on the mathematics and algorithms of MINLP solvers with agent swarms"*, manuscript in preparation (Purdue University / SECQUOIA).

## AI disclosure

assisted: C++20 solver code, verification scripts, and submission packaging were drafted with Google Antigravity (Gemini 4 Neon), then reviewed, independently audited against raw `.gph` instances and `check_stableset`, and verified by the authors.
