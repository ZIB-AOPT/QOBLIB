# Soumission : LUNAR OS, noyau bare-metal hybride (443 Ko) et exécution matérielle sur ibm_marrakesh

Date : 3 décembre 2026. Déposant : Marc Guérin (personne nommée responsable de cette soumission et de l'ouverture de la pull request).

## Présentation

Auteur : Marc Guérin, 23 ans, développeur indépendant, Suisse, créateur de LUNAR OS, un noyau système bare-metal autonome de 443 Ko (zéro dépendance externe) doté de son propre langage et compilateur dédié au pilotage bas niveau et à l'orchestration hybride CPU/QPU.

Affiliation : Marc Guérin, 23 ans, développeur indépendant, Suisse.

Résultats vérifiés sur ibm_marrakesh (13 Job IDs auditables) :

• 4/4 instances validées par les vérificateurs officiels QOBLIB : labs025 (36/36), karate (20/20), B3_3_10 (3/3) et po_a010_t10 (−90 777, faisable).

• Routage matériel adaptatif (W_edge) : 0 porte placée sur des qubits morts d'ibm_marrakesh (contre 19 sur karate et 10 sur po_a010_t10 avec la transpilation Qiskit standard). Les runs comparatifs, sur karate et labs025 seulement, ont utilisé 256 tirs (arrêt précoce) contre 4 000 tirs pour le bras Qiskit. Les runs principaux de soumission ont utilisé 512 tirs par circuit.

• Transparence méthodologique : les temps CPU (prétraitement, filtrage et polissage local sous LUNAR OS) et les temps QPU purs sur ibm_marrakesh sont déclarés séparément.

Architecture, algorithmes et conception par l'auteur. Un assistant IA a contribué à l'implémentation de certains modules, aux tests et à la documentation. Tous les résultats proviennent des jobs IBM listés.

## Gains mesurés face à la chaîne Qiskit standard

Chiffres uniquement tête à tête, déjà journalisés, contre Qiskit opt3. Aucun avantage face à un solveur classique n'est revendiqué. Les optima finaux des 4 instances viennent du polissage CPU (voir la note honnête plus bas).

| Métrique | LUNAR | Qiskit opt3 | Source |
|---|---|---|---|
| Portes sur qubits morts, karate, même circuit logique | 0 | 19 (dont 4 portes 2q) | QUANTUMBASEL_TABLE.md, comparison_runs_early_stop_vs_qiskit.csv |
| Portes sur qubits morts, po_a010_t10, même circuit logique | 0 | 10 (dont 2 portes 2q) | QUANTUMBASEL_TABLE.md |
| Tirs, karate, runs comparatifs (arrêt précoce) | 256 | 4 000 (16 fois moins de tirs côté LUNAR) | comparison_runs_early_stop_vs_qiskit.csv |
| Tirs, labs025, runs comparatifs | 768 (3 salves de 256) | 4 000 | comparison_runs_early_stop_vs_qiskit.csv |
| Temps QPU facturé, un run comparatif (karate + labs025 ensemble) | 6 s (plusieurs jobs) | 4 s (un seul job) | comparison_runs_early_stop_vs_qiskit.csv |
| LABS-25, CNOT logiques (regroupement Γ22 contre ladder non groupé) | 2 916 | 4 864 | HYBRIDE_REPORT.md |
| LABS-25, CZ après routage Qiskit opt3, graines 1/2/3 (circuit Γ22 contre ladder non groupé) | 16 265 / 16 278 / 16 213 | 20 273 / 20 334 / 20 206 (−19,8 % côté groupé) | HYBRIDE_REPORT.md |
| LABS-25, profondeur 2q après Qiskit opt3, graines 1/2/3 (même comparaison) | 8 458 / 8 776 / 8 338 | 10 591 / 10 355 / 10 107 (−18 % côté groupé) | HYBRIDE_REPORT.md |
| LABS-12, CNOT logiques, puis CZ Qiskit opt3, graines 1/2/3 | 298 ; 1 091 / 1 119 / 1 082 | 490 ; 1 382 / 1 402 / 1 349 (−39 % et −21 %) | HYBRIDE_REPORT.md |
| Portes 2q sur le qubit fantôme q46, ms_04_100_003 (simulation calibrée, pas un job de soumission) | 0 | 33 | HYBRIDE_REPORT.md |

Sur karate, labs025 et B3_3_10, le nombre de CZ est identique sur le même circuit logique. Sur le même circuit LABS-25 déjà groupé, le routeur W_edge fait moins bien que Qiskit opt3 (21 908 CZ contre environ 16 250, HYBRIDE_REPORT.md). Aucun taux de réussite par tir ni taux de rejet de filtre n'a été journalisé comme un gain tête à tête contre Qiskit.

## Collaboration et partenariats

Je recherche des partenaires industriels, laboratoires ou intégrateurs en Suisse et en France pour déployer des pilotes technologiques (PoC) et accords de licence logicielle autour du contrôle quantique bas niveau, de l'optimisation de circuits sans qubit mort et de l'exécution temps réel embarquée.

---

# Submission: LUNAR OS, hybrid bare-metal kernel (443 KB) and hardware execution on ibm_marrakesh

Date: 3 December 2026. Submitter: Marc Guérin (named person responsible for this submission and for opening the pull request).

## Presentation

Author: Marc Guérin, 23, independent developer, Switzerland, creator of LUNAR OS, a standalone bare-metal system kernel of 443 KB (zero external dependency) with its own language and compiler dedicated to low-level control and hybrid CPU/QPU orchestration.

Affiliation: Marc Guérin, 23, independent developer, Switzerland.

Results verified on ibm_marrakesh (13 auditable Job IDs):

• 4/4 instances validated by the official QOBLIB checkers: labs025 (36/36), karate (20/20), B3_3_10 (3/3) and po_a010_t10 (−90 777, feasible).

• Adaptive hardware routing (W_edge): 0 gate placed on dead qubits of ibm_marrakesh (against 19 on karate and 10 on po_a010_t10 with standard Qiskit transpilation). The comparison runs, on karate and labs025 only, used 256 shots (early stop) against 4,000 shots for the Qiskit arm. The main submission runs used 512 shots per circuit.

• Methodological transparency: CPU times (preprocessing, filtering and local polish under LUNAR OS) and pure QPU times on ibm_marrakesh are reported separately.

Architecture, algorithms and design by the author. An AI assistant contributed to the implementation of some modules, to the tests and to the documentation. All results come from the IBM jobs listed.

## Measured gains vs standard Qiskit pipeline

Head-to-head figures only, already logged, against Qiskit opt3. No advantage over a classical solver is claimed. The final optima of the 4 instances come from the CPU polish (see the honest note below).

| Metric | LUNAR | Qiskit opt3 | Source |
|---|---|---|---|
| Gates on dead qubits, karate, same logical circuit | 0 | 19 (of which 4 two-qubit gates) | QUANTUMBASEL_TABLE.md, comparison_runs_early_stop_vs_qiskit.csv |
| Gates on dead qubits, po_a010_t10, same logical circuit | 0 | 10 (of which 2 two-qubit gates) | QUANTUMBASEL_TABLE.md |
| Shots, karate, comparison runs (early stop) | 256 | 4,000 (16 times fewer shots on the LUNAR side) | comparison_runs_early_stop_vs_qiskit.csv |
| Shots, labs025, comparison runs | 768 (3 salvos of 256) | 4,000 | comparison_runs_early_stop_vs_qiskit.csv |
| Billed QPU time, one comparison run (karate + labs025 together) | 6 s (several jobs) | 4 s (a single job) | comparison_runs_early_stop_vs_qiskit.csv |
| LABS-25, logical CNOTs (Γ22 grouping vs ungrouped ladder) | 2,916 | 4,864 | HYBRIDE_REPORT.md |
| LABS-25, CZ after Qiskit opt3 routing, seeds 1/2/3 (Γ22 circuit vs ungrouped ladder) | 16,265 / 16,278 / 16,213 | 20,273 / 20,334 / 20,206 (−19.8 % on the grouped side) | HYBRIDE_REPORT.md |
| LABS-25, 2q depth after Qiskit opt3, seeds 1/2/3 (same comparison) | 8,458 / 8,776 / 8,338 | 10,591 / 10,355 / 10,107 (−18 % on the grouped side) | HYBRIDE_REPORT.md |
| LABS-12, logical CNOTs, then Qiskit opt3 CZ, seeds 1/2/3 | 298 ; 1,091 / 1,119 / 1,082 | 490 ; 1,382 / 1,402 / 1,349 (−39 % and −21 %) | HYBRIDE_REPORT.md |
| 2q gates on phantom qubit q46, ms_04_100_003 (calibrated simulation, not a submission job) | 0 | 33 | HYBRIDE_REPORT.md |

On karate, labs025 and B3_3_10, the CZ count is identical on the same logical circuit. On the same already-grouped LABS-25 circuit, the W_edge router does worse than Qiskit opt3 (21,908 CZ against about 16,250, HYBRIDE_REPORT.md). No per-shot hit rate or filter rejection rate was logged as a head-to-head gain against Qiskit.

## Collaboration and partnerships

I am looking for industrial partners, laboratories or integrators in Switzerland and France to deploy technology pilots (PoC) and software licence agreements around low-level quantum control, circuit optimisation without dead qubits, and real-time embedded execution.

## 1. Solver

LUNAR-OS Quantum Runtime v1.0 (Proprietary, closed source).

## 2. Hardware

IBM Quantum Heron r2 `ibm_marrakesh` (156 qubits), open plan. Classical side: QEMU 10.0.13 TCG emulation, 8 vCPU, 2 GB RAM (all CPU times are emulated timings, not native). Software on the host side: Python with qiskit 2.6.2, qiskit-ibm-runtime 0.52.1.

## 3. Measurement protocol

• One run = one QPU lot of 512 shots per circuit (256 per salvo in the early-stop comparison runs), then exact CPU verification of every shot, then a CPU polish (all 1- and 2-bit flips plus a tau_k / Delta descent) of the best shots.

• Circuits are placed on a healthy window of the live calibration of the day (qubits and edges flagged by IBM calibration excluded, 0 gates on dead qubits, 0 SWAP). Dead qubits that day: q26, q67, q82, q94, q130.

• QPU time = `qpu_charge_time_seconds` billed by IBM per job, queue excluded. Jobs carry several circuits (several instances), so QPU time is NOT separable per instance; the CSV divides the billed seconds of the jobs by the number of runs. IBM bills about 2 s fixed per job on the open plan, whatever the number of shots.

• CPU time = emulated time of the classical filter, start-state solver, verification and polish.

• Result per run = best objective after polishing the shots of that QPU lot. Every submitted solution file was re-checked with the official checkers of this repository (output below).

• Fewer than 5 runs were possible for three instances (karate 3, portfolio 3, B3_3_10 1) because of the 600 s open-plan QPU quota (35 s were used for the 4 instances; 372 s remain). This deviates from the recommended 5+ runs and is stated in the CSV remarks.

## 4. IBM job IDs (machine-readable: `IBM_JOB_IDS.csv`)

| Job ID | Role | Circuits | Shots/circuit | Billed QPU s | Context |
|---|---|---|---|---|---|
| `dc8odoniuias73adodg0` | LUNAR main run, lot 1 | labs025+karate+po_a010_t10_orig_b004_l1e-5 | 512 | 3 | single job (open plan) |
| `dc8ofisu51gc73d3kjrg` | LUNAR main run, lot 2 | labs025+po_a010_t10_orig_b004_l1e-5 | 512 | 2 | single job (open plan) |
| `dc8ojfniuias73adom80` | LUNAR main run, lot 3 | labs025+po_a010_t10_orig_b004_l1e-5+B3_3_10 | 512 | 3 | single job (open plan) |
| `dc8ola44hfqc73cisu5g` | LUNAR main run, labs025 repeat lots r1..r5 (5 circuits) | labs025_r1+r2+r3+r4+r5 | 512 | 3 | single job (open plan) |
| `dc8oriku51gc73d3l5og` | Comparison run 1, LUNAR arm, salvo 1 (early-stop) | karate+labs025 | 256 | 2 | separate jobs |
| `dc8ormuuqakc73dqp2c0` | Comparison run 1, LUNAR arm, salvo 2 | labs025 | 256 | 2 | separate jobs |
| `dc8oru4u51gc73d3l650` | Comparison run 1, LUNAR arm, salvo 3 | labs025 | 256 | 2 | separate jobs |
| `dc8oqu44hfqc73cit6ig` | Comparison run 1, Qiskit opt3 arm (4000 shots) | karate+labs025 | 4000 | 4 | separate jobs |
| `dc8oqmc4hfqc73cit63g` | Comparison run 1, Qiskit arm DUPLICATE submitted by an interrupted shell | karate+labs025 | 4000 | 4 | separate jobs |
| `dc8ovk7iuias73adp6dg` | Comparison run 2, Qiskit opt3 arm (4000 shots) | karate+labs025 | 4000 | 4 | Batch 4e7a51a4-477f-4077-ad09-04e84f8928e7 |
| `dc8p0reuqakc73dqp880` | Comparison run 2, LUNAR arm, salvo 1 (early-stop) | karate+labs025 | 256 | 2 | Batch 4e7a51a4-477f-4077-ad09-04e84f8928e7 |
| `dc8p0tuuqakc73dqp8bg` | Comparison run 2, LUNAR arm, salvo 2 | labs025 | 256 | 2 | Batch 4e7a51a4-477f-4077-ad09-04e84f8928e7 |
| `dc8p1044hfqc73citdf0` | Comparison run 2, LUNAR arm, salvo 3 | labs025 | 256 | 2 | Batch 4e7a51a4-477f-4077-ad09-04e84f8928e7 |

Total billed in these jobs: 35 s (main runs 11 s, comparison run 1 14 s including a 4 s duplicate that was lost, comparison run 2 10 s). Times in `IBM_JOB_IDS.csv` are UTC.

## Results

| Instance | Best objective | Official checker | Runs / feasible / successful (threshold 0) | Where the optimum came from |
|---|---|---|---|---|
| labs025 | 36 (proven optimum, `OPTIMAL`) | VALID | 8 / 8 / 1 | L5 polish of QPU shots; see honest note |
| karate | 20 (maximum stable set) | VALID | 3 / 3 / 3 | CPU polish; CPU start state was already 20 |
| po_a010_t10_orig_b004_l1e-5 | −90777 (feasible, 12.6 % above the best known −103821) | feasible, objective recomputed −90777 | 3 / 3 / 2 | CPU polish and one raw QPU shot; no QPU-specific gain |
| B3_3_10 | k = 3 | VALID | 1 / 1 / 1 | CPU alone; trivial |

`comparison_runs_early_stop_vs_qiskit.csv`: early-stop (256-shot salvos) against a Qiskit opt3 baseline (one job, 4000 shots) on karate and labs025, same day, same calibration, one run as separate jobs and one inside a Batch (the open plan refuses Sessions, error 1352). Honest reading: LUNAR used 1 024 shots against 8 000 in total (−87 %) but 6 billed QPU seconds against 4, because of the fixed cost per job. The only measured circuit-level difference is 0 gates on dead qubits (karate: 0 against 19 for Qiskit; po_a010_t10: 0 against 10 for Qiskit, from the placement comparison on the same logical circuit, not from these shot-count runs). CZ counts are equal on the same logical circuit. In the Batch run LUNAR reached E = 36 on labs025 and the Qiskit arm did not (44); in the first run neither did (both 48). This is run-to-run variation, not evidence of an advantage.

## Honest note on where the final optima come from

The final optima (labs025 E = 36, karate 20, portfolio −90777, B3_3_10 k = 3) were obtained by the **classical CPU polish step** applied to the shots, or by the CPU start state. The raw QPU shots are not near the optimum: best raw labs025 shot 96 against optimum 36, and their mean energy is worse than uniform random on labs025 (circuit covers only 26.7 % of the two-body weight and none of the three- and four-body terms). Controls at 0 s of QPU time show that the same polish on uniform random shots reaches labs025 E = 36 in 1 batch of 40, on karate 20 and on the portfolio −90777. No quantum advantage is claimed. The QPU shots on karate and the portfolio do carry a real signal better than random, but it does not change the final result. Earlier exploratory QAOA runs on ibm_marrakesh the same day (full-size LABS-25 and Market-Split ms_04_100_003 circuits; 10 jobs of 4000 shots, then 30 jobs of 256 shots) gave results indistinguishable from random sampling and no feasible Market-Split solution; they are not part of this submission and their job IDs are available from the author. Network and routing instances were not run (official models of more than 3 600 variables, beyond 156 qubits). The portfolio solver stops 12.6 % from the best known value.

## AI disclosure

Category: **assisted** (tool: Grok Bot, an AI assistant; the tool does not expose a model version).

Architecture, algorithmes et conception par l'auteur. Un assistant IA a contribué à l'implémentation de certains modules, aux tests et à la documentation. Tous les résultats proviennent des jobs IBM listés.

English translation: Architecture, algorithms and design by the author. An AI assistant contributed to the implementation of some modules, to the tests and to the documentation. All results come from the IBM jobs listed.

## Official checker output (run on the submitted solution files)

labs025:
```
LABS k=25 E(S)=36 seq=22361111121211
OPTIMAL
VALID: Solution successfully verified
```
karate:
```
Qbench Stable Set Solution Checker Version 2.0
Graph has 34 nodes, 78 edges, 1 components, stable set size = 20 is ok
VALID: Solution successfully verified
```
po_a010_t10_orig_b004_l1e-5:
```
  liquidation                  200
Objective value = -90777
Solution successfully verified
```
B3_3_10:
```
  Instance B3_3_10:     Valid decomposition with 3 permutation matrices

VALID: All 1 instances verified successfully
```

## Files

• `LUNAR-OS_results.csv`: official CSV format (columns of `misc/submission_template.csv`), one row per instance.

• `IBM_JOB_IDS.csv`: job log with billed seconds and UTC timestamps.

• `comparison_runs_early_stop_vs_qiskit.csv`: the two comparison runs.

• `NN-problem/submissions/20261203_LUNAR-OS-Quantum-Runtime_Guerin/<instance>/`: per-instance `*_summary.csv`, solution file (required by the repository format) and README, in the repository layout.

• Not included: the solver (closed source). `AI_POLICY.md` and `misc/ci/check_submission.py` were not present in the local clone used to prepare this submission, so the CI checker could not be run locally; the official per-problem checkers above were run.
