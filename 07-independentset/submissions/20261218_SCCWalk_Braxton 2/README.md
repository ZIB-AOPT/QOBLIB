# L2-Resident SCCWalk / NuMVC-SCC Local Search for Maximum Independent Set

Submitter: Stan Braxton (Green Collar Industries Inc.), 2026-12-18 (updated 2026-12-19 with verified size-98 solution).

## Results

We ran two experiment series of our L2-resident SCCWalk / NuMVC-SCC local search on `frb100-40` (4,000 vertices, 572,774 edges) on a single Apple M5 Pro laptop:

1. **Short portfolio (6 independent threads × 1,800 s, base seed `20261218`):** 3 / 6 runs reached **97** (fastest in `236.16 s`, mean time to run best `356.28 s`), and 3 / 6 reached **96**.
2. **Extended overnight portfolio (4 independent threads × 27,100 s, base seed `2026121904`):** Thread `T01` (`SCC-2E`) reached **98** at **`12,301.51 s`** (`9,949.54M` steps), strictly improving the standing QOBLIB best-known value of **97**. Thread `T00` (`SCC-1E`) also reached **97** in `122.29 s`.

| Instance | $n$ | Prior listed best | Best found | Time to best | Verified by `check_stableset` |
| :--- | ---: | :--- | ---: | ---: | :---: |
| `frb100-40` | 4,000 | 97 (best known) | **98** | **12,301.51 s** | **VALID (size 98, 0 conflicts)** |

## Method

A maximum independent set (stable set) is found as the complement of a minimum vertex cover (direct graph search; no MIP or QUBO formulation):

- **Core local search:** NuMVC two-stage exchange with edge weighting and multiplicative forgetting ($\rho = 0.30$, forgetting threshold $\gamma \in \{V/2, V/4\}$) (Cai et al., JAIR 2013), paired with **Strong Configuration Checking (SCC)** (Wang et al., 2017; Luo et al., 2019).
- **Winning configuration (`T01`, `SCC-2E`):** Strong Configuration Checking (adding a vertex to the cover does not reset `conf_change` of its neighbors; only removing a vertex from the cover sets `conf_change = 1` for neighbors outside the cover), 2-edge uncovered sampling (sample 2 random uncovered edges per step and select the best eligible endpoint), $\rho = 0.30$, $\gamma = V/4$.
- **Memory layout:** Interleaved CSR adjacency (`EdgeRef { uint32_t eid; uint16_t nbr; }`) and `uint16_t` edge weights (~1.14 MB per thread) keep the working set L2-cache-resident across concurrent performance-core threads, using a tight `raw_is_deg <= 2` removal-candidate list with exact fallback.

## Verification

The submitted size-98 solution `frb100-40/frb100-40_solution.sol` was independently verified with QOBLIB's official Rust checker (`07-independentset/check/target/release/check_stableset`):
- `Graph has 4000 nodes, 572774 edges, 1 components, stable set size = 98 is ok`
- `VALID: Solution successfully verified`

## Hardware and Software

- **Hardware:** Apple M5 Pro (15 CPU cores, 24 GB unified memory), macOS 26.5.2 (Build 25F84).
- **Software:** C++20 compiled with Apple clang 21.0.0 (`-std=c++20 -O3 -mcpu=native -pthread`), 1 single-threaded process/thread per independent run.

## AI disclosure

assisted — the C++20 local-search implementation and submission write-up were drafted with Google Antigravity (Gemini), then reviewed, executed, and independently verified against QOBLIB's official `check_stableset` verifier by the submitter (Stan Braxton), who takes full responsibility for the submission and opened the pull request.
