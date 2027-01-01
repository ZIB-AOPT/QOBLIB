# Submission for network22

This directory contains the submission for the problem **network22**.

| Field | Value 1 |
| --- | --- |
| Problem | network22 |
| Submitter | Rui Liu |
| Affiliation | Independent |
| Date | 2027-01-01 |
| ====== |  |
| Reference | https://github.com/lkquantum-dev/QOBLIB |
| Best Objective Value | 595265 |
| Optimality Bound | N/A |
| ====== |  |
| Modeling Approach | Reference integer multicommodity flow model d3ver0int.zpl, decomposed into combinatorial search over strongly connected 2-in/2-out digraphs scored by exact min-congestion MCF LP, with exact integer flow recovery (INTSCALE=1000) at the end. |
| # Decision Variables | 10165 |
| # Binary Variables | 462 |
| # Integer Variables | 9703 |
| # Continuous Variables | 0 |
| # Non-Zero Coefficients | 50358 |
| Coefficients Type | Integer |
| Coefficients Range | 1 - 1000000 |
| ====== |  |
| Workflow | QC001-NetGPU hybrid solver: (1) GPU WarpPrimalDualPT (CUDA sm_120, 4096 replicas, Gauss-Seidel mini-batch Frank-Wolfe with exact 1D golden-section line search and sound dual early-reject) feeds candidate topologies asynchronously; (2) CPU Mode-C warm-start HiGHS 1.16 simplex with 3-probe sound dual lower-bound screening (0 false prunes) runs multi-island bottleneck LNS/3-opt ILS-VNS, diverse elite path-relinking recombination, and bottleneck-guided cooling simulated annealing with a sharded exact LP memoization cache; (3) final deep bottleneck 3-opt polish on top diverse elites followed by parallel exact integer MCF MIP recovery. All initial digraphs are sampled independently at random; no published solutions are ever read. |
| Algorithm Type | Stochastic |
| Paradigm | Classical |
| # Runs | 5 |
| # Feasible Runs | 5 |
| # Successful Runs | 1 |
| Success Threshold | 0 |
| ====== |  |
| Hardware Specifications | AMD Ryzen Threadripper PRO 7985WX (64C/128T, AVX-512, 512 GB host RAM / 196 GiB WSL2), 1x NVIDIA GeForce RTX 5090 (sm_120, 170 SMs, 32 GB VRAM), Ubuntu 24.04 (WSL2), CUDA 13.0, HiGHS 1.16.1, GCC 15.3. |
| ====== |  |
| Total Runtime | 509.52 |
| Time to Solution | 477.92 |
| CPU Runtime | 509.52 |
| GPU Runtime | 509.52 |
| QPU Runtime | N/A |
| Other HW Runtime | N/A |
| ====== |  |
| Remarks | Best verified solution from independent run wave1/network22_s101 (E1+2opt). Improves main (618135) by -22870; +2159 vs best open PR (593106). Declared objective matches recomputed maximum arc flow exactly with 0 warnings. Verified with 08-network/check. |
