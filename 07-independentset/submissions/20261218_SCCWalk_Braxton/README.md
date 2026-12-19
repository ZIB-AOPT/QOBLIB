# L2-Resident SCCWalk / NuMVC-SCC Local Search for Maximum Independent Set

Submitter: Stan Braxton (Green Collar Industries Inc.), 2026-12-18.

## Results

We ran 6 independent stochastic threads (1,800 s wall-clock budget per thread on 6 performance cores of an Apple M5 Pro) on `frb100-40` (4,000 vertices, 572,774 edges).

| Instance | $n$ | Listed best (status) | Best found | Runs reaching 97 | Fastest time to 97 | Mean time to run best |
| :--- | ---: | :--- | ---: | :---: | ---: | ---: |
| `frb100-40` | 4,000 | 97 (best known) | **97** | 3 / 6 | **236.16 s** | 356.28 s |

- Three of six independent runs matched the standing QOBLIB best-known stable set size of **97** (Thread 5 at `236.16 s`, Thread 0 at `791.36 s`, Thread 2 at `807.11 s`); the other three runs reached **96** (`80.15 s`, `101.65 s`, `121.25 s`).
- The submitted 97-vertex independent set (`frb100-40/frb100-40_solution.sol`) is a distinct verified solution from the existing reference solution in `07-independentset/solutions/frb100-40.bst.sol`.

## Method

A maximum independent set (stable set) is found as the complement of a minimum vertex cover (direct graph search; no MIP or QUBO formulation):

- **Core local search:** NuMVC two-stage exchange with edge weighting and multiplicative forgetting ($\rho = 0.30$, forgetting threshold $\gamma \in \{V/2, V/4\}$) (Cai et al., JAIR 2013), paired with **Strong Configuration Checking (SCC)** (Wang et al., 2017; Luo et al., 2019) on 3 threads and classic NuMVC Configuration Checking (CC) on 3 threads.
- **6-thread portfolio (base seed `20261218`):**
  - `T0` (`SCC-1E`, $\gamma = V/2$), `T1` (`SCC-2E`, $\gamma = V/4$), `T2` (`SCC-1E`, $\gamma = V/2$)
  - `T3` (`CC-1E`, $\gamma = V/2$), `T4` (`CC-2E`, $\gamma = V/4$), `T5` (`CC-1E`, $\gamma = V/2$)
  - `1E` samples 1 random uncovered edge per step; `2E` samples 2 uncovered edges and picks the highest-scoring eligible endpoint.
- **Memory layout:** Interleaved CSR adjacency (`EdgeRef { uint32_t eid; uint16_t nbr; }`) and `uint16_t` edge weights (~1.14 MB per thread) keep the working set L2-cache-resident across all 6 concurrent performance-core threads, using a tight `raw_is_deg <= 2` removal-candidate list with exact fallback.

## Verification

The submitted solution `frb100-40/frb100-40_solution.sol` was verified with QOBLIB's official Rust checker (`07-independentset/check/target/release/check_stableset`):
- 4,000 nodes, 572,774 edges, 97 unique vertices in `[1, 4000]`, 0 edge conflicts (`VALID: Solution successfully verified`).

## Hardware and Software

- **Hardware:** Apple M5 Pro (15 CPU cores, 24 GB unified memory), macOS 26.5.2 (Build 25F84).
- **Software:** C++20 compiled with Apple clang 21.0.0 (`-std=c++20 -O3 -mcpu=native -pthread`), 6 concurrent threads (1 thread per independent run).

## AI disclosure

assisted — the C++20 local-search implementation and submission write-up were drafted with Google Antigravity (Gemini), then reviewed, executed, and independently verified against QOBLIB's official `check_stableset` verifier by the submitter (Stan Braxton), who takes full responsibility for the submission and opens the pull request.
