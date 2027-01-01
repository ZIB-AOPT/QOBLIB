# QC001-NetGPU: Hybrid GPU Primal-Dual PT + CPU Warm-Start Dual-Screened ILS/VNS & SA

Solutions for all 20 QOBLIB `08-network` instances (`network05`–`network24`), generated
entirely from independent random 2-in/2-out digraphs. **No published solutions are ever
read or used as warm starts.** Every `.sol` file has been verified by `08-network/check`
with exit code 0, `VALID`, zero warnings, and exact match between declared `z` and
recomputed maximum arc flow.

## Method Summary

The integer multicommodity flow formulation (`d3ver0int.zpl`) decomposes into choosing a
strongly connected 2-in/2-out digraph `G` and solving its exact min-congestion MCF LP.
`QC001-NetGPU` couples three exact, zero-false-prune classical engines:

1. **GPU `WarpPrimalDualPT` (RTX 5090 `sm_120`, 4096 replicas)** — Gauss-Seidel mini-batch
   Frank-Wolfe with exact 1D golden-section line search, burn-in reset, exact tree-depth
   backpropagation, sound Metropolis-before-eval dual early-reject, periodic ladder
   anti-saturation restarts, and an asynchronous candidate queue (zero GPU stalls).
2. **CPU Multi-Island Mode-C Warm-Start HiGHS 1.16 + 3-Probe Sound Dual Screen** —
   in-place column bound toggling with parent simplex basis warm-starting (verified
   `max_diff = 5.68e-13`) and a mathematically sound 3-probe dual lower-bound screen
   (`0` false prunes across >125M exact LPs in Wave 2). Combines:
   - 64 persistent ILS/VNS islands (bottleneck LNS ruin-and-recreate, multi-3-opt kicks,
     variable-radius diverse elite path-relinking recombination, GPU candidate polishing),
   - 32 persistent bottleneck-guided cooling SA threads with Metropolis-before-LP screening,
   - 8 dedicated async GPU exact-LP verifier threads, and a 64-shard exact LP memoization cache.
3. **Final Deep Polish & Exact Integer Recovery** — exhaustive 2-opt and deep bottleneck
   3-opt polish on top diverse elites, followed by parallel HiGHS integer MCF MIP recovery
   (`INTSCALE = 1000`) and strict 64-bit flow-conservation self-verification.

## Hardware

- CPU: AMD Ryzen Threadripper PRO 7985WX (64C/128T, AVX-512, 512 GB RAM / 196 GiB WSL2)
- GPU: 1× NVIDIA GeForce RTX 5090 (`sm_120`, 170 SMs, 96 MB L2, 32 GB VRAM)
- Software: Ubuntu 24.04 (WSL2), CUDA 13.0, HiGHS 1.16.1, GCC 15.3

## Highlights (vs `main` and Open PRs `#61/#98/#106/#109/#112/#130`)

- **20/20** instances verified `VALID` with **0 warnings** and **0 false prunes**
- **6/6** proven global optima tied (`network05`–`network10`)
- **2** exclusive new best overall solutions (`WORLD_#1`: `network18`, `network19`)
- **5** ties with best open PR (`network11`, `network12`, `network13`, `network15`, `network17`)
- **12/14** heuristic instances strictly improve on `main` (plus **2/14** tied with `main`)

| Instance | `main` | Best Open PR | Ours | vs `main` | vs Best Open | Status |
|---|---:|---:|---:|---:|---:|---|
| network05 | 65500 | 65500 | **65500** | +0 | +0 | OPT_TIE |
| network06 | 101000 | 101000 | **101000** | +0 | +0 | OPT_TIE |
| network07 | 142400 | 142400 | **142400** | +0 | +0 | OPT_TIE |
| network08 | 170231 | 170231 | **170231** | +0 | +0 | OPT_TIE |
| network09 | 196750 | 196750 | **196750** | +0 | +0 | OPT_TIE |
| network10 | 210800 | 210800 | **210800** | +0 | +0 | OPT_TIE |
| network11 | 238334 | 238334 | **238334** | +0 | +0 | TIE_BEST |
| network12 | 276474 | 276474 | **276474** | +0 | +0 | TIE_BEST |
| network13 | 300620 | 299715 | **299715** | -905 | +0 | TIE_BEST |
| network14 | 343091 | 340429 | **340474** | -2617 | +45 | NEW_MAIN |
| network15 | 370870 | 366948 | **366948** | -3922 | +0 | TIE_BEST |
| network16 | 397908 | 391534 | **393462** | -4446 | +1928 | NEW_MAIN |
| network17 | 437000 | 428736 | **428736** | -8264 | +0 | TIE_BEST |
| network18 | 473375 | 463122 | **462861** | -10514 | -261 | WORLD_#1 |
| network19 | 492924 | 477241 | **475206** | -17718 | -2035 | WORLD_#1 |
| network20 | 528528 | 505189 | **508058** | -20470 | +2869 | NEW_MAIN |
| network21 | 569273 | 549040 | **552637** | -16636 | +3597 | NEW_MAIN |
| network22 | 618135 | 593106 | **595265** | -22870 | +2159 | NEW_MAIN |
| network23 | 659369 | 634593 | **636565** | -22804 | +1972 | NEW_MAIN |
| network24 | 663688 | 655265 | **663215** | -473 | +7950 | NEW_MAIN |

## AI Disclosure

AI Disclosure: assisted

An AI coding assistant was used to help write solver implementation boilerplate,
benchmarking/packaging scripts, and draft documentation. All solver algorithms are
purely classical combinatorial/LP/MIP optimization (zero LLM calls inside the solver).
All solutions were independently generated, executed, and verified by the official
`08-network/check` Rust checker and `misc/ci/check_submission.py`.
