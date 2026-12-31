# MEA Annealer Engine v15.1 (CPU-only Ising + DLS-MC) for Maximum Independent Set

Submitter: Bruno Loureiro Desidera (Independent), 2026-12-31.

## Method Summary

Proprietary LLVM-compiled Ising/QUBO annealer (**MEA Annealer Engine v15.1**, Python 3.11 + Numba parallel CPU) with an edge-penalized Ising formulation (`P = 1.15`), hybrid cosine-exponential cooling (`T0 = 1.2`), greedy feasibility repair, `(1,2)`-swap, and reservoir-sampled dynamic local search.

## Hardware & Execution

- CPU: AMD Ryzen Laptop CPU (16 logical threads), 24 GB DDR4-3200 RAM, Windows 11.
- Runs: 3 independent multi-threaded seeds per instance; times reported are wall-clock CPU runtimes.

## AI Disclosure

- Disclosure level: `assisted`.
- Tool: Google Gemini (LLM assistant).
- Scope: Assisted in drafting QOBLIB submission export/formatting scripts and tuning the MIS local-search post-processing wrappers; all runs, verification, and solver integration were executed and reviewed by the submitter.

## Results (38 / 50 matched official BKV)

| Instance | n | Listed best (status) | MEA | Diff | Mean Runtime (s) |
| :--- | ---: | :--- | ---: | ---: | ---: |
| C125-9 | 125 | 34 (optimal) | 34 | +0 | 0.0559 |
| C4000-5 | 4000 | 18 (best known) | 17 | -1 | 1.1522 |
| C500-9 | 500 | 57 (best known) | 56 | -1 | 0.2032 |
| MANN-a9 | 45 | 3 (optimal) | 3 | +0 | 0.0345 |
| R_1000_005_1 | 1000 | 117 (best known) | 115 | -2 | 0.3095 |
| R_500_005_1 | 500 | 91 (best known) | 91 | +0 | 0.1237 |
| aves-sparrow-social | 52 | 13 (optimal) | 13 | +0 | 0.0558 |
| brock200-1 | 200 | 6 (optimal) | 6 | +0 | 0.2077 |
| brock200-2 | 200 | 12 (optimal) | 12 | +0 | 0.0998 |
| brock200-3 | 200 | 9 (optimal) | 9 | +0 | 0.1133 |
| brock200-4 | 200 | 8 (optimal) | 8 | +0 | 0.1220 |
| brock400-1 | 400 | 27 (optimal) | 25 | -2 | 0.2309 |
| brock800-1 | 800 | 23 (optimal) | 21 | -2 | 0.4010 |
| c-fat200-1 | 200 | 18 (optimal) | 18 | +0 | 0.4507 |
| chesapeake | 39 | 17 (optimal) | 17 | +0 | 0.0269 |
| es60fst01 | 123 | 60 (optimal) | 60 | +0 | 0.0571 |
| es60fst02 | 186 | 88 (optimal) | 88 | +0 | 0.0602 |
| es60fst03 | 113 | 55 (optimal) | 55 | +0 | 0.0477 |
| es60fst04 | 162 | 78 (optimal) | 78 | +0 | 0.0608 |
| farm | 17 | 10 (optimal) | 10 | +0 | 0.0210 |
| football | 35 | 16 (optimal) | 16 | +0 | 0.0245 |
| frb100-40 | 4000 | 97 (best known) | 92 | -5 | 1.1739 |
| frb45-21-3 | 945 | 45 (optimal) | 43 | -2 | 0.5332 |
| frb50-23-3 | 1150 | 50 (optimal) | 48 | -2 | 0.6120 |
| frb53-24-1 | 1272 | 53 (best known) | 50 | -3 | 0.7891 |
| frb59-26-2 | 1534 | 59 (optimal) | 56 | -3 | 0.4098 |
| gen200_p0-9_44 | 200 | 44 (optimal) | 44 | +0 | 0.0639 |
| hamming10-4 | 1024 | 40 (best known) | 40 | +0 | 0.8698 |
| hamming6-2 | 64 | 2 (optimal) | 2 | +0 | 0.2691 |
| hamming6-4 | 64 | 12 (optimal) | 12 | +0 | 0.0352 |
| ibm32 | 32 | 13 (optimal) | 13 | +0 | 0.0192 |
| insecta-ant-colony1-day38 | 56 | 6 (optimal) | 6 | +0 | 0.0356 |
| insecta-ant-colony3-day09 | 160 | 9 (optimal) | 9 | +0 | 0.0904 |
| johnson16-2-4 | 120 | 15 (optimal) | 15 | +0 | 0.0673 |
| johnson8-2-4 | 28 | 7 (optimal) | 7 | +0 | 0.0192 |
| johnson8-4-4 | 70 | 5 (optimal) | 5 | +0 | 0.0359 |
| karate | 34 | 20 (optimal) | 20 | +0 | 0.0253 |
| keller4 | 171 | 11 (optimal) | 11 | +0 | 0.0856 |
| keller6 | 3361 | 59 (best known) | 59 | +0 | 1.2183 |
| mammalia-kangaroo-interactions | 17 | 4 (optimal) | 4 | +0 | 0.0205 |
| p_hat1500-1 | 1500 | 12 (optimal) | 12 | +0 | 0.8385 |
| p_hat1500-3 | 1500 | 94 (optimal) | 94 | +0 | 0.5709 |
| sloane_1dc_128 | 128 | 16 (optimal) | 16 | +0 | 0.0623 |
| sloane_1dc_64 | 64 | 10 (optimal) | 10 | +0 | 0.0335 |
| sloane_1zc_128 | 128 | 18 (optimal) | 18 | +0 | 0.0510 |
| sloane_2dc_128 | 128 | 5 (optimal) | 5 | +0 | 0.1432 |
| socfb-haverford76 | 1446 | 282 (best known) | 282 | +0 | 0.4707 |
| socfb-trinity100 | 2613 | 499 (best known) | 498 | -1 | 0.3869 |
| sorrell4 | 2048 | 24 (optimal) | 24 | +0 | 0.9142 |
| sorrell7 | 2048 | 198 (best known) | 189 | -9 | 0.3176 |
