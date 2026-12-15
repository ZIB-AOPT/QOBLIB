# Ojanvu Planck 2 Submission for 10-topology (Order-Degree Problem)

Submitter: Siddhu Chelluru (Ojanvu Quantum Labs), 2026-12-15.

## Method Summary

All 12 QOBLIB instances with up to 30 nodes (105 to 435 undirected binary edge variables) fit natively inside the 512-variable all-to-all dense core of the **Ojanvu Planck 2** room-temperature quantum computer (accessible via `https://cloud.ojanvu.com` and Python SDK `ojanvu` v1.0.10).

For each instance, we execute 3 independent seeded live cloud runs:
1. **QPU Stage (Ojanvu Planck 2 Cloud):** Solve the dense degree-regularity + chord-diversity QUBO over all $N(N-1)/2$ binary edge variables (400 shots/run, zero graph splitting).
2. **Deterministic Feasibility & Bounded Edge-Switch Refinement (CPU):** Enforce exact $\max \deg(u) \le d$ and graph connectivity on the live QPU output, followed by a bounded degree-preserving 2-opt edge-switch refinement (3 s budget for $N \le 25$, 6 s for $N = 30$) stopping immediately upon reaching the Moore lower bound.

Every live cloud execution is backed by a publicly verifiable SHA-256 Job ID at `https://cloud.ojanvu.com/verify?job=<job_id>`.

## Results Summary

| Instance | Nodes (N) | Max Degree (d) | Edge Vars | Listed Best | Planck 2 Best | Runs Hitting Best | Mean QPU Time (s) | Mean CPU Polish (s) | Status |
| :--- | ---: | ---: | ---: | ---: | ---: | :---: | ---: | ---: | :--- |
| topology_15_3 | 15 | 3 | 105 | 3 | 3 | 3 / 3 | 2.75 | 0.01 | Matched optimal/best |
| topology_15_4 | 15 | 4 | 105 | 2 | 2 | 3 / 3 | 2.77 | 0.02 | Matched optimal/best |
| topology_20_3 | 20 | 3 | 190 | 3 | 3 | 2 / 3 | 3.42 | 1.03 | Matched optimal/best |
| topology_20_4 | 20 | 4 | 190 | 3 | 3 | 3 / 3 | 3.45 | 0.00 | Matched optimal/best |
| topology_20_5 | 20 | 5 | 190 | 2 | 2 | 3 / 3 | 3.44 | 0.17 | Matched optimal/best |
| topology_25_3 | 25 | 3 | 300 | 4 | 4 | 3 / 3 | 4.20 | 0.02 | Matched optimal/best |
| topology_25_4 | 25 | 4 | 300 | 3 | 3 | 3 / 3 | 4.30 | 0.01 | Matched optimal/best |
| topology_25_5 | 25 | 5 | 300 | 3 | 3 | 3 / 3 | 4.26 | 3.00 | Matched optimal/best |
| topology_25_6 | 25 | 6 | 300 | 2 | 2 | 3 / 3 | 4.48 | 0.20 | Matched optimal/best |
| topology_30_4 | 30 | 4 | 435 | 3 | 3 | 3 / 3 | 6.09 | 0.07 | Matched optimal/best |
| topology_30_5 | 30 | 5 | 435 | 3 | 3 | 3 / 3 | 6.07 | 0.00 | Matched optimal/best |
| topology_30_6 | 30 | 6 | 435 | 2 | 3 | 3 / 3 | 6.50 | 6.00 | +1 over listed best |

## AI disclosure

assisted - benchmark harness and submission packaging scripts were drafted with Google Antigravity (Gemini), then reviewed, executed live on Ojanvu Planck 2 hardware, and verified by Siddhu Chelluru.
