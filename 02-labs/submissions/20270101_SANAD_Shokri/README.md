# SANAD Quantum V1.7 — Open layer / closed core

**Proposed submitter:** Majdi Shokri, SANAD Technologies. Draft for named submitter review.
**Benchmark:** LABS, 16 instances, 25 seeds per instance (32001–32025).

## Scope and workflow
The proprietary solver uses ideal logical diagonal phase-oracle and reflection statevector simulation on CPU. The classical preprocessing constructs the ideal oracle table; its cost is included in reported CPU and elapsed times. Candidate measurements are decoded to original spin strings and their integer LABS objective independently checked. The private optimization implementation and internal search rules are not distributed. For n=2 the objective is constant; no phase query is used. For n>19 the simulated search is restricted to a subset of the original problem domain; witnesses are checked in the full original problem. These are not hardware runs or resource estimates for a compiled reversible oracle: no ancilla count, actual circuit depth, hardware runtime or quantum speedup is established. The logical register count excludes oracle ancillas. The per-run limit is 4096 ideal phase queries and 200 measurements. See the CSVs for hardware/software specifications and actual resource counts.

All 400 submitted witnesses match the reference optima on these instances. This is not a strict overall best-known-value improvement. The listed lower bound is the elementary floor(n/2) bound from correlation parity, not a general convergence or optimality theorem for this solver. An earlier matched-budget uniform baseline also attained the reference optimum on the tested block; no isolated superiority claim is made. Classification as Quantum Simulator and acceptance of the closed-core arrangement remain subject to maintainer review.

## Evidence and reproduction
- Per-instance summaries and 400 actual solution files; original measured timings retained.
- `evidence/submission_runs.csv`: original recorded results, resource usage, seed, and timings.
- `evidence/blackbox_reproduction.csv`: new local closed-core API reproduction; new timings are separate. All 400 results matched original energy, bits, phase-query count, measurement count, and maximum free logical qubits.
- `evidence/instance_metrics.csv`: original aggregate outcomes; see summaries for official mean timings.
- `evidence/reference_bkv.csv`: reference objective snapshot used for independent audit.
- `verify_submission.py`: public independent audit (Python standard library).
- `benchmark_client.py`: public reference client for the private service.

Run the offline audit from this folder:
```bash
python verify_submission.py . evidence/reference_bkv.csv
```
For independent solver execution, SANAD proposes controlled-access reproduction using the public HTTP API under maintainer agreement. The service has been tested locally but has not been deployed publicly; endpoint and credentials are not supplied in this draft. With an authorized endpoint, set the SANAD_CORE_TOKEN environment variable and run:
```bash
python benchmark_client.py --endpoint https://AUTHORIZED-SANAD-ENDPOINT --out reproduced.csv
```
The API accepts POST /v1/solve with JSON fields n, seed, budget and shots. It returns the run fields in evidence/submission_runs.csv plus version. No solver internals are returned. Reproduction requires access to the core, and offline witness checking alone is not independent access to the solver. The reference URL in each summary is the proposed merged submission location, not currently a published reference.

## AI disclosure
generated — ChatGPT (GPT-6.2) assisted in producing solver code, experimental scripts, validation and documentation. No AI model is used at solver runtime. Majdi Shokri must review and take responsibility before personally submitting the pull request.
