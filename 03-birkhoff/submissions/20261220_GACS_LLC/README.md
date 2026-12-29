# QOBLIB `03-birkhoff` Submission — G.A.C.S LLC

- **Submitter:** Brennan P. Giles
- **Affiliation:** `G.A.C.S LLC`
- **System:** `G.A.C.S - proprietary, patent-pending system (closed-source engine, G.A.C.S LLC; pure desktop CPU, zero GPU/QPU)`
- **Hardware:** Intel Core i7-12700KF (`12C/20T`, `32 GB` RAM, Windows 11 x64, Pure CPU; `GPU = 0`, `QPU = 0`, `# Runs = 1`)
- **Summary:** `200` verified Birkhoff decomposition solutions improving published QOBLIB best-known permutation counts across sparse and dense instances (`N = 6..100`), including `10/10` exact `k = N` decompositions on `B32_32`, `B48_48`, `B64_64`, and `B100_100` plus dense improvements through `B100_10000_1..3`.
- **Verification:** `200 / 200 PASS` (`EXIT_CODE=0`) via `03-birkhoff/check` (`check_birkhoff`) and `misc/ci/check_submission.py --strict-problem-match`.

## AI disclosure

`assisted` — benchmark harness glue, submission staging scripts, and summary metadata text prepared with Google Antigravity (Gemini), reviewed and verified by Brennan P. Giles (`G.A.C.S LLC`) against official QOBLIB verifiers (`EXIT_CODE=0`). No LLM or generative AI model executes inside the `G.A.C.S` optimization engine.
