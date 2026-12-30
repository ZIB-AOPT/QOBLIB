# Graph-based search for the Steiner tree packing instances

Itamar Zernitsky, Department of Mathematics, Bar-Ilan University, and Opmed.ai

Solutions for 30 instances of class 04-steiner. All pass `04-steiner/check`. None is claimed to be optimal.

## Method

A graph-based heuristic optimization method that works directly on the routing graph of the instance and solves small subproblems exactly. Each run starts from scratch with a random seed and stops at a fixed time limit. A final improvement step (CP-SAT) uses the results of all runs together.

## Run protocol

- `# Runs` counts only the completed runs that started from scratch, each with its own random seed. Their time series are included.
- Time limit per run: 900 s for instances with at least 10,000 grid nodes (600 s in the first runs), otherwise 500 or 600 s. One thread per run.
- The runs were made from 28 to 30 December 2026 while the program was still being improved, so they come from several versions of it and use randomly drawn parameter settings.
- `# Successful Runs` counts the runs that reached the reported value (success threshold 0).
- Further runs continued from my own earlier solutions. They are not counted, and their number is given in the remarks.
- For `stp_s050_l3_t4_h0_rs24098` the reported value was found in the final improvement step. No single run from scratch reached it.
- For `stp_s100_l3_t4_h3_rs24098` the reported value was found by a run that continued from my own earlier solution. No run from scratch reached it.
- No solution of other authors was used at any point. The best values of other pending submissions were known to me; they were used to decide which instances get more computing time, not inside the search.

## Hardware and software

2 x AMD EPYC 9375F (64 cores, 128 threads), 2 TB RAM, Rocky Linux 9.9, about 100 single-threaded runs at the same time, no GPU. Search programs in C++ (g++ 11.5), final improvement step with CP-SAT of Google OR-Tools.

## Results

"Library" is the cost of the solution stored in the instance folder. "Pending" is the lowest cost in the pull requests that were open on 30 December 2026 (up to #137, without this one). The best-known table had no value for these instances on that day.

| Instance | Nets | Library | Pending | This submission | Runs | Successful runs | Median of runs |
|---|---:|---:|---:|---:|---:|---:|---:|
| stp_s040_l4_t5_h0_rs24098 | 14 | 929 | 902 | **901** | 35 | 4 | 902 |
| stp_s040_l5_t5_h0_rs24098 | 10 | 723 | 695 | **694** | 31 | 21 | 694 |
| stp_s050_l2_t5_h1_rs97531 | 12 | 1100 | 980 | **979** | 36 | 13 | 980 |
| stp_s050_l3_t4_h0_rs24098 | 14 | 1064 | 1016 | **1015** | 31 | 0 | 1016 |
| stp_s050_l4_t5_h0_rs97531 | 15 | 1124 | 1088 | **1087** | 29 | 21 | 1087 |
| stp_s060_l3_t5_h2_rs24098 | 17 | 1554 | 1472 | **1471** | 38 | 18 | 1472 |
| stp_s060_l3_t6_h2_rs24098 | 11 | 1365 | 1181 | **1179** | 35 | 31 | 1179 |
| stp_s060_l4_t3_h2_rs24098 | 30 | 2004 | 1957 | **1956** | 33 | 10 | 1959 |
| stp_s060_l4_t5_h1_rs24098 | 22 | 1874 | 1774 | **1770** | 41 | 2 | 1773 |
| stp_s060_l5_t6_h2_rs37235 | 13 | 1615 | 1403 | **1400** | 39 | 4 | 1402 |
| stp_s070_l2_t6_h1_rs37235 | 12 | 1768 | 1635 | **1631** | 36 | 2 | 1634 |
| stp_s070_l3_t5_h2_rs24098 | 15 | 1739 | 1699 | **1696** | 131 | 1 | 1698 |
| stp_s070_l4_t4_h1_rs24098 | 16 | 1586 | 1526 | **1525** | 37 | 13 | 1526 |
| stp_s070_l5_t5_h0_rs24098 | 21 | 1776 | 1728 | **1725** | 37 | 33 | 1725 |
| stp_s080_l2_t5_h0_rs24098 | 20 | 2232 | 1902 | **1898** | 35 | 6 | 1900 |
| stp_s080_l3_t5_h0_rs24098 | 14 | 1744 | 1638 | **1637** | 41 | 10 | 1638 |
| stp_s080_l3_t5_h0_rs97531 | 16 | 1797 | 1731 | **1729** | 38 | 2 | 1731 |
| stp_s090_l2_t3_h1_rs123 | 17 | 1552 | 1522 | **1521** | 34 | 1 | 1522 |
| stp_s090_l3_t5_h0_rs97531 | 15 | 1990 | 1826 | **1824** | 33 | 14 | 1825 |
| stp_s090_l3_t5_h1_rs24098 | 11 | 1835 | 1592 | **1591** | 38 | 16 | 1592 |
| stp_s090_l4_t3_h0_rs97531 | 11 | 1229 | 1210 | **1209** | 39 | 39 | 1209 |
| stp_s090_l5_t6_h0_rs37235 | 10 | 2158 | 1618 | **1616** | 37 | 4 | 1617 |
| stp_s100_l2_t4_h3_rs24098 | 21 | 2850 | 2728 | **2726** | 35 | 1 | 2729 |
| stp_s100_l3_t3_h3_rs97531 | 14 | 1393 | 1390 | **1389** | 38 | 37 | 1389 |
| stp_s100_l3_t4_h1_rs24098 | 15 | 1933 | 1919 | **1918** | 39 | 26 | 1918 |
| stp_s100_l3_t4_h3_rs24098 | 11 | 1811 | 1685 | **1684** | 51 | 0 | 1685 |
| stp_s100_l4_t3_h0_rs24098 | 14 | 1512 | 1502 | **1501** | 54 | 2 | 1502 |
| stp_s100_l4_t4_h3_rs24098 | 12 | 2095 | 2046 | **2045** | 34 | 16 | 2046 |
| stp_s100_l4_t6_h2_rs37235 | 11 | 2249 | 1990 | **1988** | 34 | 13 | 1989 |
| stp_s100_l5_t3_h2_rs24098 | 16 | 1935 | 1925 | **1924** | 37 | 20 | 1924 |

## AI disclosure

generated — I generated the solver code and the run scripts using Claude (Claude Opus 5.6, Anthropic), and I wrote the text using the same tool. The approach comes from my own research. I checked the submission and take responsibility for it.
