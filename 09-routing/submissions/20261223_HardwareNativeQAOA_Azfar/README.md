# Hardware-native QAOA for route orientation on IBM Chicago

Talha Azfar · Rensselaer Polytechnic Institute · 23 December 2026

We ran a hybrid routing heuristic on the 55 QOBLIB XSH instances. The classical controller selected candidate partitions and constructed small neighborhoods of route orders. IBM Chicago sampled the order choices. The controller returned the cheapest feasible partition assembled from those measurements. **Every route in a reported solution was decoded from a measured bit string in that trial.** There was no classical repair, fallback order or exact pricing inside the search. This is not an end-to-end quantum encoding of the routing problem.

## Results

Each instance received five fresh runs under one fixed policy. Every run produced a feasible solution. Of 275 solutions, 267 matched the [reference cost](../../solutions/README.md). The best of five matched all 55: 54 marked optimal and one marked best known (XSH-n20-k4-21, cost 842). Matching costs does not prove optimality. The optimality-bound column is N/A. The mean relative gap over all 275 runs was 0.01382%; the best-of-five gap was zero. Of the 55 instances, 47 matched in every run and eight matched in four. No instance was singled out for a rerun.

| Trial | Classical base seed | Matches / 55 | Nonmatches (instance suffix) | Batch seconds excluding queue |
|---:|---:|---:|:---|---:|
| 1 | 132721 | 54 | 52 | 16.972 |
| 2 | 261707 | 54 | 16 | 17.049 |
| 3 | 338831 | 53 | 13, 31 | 18.497 |
| 4 | 414697 | 54 | 42 | 17.285 |
| 5 | 590041 | 52 | 12, 27, 53 | 17.034 |

Each solution file uses the first run achieving that instance's best cost, with success threshold zero. Runs were not combined at route level. The eight parallel registers, two shots and multiple groups are not independent trials. Separate jobs used fresh quantum measurements. The previous adaptive local-move pilot is not one of these runs.

**Development scope.** The XSH suite was used for development, not held out. Exact classical results on these same instances informed partition-rank coverage analysis and offline tests of orientation proposals and normalization. The retained count of 16, template count and sampling policy reflect those experiments. No reference costs, exact orders or stored best partitions were read by the live solver. Only the fixed instance files were used as problem inputs.

## Algorithm

1. The [instances](../../instances/README.md) are by Eduardo Uchoa and Eduardo Queiroga (QOBLIB, CC BY 4.0). The 20 customers exactly fill four vehicles. For each instance enumerate full-load groups using demand subset DP. Use depot-rooted 1-tree bounds and customer-price adjustments to prioritize disjoint partial covers in a heap, breaking permutation symmetry by anchoring a remaining customer. The final group is forced. Stop after 64 complete partitions. This is a cap on completed candidates, not an exact search or a limit on partial expansions.
2. For the groups in those covers, strengthen the bound by trying each special vertex and up to 32 depot-rooted subgradient iterations. Keep the 16 partitions of lowest summed bounds. Treat a customer group appearing in several partitions as one subproblem. Process distinct groups in sorted order. There are 1,826 such groups across the suite per trial.
3. Initialize Python `Random((base_seed << 8) + instance_number)` separately for each instance. Generate eight templates per group. Shuffle the sorted customers; hold the last one out. Build a cycle on the depot and all other group members by starting with the next customer from the end, then inserting the remaining customers in list order at minimum incremental distance. Rotate the cycle to the closest vertex to the held-out customer (including the depot), randomly choose traversal direction and prepend that customer. Pair the first `2m` vertices consecutively, with `m = max(2, floor(group_size/2))`. Randomize each pair's initial direction. Remaining vertices are fixed. Each bit reverses one pair. Decoding rotates the cycle back to depot 0. All choices preserve group membership and load.
4. For each boundary between consecutive blocks including the wrap-around, tabulate distances between the outgoing and incoming vertices for both orientations. With `z_i = 1 - 2 x_i`, the local score is `C + sum h_i z_i + sum J_ij z_i z_j`. For boundary values `a,b,c,d` in 00,01,10,11 order, add `(a+b-c-d)/4` and `(a-b+c-d)/4` to the fields and `(a-b-c+d)/4` to the interaction. A fixed block repeats its endpoint. Interior distances are constant. The nonzero interactions lie on a path, including the two-pair case where both boundaries contribute to the same edge. CSV sizes are per-instance maxima over individual unpadded logical models, not global CVRP variable counts. Ranges refer to raw nonconstant Ising terms, before scaling.
5. Prepare the uniform state. Apply three cost and transverse-X mixer layers, with `(gamma,beta)` = `(0.7333333333333334,-0.65)`, `(1.4666666666666668,-0.475)`, `(2.2,-0.3)`. Omit C; divide all other terms by 1.6 times their Euclidean norm, leaving zero models zero. Use `RZ(2 gamma h)`, `RZZ(2 gamma J)` and `RX(2 beta)` with scaled coefficients. No online angle optimization.
6. Take two classified shots per packed circuit. Mask off unused bits, remove duplicates within a template and score the measured orders directly with the original rounded EUC_2D distances. Retain the first cheapest order per group, then the first minimum-cost partition over the 16 sums of four route costs. Check customer coverage, capacities and total distance independently before returning a solution.

## Hardware and accounting

IBM Quantum `ibm_chicago`, 120-qubit Nighthawk, Qiskit 2.6.3, qiskit-ibm-runtime 0.52.0, SamplerV2 in job mode. Host: Intel Core i9-13900K (24 cores, 32 threads), Ubuntu 22.04.5 LTS, Python 3.11.15, NumPy 2.4.6, rustworkx 0.18.1. One controller, OpenBLAS, MKL, OpenMP and Rayon thread counts set to one. Gate and measurement twirling off; qubit initialization on.

Each job covered 55 instances, one parameter sweep per instance. Each sweep row packed the eight templates of one customer group on eight disjoint four-qubit lines. Physical wire order, low bit first: `71 81 91 101`; `96 97 98 99`; `20 30 40 50`; `38 48 58 68`; `43 53 63 73`; `36 46 56 66`; `15 16 17 18`; `112 113 114 115`. The compiled parameterized circuit used 144 CZs at CZ depth 12, no routing swaps. These are template counts: each model had only 2–4 orientation bits; unused coefficients were zero, but padded gates were not removed by the client. 65,705 of the 73,040 logical models had at least one nonzero coupling.

The five jobs had 9,130 packed parameter settings and 18,260 physical shot repetitions. They yielded 146,080 measured register strings and 108,475 single-route scores after within-template deduplication. Per instance per run the controller compared 16 full partition costs plus one independent final recomputation. Neither the 64 lower-bound scores nor the individual route scores are full CVRP evaluations.

### Timing convention

**Shared timings are not standalone latency.** Each trial used a single synchronized 55-instance batch. The total, CPU and QPU columns repeat the same measured batch means in each summary; do not sum them over instances. No billing or elapsed counter was divided by 55 to infer a standalone solve time.

- Total runtime: mean **17.3673 s** per batch (median 17.0490 s, sample standard deviation 0.6426 s). Timer starts before loading the instances and building all models, includes input logging, submission, transfer, service time, polling, retrieval, saving masks and all 55 selections, and stops after the last case validation. Subtract IBM creation-to-running time for queueing. Account setup, calibration lookup, one-time client compilation and placement (0.3345 s), preflight and subsequent audits are outside the timer. Remote service overhead cannot be disaggregated further. The five measured intervals sum to 86.8366 s after queue subtraction.
- TTS: mean from the same start to the case's validated return, excluding the same queue interval. The solver emits a single result per trial after all group samples are in. The time series records that event, not partial routes, partitions visited internally by a reduction, or the first time a target supplied by the benchmark was reached.
- CPU runtime: mean controller process CPU time over the batch including client-library CPU, 1.6677 s. The separate wall interval outside the submission-to-result call averaged 1.4748 s per batch. These are different clocks.
- QPU runtime: mean IBM `circuits_execution_time_ns` converted to seconds, 0.0384447488 s per batch. This is not service latency. Mean running-to-finished interval was 14.3442 s. IBM reported seven charged QPU seconds per live job (35 total); separately a non-hardware preflight on `mock_chicago` reported seven in its charge field. No mock results were scored. Timing components overlap.

## Controls and validation

The [trial ledger](misc/trials.csv) gives batch timings and counts. The [case ledger](misc/rows.csv) includes all individual results. Rank is one-based. `local_optima` counts templates hitting a minimum in two shots, `expected_random` is the sum of exact two-draw uniform hit probabilities and `checked_masks` counts offline verification work. `uniform_match` is the simulated frequency of reaching the reference cost on that trial's templates.

- Re-fetching the five completed jobs matched every saved register and shot. Regeneration from seeds reproduced ordered templates and parameter values. After the runs, exhaustive local checks compared Ising and direct cycle costs on 422,880 mask assignments. All 275 trial solutions passed the official Rust routing checker at their recorded costs.
- A [uniform control](misc/uniform.csv) used the same templates, two uniform independent masks with replacement and the same selection rule. NumPy `default_rng(98765)`, 256 repetitions of the five-trial design. The average single trial matched 35.75 of 55 versus 53.4 on hardware. Uniform best-of-five averaged 53.80, reaching all 55 in 71 of 256 repetitions. This comparison tests the orientation sampler, not an advantage over an optimized classical solver.
- A [classical control](misc/classical.csv) rebuilt the same partition shortlist and used memoized exact tour ordering instead of orientation sampling. It matched all 55 in one pass, averaging 27.25 ms per instance including shortlist construction. The earlier all-group exact enumeration averaged 59.52 ms. These are local measurements, not public leaderboard times. The shortlist accounts for much of the result. No quantum speedup or proof of optimality is claimed.

## AI disclosure

`generated` — Hermes Agent (gpt-6.3-astra) generated the solver implementation, hardware orchestration, validation, analysis and submission text. No language model was invoked during optimization to choose partitions, orders or samples.
