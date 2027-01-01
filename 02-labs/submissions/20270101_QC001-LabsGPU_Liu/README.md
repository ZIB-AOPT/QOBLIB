# QC001-LabsGPU: Warp-Cooperative Incremental Exact Tabu/MTS on RTX 5090

Independent solutions for all 34 open QOBLIB `02-labs` instances (`labs067`–`labs100`),
generated from random initial sequences with **zero published solutions ever read or used**.
Every `.sol` file has been verified by `02-labs/check` with exit code `0`, `VALID`, and
exact energy agreement (`0` GPU/CPU mismatches across all >58 trillion exact flip evaluations).

## Method Summary

- **Warp-cooperative incremental exact `C_k` maintenance** (`CUDA sm_120`, 4096 replicas): maintains exact autocorrelation sums `C_k` and performs full 1-flip delta evaluation across every warp with deterministic strict total-order `(dE, tie, idx)` reduction.
- **Memetic Tabu Search (MTS)**: couples adaptive tabu tenure with crossover/mutation restarts.
- **Odd-`N` hybrid skew-symmetric projection**: searches the skew-symmetric half-space first, then polishes in full space.
- **Throughput**: `15.23B–21.66B` exact flip evaluations/second on a single RTX 5090 (90s budget per instance).

## Hardware

- GPU: 1× NVIDIA GeForce RTX 5090 (`sm_120`, 170 SMs, 32 GB VRAM)
- CPU: AMD Ryzen Threadripper PRO 7985WX (64C/128T, host only)
- Software: Ubuntu 24.04 (WSL2), CUDA 13.0

## Highlights (vs `main` BKVs)

- **34/34** instances verified `VALID` by `02-labs/check` (`mismatches = 0`)
- **21/34** instances **tie `main` BKV**, including:
  - **12/12** consecutive `labs067`–`labs078` (incl. 2026 Quicopt records `labs068=250`, `labs069=274`, `labs070=295`, `labs072=300`)
  - Plus `labs080=352`, `labs082=377`, `labs083=377`, `labs084=430`, `labs087=431`, `labs091=477`, `labs095=479`, `labs097=536`, `labs099=577`
- Validated first on proven-optimal gate `labs045/055/063/065/066` (5/5 optimal hit in `0.02s–3.61s`).

| Instance | `N` | `main` BKV | Ours | Diff | Status | Best Src | Rate | TTS | Wall |
|---|---:|---:|---:|---:|---|---|---:|---:|---:|
| labs067 | 67 | 241 | **241** | +0 | TIE_BKV | SKEW-MTS | 17.30B/s | 0.09s | 90.01s |
| labs068 | 68 | 250 | **250** | +0 | TIE_BKV | FULL-MTS | 21.25B/s | 0.26s | 90.00s |
| labs069 | 69 | 274 | **274** | +0 | TIE_BKV | FULL-MTS | 17.49B/s | 51.00s | 90.04s |
| labs070 | 70 | 295 | **295** | +0 | TIE_BKV | FULL-MTS | 21.35B/s | 5.57s | 90.03s |
| labs071 | 71 | 275 | **275** | +0 | TIE_BKV | SKEW-MTS | 17.51B/s | 0.04s | 90.02s |
| labs072 | 72 | 300 | **300** | +0 | TIE_BKV | FULL-MTS | 21.35B/s | 2.64s | 90.05s |
| labs073 | 73 | 308 | **308** | +0 | TIE_BKV | FULL-MTS | 17.33B/s | 49.90s | 90.05s |
| labs074 | 74 | 341 | **341** | +0 | TIE_BKV | FULL-MTS | 21.31B/s | 23.15s | 90.05s |
| labs075 | 75 | 329 | **329** | +0 | TIE_BKV | FULL-MTS | 17.41B/s | 75.46s | 90.02s |
| labs076 | 76 | 334 | **334** | +0 | TIE_BKV | FULL-MTS | 21.35B/s | 18.93s | 90.03s |
| labs077 | 77 | 358 | **358** | +0 | TIE_BKV | SKEW-MTS | 17.40B/s | 0.05s | 90.00s |
| labs078 | 78 | 347 | **347** | +0 | TIE_BKV | FULL-MTS | 21.52B/s | 7.06s | 90.05s |
| labs079 | 79 | 339 | **363** | +24 | GAP | FULL-MTS | 17.58B/s | 58.72s | 90.01s |
| labs080 | 80 | 352 | **352** | +0 | TIE_BKV | FULL-MTS | 21.56B/s | 4.37s | 90.04s |
| labs081 | 81 | 372 | **388** | +16 | GAP | FULL-MTS | 17.62B/s | 52.86s | 90.01s |
| labs082 | 82 | 377 | **377** | +0 | TIE_BKV | FULL-MTS | 21.65B/s | 37.43s | 90.05s |
| labs083 | 83 | 377 | **377** | +0 | TIE_BKV | SKEW-MTS | 17.52B/s | 0.05s | 90.04s |
| labs084 | 84 | 430 | **430** | +0 | TIE_BKV | FULL-MTS | 21.13B/s | 72.19s | 90.01s |
| labs085 | 85 | 414 | **442** | +28 | GAP | SKEW-MTS | 17.59B/s | 0.05s | 90.02s |
| labs086 | 86 | 439 | **447** | +8 | GAP | FULL-MTS | 21.52B/s | 21.04s | 90.02s |
| labs087 | 87 | 431 | **431** | +0 | TIE_BKV | FULL-MTS | 17.31B/s | 74.69s | 90.06s |
| labs088 | 88 | 448 | **452** | +4 | GAP | FULL-MTS | 21.28B/s | 47.76s | 90.06s |
| labs089 | 89 | 432 | **484** | +52 | GAP | SKEW-MTS | 17.52B/s | 0.05s | 90.05s |
| labs090 | 90 | 453 | **509** | +56 | GAP | FULL-MTS | 21.58B/s | 61.24s | 90.06s |
| labs091 | 91 | 477 | **477** | +0 | TIE_BKV | SKEW-MTS | 17.66B/s | 0.05s | 90.05s |
| labs092 | 92 | 498 | **522** | +24 | GAP | FULL-MTS | 21.66B/s | 48.17s | 90.06s |
| labs093 | 93 | 486 | **502** | +16 | GAP | SKEW-MTS | 17.71B/s | 0.05s | 90.07s |
| labs094 | 94 | 499 | **579** | +80 | GAP | FULL-MTS | 21.34B/s | 63.59s | 90.01s |
| labs095 | 95 | 479 | **479** | +0 | TIE_BKV | SKEW-MTS | 17.57B/s | 0.05s | 90.01s |
| labs096 | 96 | 520 | **612** | +92 | GAP | FULL-MTS | 20.64B/s | 30.17s | 90.05s |
| labs097 | 97 | 536 | **536** | +0 | TIE_BKV | SKEW-MTS | 15.45B/s | 0.06s | 90.02s |
| labs098 | 98 | 545 | **625** | +80 | GAP | FULL-MTS | 16.44B/s | 47.92s | 90.06s |
| labs099 | 99 | 577 | **577** | +0 | TIE_BKV | SKEW-MTS | 15.23B/s | 0.06s | 90.04s |
| labs100 | 100 | 578 | **686** | +108 | GAP | FULL-MTS | 16.43B/s | 39.52s | 90.04s |

## AI Disclosure

AI Disclosure: assisted

An AI coding assistant helped write CUDA boilerplate, packaging/verification scripts, and
draft documentation. All solver algorithms are purely classical combinatorial optimization
(zero LLM calls inside the solver). Every solution was generated independently and verified
by the official `02-labs/check` Rust checker and `misc/ci/check_submission.py`.
