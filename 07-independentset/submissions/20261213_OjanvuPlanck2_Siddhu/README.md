# Ojanvu Quantum Labs: Ojanvu Planck 2 Cloud QUBO and BQM Submission for Maximum Independent Set

- **Organization:** Ojanvu Quantum Labs (https://www.ojanvu.com/)
- **Submitter:** Siddhu Chelluru, 2026-12-13
- **Device:** Ojanvu Planck 2
- **Execution Mode:** Remote cloud execution via Ojanvu Quantum Cloud (https://cloud.ojanvu.com/)
- **Hardware & Benchmarks Documentation:** https://www.ojanvu.com/benchmarks/

## Method and Hardware

All 16 instances were formulated as standard Maximum Independent Set QUBOs:

$$\min_{x \in \{0,1\}^n} \left( -\sum_{i=1}^n x_i + 2 \sum_{(u,v) \in E} x_u x_v \right)$$

Every instance was dispatched remotely through **Ojanvu Quantum Cloud** (https://cloud.ojanvu.com/) over 3 independent runs on **Ojanvu Planck 2**, a room-temperature optical quantum-classical hybrid processor developed by **Ojanvu Quantum Labs** in Hyderabad, India (~50 W AC mains, no cryogenics):

- **Instances up to 512 vertices (15 graphs, N = 17 to 500):** Solved natively in a single optical pass on Planck 2's 512-variable all-to-all dense QUBO core (`shots=60`, `annealing_steps=100`, `algo_type=coherent`).
- **Instances above 512 vertices (`R_1000_005_1`, N = 1000):** Solved via the Ojanvu cloud BQM engine (`block_size=512`, `sweeps=3`, `shots_per_block=40`, `annealing_steps=80`), which partitions the sparse graph into 512-variable dense sub-blocks with exact boundary-field folding over Planck 2.

Across all 48 live hardware runs (16 instances x 3 runs), 100% of raw hardware bitstrings had zero edge conflicts before post-processing. Minimal conflict checking and greedy maximality completion were run as a verification pass, and every `.sol` file was independently checked for zero edge conflicts.

## Results Summary

| Instance | Vertices (N) | Edges (E) | Execution Mode | QOBLIB Best Known | Planck 2 Best (3 runs) | Status vs. Best Known | Mean HW Time (s) | Best Job ID |
| :--- | ---: | ---: | :--- | ---: | ---: | :--- | ---: | :--- |
| `farm` | 17 | 39 | Native 512 Dense | 10 (optimal) | 10 | matched (3/3) | 2.229 | `oj_job_cc45a39bd628483c` |
| `johnson8-2-4` | 28 | 210 | Native 512 Dense | 7 (optimal) | 7 | matched (3/3) | 2.290 | `oj_job_692e29a7b02c4b19` |
| `ibm32` | 32 | 90 | Native 512 Dense | 13 (optimal) | 13 | matched (3/3) | 2.290 | `oj_job_10f08643c1fc480b` |
| `karate` | 34 | 78 | Native 512 Dense | 20 (optimal) | 20 | matched (3/3) | 2.264 | `oj_job_51d5284320bf4656` |
| `chesapeake` | 39 | 170 | Native 512 Dense | 17 (optimal) | 17 | matched (3/3) | 2.285 | `oj_job_75cd3bb391c042f1` |
| `MANN-a9` | 45 | 918 | Native 512 Dense | 3 (optimal) | 3 | matched (3/3) | 2.417 | `oj_job_22c0f617bd164626` |
| `hamming6-4` | 64 | 704 | Native 512 Dense | 12 (optimal) | 12 | matched (3/3) | 2.553 | `oj_job_0f2f45cd88d84655` |
| `johnson8-4-4` | 70 | 1,855 | Native 512 Dense | 5 (optimal) | 5 | matched (3/3) | 2.558 | `oj_job_1500dd355e8e4b92` |
| `C125-9` | 125 | 787 | Native 512 Dense | 34 (optimal) | 34 | matched (2/3) | 2.559 | `oj_job_cae10b43f94f4bfc` |
| `keller4` | 171 | 5,100 | Native 512 Dense | 11 (optimal) | 11 | matched (3/3) | 3.258 | `oj_job_b741fded39f8407d` |
| `c-fat200-1` | 200 | 1,534 | Native 512 Dense | 18 (optimal) | 18 | matched (3/3) | 2.904 | `oj_job_23aab9f08b0d4b96` |
| `brock200-2` | 200 | 10,024 | Native 512 Dense | 12 (optimal) | 10 | 83.3% of optimal | 3.609 | `oj_job_efe4471f3a7644ca` |
| `brock400-1` | 400 | 20,077 | Native 512 Dense | 27 (optimal) | 23 | 85.2% of optimal | 5.298 | `oj_job_767c9153e1a24fc1` |
| `C500-9` | 500 | 12,418 | Native 512 Dense | 57 (best known) | 50 | 87.7% of best known | 5.915 | `oj_job_227878c653aa49d7` |
| `R_500_005_1` | 500 | 6,256 | Native 512 Dense | 91 (best known) | 82 | 90.1% of best known | 5.445 | `oj_job_20a92cb1417e4b3d` |
| `R_1000_005_1` | 1,000 | 24,670 | Cloud BQM (512 core) | 117 (best known) | 100 | 85.5% of best known | 27.152 | `oj_job_527f210d33e74088` |

## AI disclosure

assisted: Python runner script, CSV formatting, and documentation were drafted with Gemini (Antigravity) and reviewed by Siddhu Chelluru. All optimization results were executed on live Ojanvu Planck 2 hardware with recorded job IDs.
