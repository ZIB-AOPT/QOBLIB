# BloqSeed quantum stage on IBM hardware (LABS)

Raw samples from the quantum stage of BloqSeed on two IBM Heron processors, `ibm_kingston` and `ibm_fez`, for odd N = 21-67 (13 instances).

Reference: https://arxiv.org/abs/2612.22202

## Method

For odd N the circuit uses the centered skew-symmetric encoding: (N-1)/2 qubits, one per free spin. It keeps the K terms of the skew-symmetric LABS polynomial with the largest |coefficient| and applies one first-order Trotter step of a continuous-time quantum walk from the uniform superposition: `exp(-i theta H_K)` with `theta = 0.1/N`, then `exp(i beta sum_i X_i)` with `beta = 0.2`. The angles are the same rule at every N and were fixed before any hardware run; there is no variational optimisation. Design A (N = 21-49) keeps K = max(8, nearest integer to 1.9N - 25) terms with 3 repeats per processor; design B (N = 53-67) keeps K = 40 terms with 5 repeats per processor. No readout mitigation and no classical post-processing: each solution file is the lowest-energy raw measured sample of one run.

## Results

| Instance | Design | Qubits | K | 2q gates | Runs | Shots/run | Best ibm_kingston | Best ibm_fez | Best | QOBLIB value | Runs at QOBLIB value | QPU s/run (est.) |
| --- | --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| labs021 | A | 10 | 15 | 65 | 6 | 6,000 | 26 | 26 | 26 | 26 | 6 | 1.76 |
| labs025 | A | 12 | 22 | 98 | 6 | 6,000 | 52 | 52 | 52 | 36 | 0 | 1.76 |
| labs029 | A | 14 | 30 | 146/148 | 6 | 6,000 | 62 | 62 | 62 | 62 | 5 | 1.76 |
| labs033 | A | 16 | 38 | 172 | 6 | 6,000 | 88 | 88 | 88 | 64 | 0 | 1.76 |
| labs037 | A | 18 | 45 | 222 | 6 | 6,000 | 130 | 106 | 106 | 86 | 0 | 1.76 |
| labs041 | A | 20 | 53 | 267 | 6 | 6,000 | 180 | 172 | 172 | 108 | 0 | 1.76 |
| labs045 | A | 22 | 60 | 292 | 6 | 6,000 | 190 | 206 | 190 | 118 | 0 | 1.76 |
| labs049 | A | 24 | 68 | 351 | 6 | 6,000 | 272 | 264 | 264 | 136 | 0 | 1.76 |
| labs053 | B | 26 | 40 | 185 | 10 | 8,000 | 274 | 274 | 274 | 170 | 0 | 2.21 |
| labs057 | B | 28 | 40 | 185 | 10 | 12,000 | 380 | 348 | 348 | 188 | 0 | 3.31 |
| labs061 | B | 30 | 40 | 185 | 10 | 16,000 | 422 | 382 | 382 | 226 | 0 | 4.42 |
| labs065 | B | 32 | 40 | 185 | 10 | 24,000 | 496 | 488 | 488 | 240 | 0 | 6.63 |
| labs067 | B | 33 | 40 | 199 | 10 | 28,000 | 553 | 505 | 505 | 241 (best known) | 0 | 7.73 |

Runs are numbered ibm_kingston repeats first, then ibm_fez: `labsNNN_solution_<i>.sol`.

## Notes

- Paradigm: Quantum Hardware. The circuit shifts the mean energy of the samples below random sampling (tested against a matched control in the reference), but at these sizes the lowest sample is far from the best known value and is set mainly by the number of shots.
- The circuit can only output skew-symmetric sequences.
- QPU Runtime is an estimate: each job's QPU time apportioned by shot share. Each job also ran matched-control circuits, which are not part of this submission.
- IBM Quantum jobs: design A `db3t7bklf4us73c1t070` (ibm_kingston), `db3u94cvf2bc73ctput0` (ibm_fez); design B `db3v4vcvf2bc73ctr72g` (ibm_kingston), `db3vhqklf4us73c20310` (ibm_fez); all on 8 October 2026 (UTC).
- Software: Qiskit 2.5, qiskit-ibm-runtime 0.48.

## AI disclosure

assisted - the export script that builds this submission folder (solution files, summary CSVs and READMEs) and the text of this README and the CSVs were drafted with Claude Code (Claude Opus 5.5), then reviewed and edited by the authors.
