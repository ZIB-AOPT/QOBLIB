# QC001-BirkhoffCPU: Exact-Integer Spectrum Unpeeling & Subset-LNS for `03-birkhoff`

This submission provides **182 strictly improved** (`NEW_BKV`) exact integer
Minimum Birkhoff Decomposition solutions over `main` (`5538450`), reducing the total
permutation count by **5,307** matrices (**75** sparse improvements,
sum drop **-5,095**; **107** dense improvements, sum drop **-212**).

Every solution is an exact integer convex combination (`sum(weights) == scale`, all `weights > 0`,
`tolerance = 0.0`) verified by the official `03-birkhoff/check` Rust checker and
`misc/ci/check_submission.py --strict-problem-match`.

## Zero-Leakage & Independence

- Only `id`, `n`, `scale`, and `scaled_doubly_stochastic_matrix` were extracted from the instance
  JSON files into isolated plain-text solver inputs.
- Generator `weights`/`permutations` fields and all published `solutions/`/`submissions/` files
  were **never** read or used by the solver.
- No source code or build artifacts are included in this submission directory.

## Method Summary

- **Pure 64-bit exact integer arithmetic**: zero floating-point rounding or tolerance relaxation.
- **Exact bipartite matching core**: Hopcroft-Karp max-cardinality matching and shortest-augmenting-path
  Hungarian max-weight perfect matching on `G_w = {(r, c) : R[r][c] >= w}`.
- **Matrix-frequency `spectrum_unpeel` (sparse)**: infers candidate weights solely from the high-frequency
  positive values of `M` whose sum equals `scale` (including duplicate-weight recovery when `top(n-1)`
  plus a repeated frequent value equals `scale`), and peels each weight while strongly protecting unshared
  1-way cells and 2-way `pair_sum` cells of remaining weights. This recovers **`k = n` on 150/150 (100%)**
  of the open sparse instances (`n = 7..100`), dropping `B100_100_1..10` from `275–284` to `100`.
- **Multi-start + Shared-Edge Subset-LNS (dense)**: combines diverse exact-hit/collision-aware
  constructions (ZeroMax, MaxMin, FreqColl, FreqSafe, CollDense, RowSparse) with parallel OpenMP
  Subset-LNS (`r = 3..18`, shared-edge/small-weight/random subsets, bounded exact DFS for small `r`,
  and plateau diversification moves).

## Hardware

- CPU: AMD Ryzen Threadripper PRO 7985WX (64C/128T, up to 112 threads used)
- GPU: None (pure CPU)
- Software: Ubuntu 24.04 (WSL2), GCC C++17 (`-O3 -fopenmp -march=native`)

## Summary by `(n, kind)`

| `n` | Kind | `NEW_BKV` | Sum Drop |
|---:|---|---:|---:|
| 6 | dense | 10 | -18 |
| 7 | dense | 10 | -34 |
| 7 | sparse | 3 | -3 |
| 8 | dense | 10 | -30 |
| 9 | dense | 9 | -14 |
| 9 | sparse | 2 | -17 |
| 10 | dense | 8 | -12 |
| 10 | sparse | 2 | -15 |
| 11 | dense | 5 | -6 |
| 11 | sparse | 3 | -40 |
| 12 | dense | 6 | -7 |
| 12 | sparse | 2 | -54 |
| 13 | dense | 6 | -9 |
| 13 | sparse | 3 | -74 |
| 14 | dense | 5 | -9 |
| 14 | sparse | 4 | -59 |
| 15 | dense | 5 | -8 |
| 15 | sparse | 3 | -82 |
| 16 | dense | 6 | -14 |
| 16 | sparse | 5 | -132 |
| 24 | dense | 7 | -13 |
| 24 | sparse | 8 | -319 |
| 32 | dense | 7 | -11 |
| 32 | sparse | 10 | -601 |
| 48 | dense | 6 | -13 |
| 48 | sparse | 10 | -858 |
| 64 | dense | 4 | -8 |
| 64 | sparse | 10 | -1042 |
| 100 | dense | 3 | -6 |
| 100 | sparse | 10 | -1799 |

## All 182 Strictly Improved Instances

| Instance | Kind | `n` | `main` BKV | Ours | Diff | Winning Src |
|---|---|---:|---:|---:|---:|---|
| B6_36_1 | dense | 6 | 22 | **21** | -1 | lns_8768 |
| B6_36_10 | dense | 6 | 20 | **19** | -1 | w3_ilns |
| B6_36_2 | dense | 6 | 22 | **19** | -3 | lns_3552 |
| B6_36_3 | dense | 6 | 21 | **20** | -1 | lns_58816 |
| B6_36_4 | dense | 6 | 22 | **20** | -2 | lns_4192 |
| B6_36_5 | dense | 6 | 22 | **20** | -2 | lns_32992 |
| B6_36_6 | dense | 6 | 22 | **20** | -2 | lns_21696 |
| B6_36_7 | dense | 6 | 22 | **19** | -3 | lns_24928 |
| B6_36_8 | dense | 6 | 22 | **20** | -2 | lns_40864 |
| B6_36_9 | dense | 6 | 22 | **21** | -1 | lns_1024 |
| B7_49_1 | dense | 7 | 30 | **28** | -2 | lns_13792 |
| B7_49_10 | dense | 7 | 30 | **28** | -2 | lns_44288 |
| B7_49_2 | dense | 7 | 29 | **26** | -3 | lns_17376 |
| B7_49_3 | dense | 7 | 29 | **27** | -2 | lns_1248 |
| B7_49_4 | dense | 7 | 31 | **27** | -4 | lns_1120 |
| B7_49_5 | dense | 7 | 30 | **25** | -5 | lns_2304 |
| B7_49_6 | dense | 7 | 30 | **25** | -5 | lns_10656 |
| B7_49_7 | dense | 7 | 31 | **27** | -4 | coll_dense_4 |
| B7_49_8 | dense | 7 | 30 | **26** | -4 | lns_1440 |
| B7_49_9 | dense | 7 | 29 | **26** | -3 | lns_32 |
| B7_7_10 | sparse | 7 | 8 | **7** | -1 | planted_0 |
| B7_7_6 | sparse | 7 | 8 | **7** | -1 | planted_0 |
| B7_7_7 | sparse | 7 | 8 | **7** | -1 | planted_0 |
| B8_64_1 | dense | 8 | 34 | **31** | -3 | lns_192224 |
| B8_64_10 | dense | 8 | 34 | **32** | -2 | lns_16160 |
| B8_64_2 | dense | 8 | 34 | **32** | -2 | lns_3232 |
| B8_64_3 | dense | 8 | 35 | **34** | -1 | lns_18144 |
| B8_64_4 | dense | 8 | 36 | **31** | -5 | lns_8288 |
| B8_64_5 | dense | 8 | 36 | **33** | -3 | lns_16352 |
| B8_64_6 | dense | 8 | 35 | **31** | -4 | lns_135648 |
| B8_64_7 | dense | 8 | 35 | **34** | -1 | maxmin_3 |
| B8_64_8 | dense | 8 | 37 | **31** | -6 | lns_89344 |
| B8_64_9 | dense | 8 | 35 | **32** | -3 | lns_864 |
| B9_81_1 | dense | 9 | 39 | **38** | -1 | w2_lns_151328 |
| B9_81_10 | dense | 9 | 41 | **39** | -2 | lns_2880 |
| B9_81_3 | dense | 9 | 39 | **38** | -1 | w3_ilns |
| B9_81_4 | dense | 9 | 39 | **38** | -1 | w2_lns_72096 |
| B9_81_5 | dense | 9 | 39 | **38** | -1 | lns_37312 |
| B9_81_6 | dense | 9 | 40 | **37** | -3 | maxmin_3 |
| B9_81_7 | dense | 9 | 39 | **37** | -2 | lns_38720 |
| B9_81_8 | dense | 9 | 40 | **39** | -1 | w2_lns_297728 |
| B9_81_9 | dense | 9 | 40 | **38** | -2 | lns_49920 |
| B9_9_5 | sparse | 9 | 13 | **9** | -4 | planted_0 |
| B9_9_7 | sparse | 9 | 22 | **9** | -13 | planted_0 |
| B10_100_10 | dense | 10 | 53 | **52** | -1 | lns_3584 |
| B10_100_2 | dense | 10 | 53 | **50** | -3 | lns_14752 |
| B10_100_4 | dense | 10 | 52 | **51** | -1 | lns_37088 |
| B10_100_5 | dense | 10 | 53 | **52** | -1 | lns_7360 |
| B10_100_6 | dense | 10 | 54 | **52** | -2 | lns_1312 |
| B10_100_7 | dense | 10 | 53 | **51** | -2 | maxmin_3 |
| B10_100_8 | dense | 10 | 53 | **52** | -1 | lns_672 |
| B10_100_9 | dense | 10 | 53 | **52** | -1 | lns_2080 |
| B10_10_10 | sparse | 10 | 19 | **10** | -9 | spectrum_0 |
| B10_10_8 | sparse | 10 | 16 | **10** | -6 | planted_0 |
| B11_121_3 | dense | 11 | 57 | **56** | -1 | w2_lns_226912 |
| B11_121_5 | dense | 11 | 58 | **57** | -1 | w2_lns_586336 |
| B11_121_7 | dense | 11 | 56 | **55** | -1 | w2_lns_1074464 |
| B11_121_8 | dense | 11 | 57 | **56** | -1 | maxmin_3 |
| B11_121_9 | dense | 11 | 59 | **57** | -2 | lns_512 |
| B11_11_1 | sparse | 11 | 30 | **11** | -19 | planted_0 |
| B11_11_8 | sparse | 11 | 26 | **11** | -15 | planted_0 |
| B11_11_9 | sparse | 11 | 17 | **11** | -6 | spectrum_0 |
| B12_144_2 | dense | 12 | 62 | **61** | -1 | w2_lns_406240 |
| B12_144_3 | dense | 12 | 62 | **61** | -1 | w4_ilns |
| B12_144_6 | dense | 12 | 62 | **61** | -1 | maxmin_3 |
| B12_144_7 | dense | 12 | 62 | **61** | -1 | w2_lns_21664 |
| B12_144_8 | dense | 12 | 61 | **60** | -1 | w2_lns_890816 |
| B12_144_9 | dense | 12 | 64 | **62** | -2 | lns_3136 |
| B12_12_8 | sparse | 12 | 41 | **12** | -29 | spectrum_0 |
| B12_12_9 | sparse | 12 | 37 | **12** | -25 | planted_0 |
| B13_169_1 | dense | 13 | 68 | **65** | -3 | maxmin_3 |
| B13_169_10 | dense | 13 | 68 | **66** | -2 | lns_29984 |
| B13_169_3 | dense | 13 | 67 | **66** | -1 | w2_lns_53696 |
| B13_169_4 | dense | 13 | 67 | **66** | -1 | lns_320 |
| B13_169_6 | dense | 13 | 67 | **66** | -1 | lns_13568 |
| B13_169_8 | dense | 13 | 66 | **65** | -1 | lns_14912 |
| B13_13_2 | sparse | 13 | 39 | **13** | -26 | planted_0 |
| B13_13_3 | sparse | 13 | 41 | **13** | -28 | planted_0 |
| B13_13_6 | sparse | 13 | 33 | **13** | -20 | spectrum_0 |
| B14_196_1 | dense | 14 | 69 | **68** | -1 | w2_lns_516768 |
| B14_196_10 | dense | 14 | 72 | **70** | -2 | lns_27264 |
| B14_196_6 | dense | 14 | 71 | **69** | -2 | lns_1984 |
| B14_196_7 | dense | 14 | 72 | **70** | -2 | maxmin_3 |
| B14_196_8 | dense | 14 | 71 | **69** | -2 | lns_43200 |
| B14_14_10 | sparse | 14 | 45 | **14** | -31 | planted_0 |
| B14_14_2 | sparse | 14 | 16 | **14** | -2 | planted_0 |
| B14_14_6 | sparse | 14 | 16 | **14** | -2 | planted_0 |
| B14_14_9 | sparse | 14 | 38 | **14** | -24 | spectrum_0 |
| B15_225_1 | dense | 15 | 75 | **72** | -3 | maxmin_3 |
| B15_225_10 | dense | 15 | 74 | **73** | -1 | w2_lns_331360 |
| B15_225_2 | dense | 15 | 73 | **72** | -1 | maxmin_3 |
| B15_225_3 | dense | 15 | 76 | **74** | -2 | maxmin_3 |
| B15_225_9 | dense | 15 | 73 | **72** | -1 | maxmin_3 |
| B15_15_2 | sparse | 15 | 47 | **15** | -32 | spectrum_0 |
| B15_15_5 | sparse | 15 | 29 | **15** | -14 | planted_0 |
| B15_15_9 | sparse | 15 | 51 | **15** | -36 | planted_0 |
| B16_256_1 | dense | 16 | 79 | **76** | -3 | lns_28928 |
| B16_256_10 | dense | 16 | 78 | **76** | -2 | lns_34368 |
| B16_256_2 | dense | 16 | 79 | **76** | -3 | maxmin_3 |
| B16_256_6 | dense | 16 | 79 | **78** | -1 | lns_448 |
| B16_256_7 | dense | 16 | 79 | **75** | -4 | lns_58272 |
| B16_256_8 | dense | 16 | 79 | **78** | -1 | maxmin_3 |
| B16_16_1 | sparse | 16 | 18 | **16** | -2 | spectrum_0 |
| B16_16_10 | sparse | 16 | 49 | **16** | -33 | spectrum_0 |
| B16_16_4 | sparse | 16 | 50 | **16** | -34 | spectrum_0 |
| B16_16_6 | sparse | 16 | 45 | **16** | -29 | planted_0 |
| B16_16_9 | sparse | 16 | 50 | **16** | -34 | spectrum_0 |
| B24_576_1 | dense | 24 | 107 | **104** | -3 | lns_6368 |
| B24_576_3 | dense | 24 | 106 | **104** | -2 | lns_1120 |
| B24_576_4 | dense | 24 | 106 | **105** | -1 | lns_13536 |
| B24_576_5 | dense | 24 | 106 | **104** | -2 | lns_128 |
| B24_576_7 | dense | 24 | 104 | **103** | -1 | w3_ilns |
| B24_576_8 | dense | 24 | 106 | **103** | -3 | maxmin_3 |
| B24_576_9 | dense | 24 | 105 | **104** | -1 | maxmin_3 |
| B24_24_1 | sparse | 24 | 69 | **24** | -45 | spectrum_0 |
| B24_24_10 | sparse | 24 | 69 | **24** | -45 | spectrum_0 |
| B24_24_3 | sparse | 24 | 59 | **24** | -35 | spectrum_0 |
| B24_24_4 | sparse | 24 | 66 | **24** | -42 | planted_0 |
| B24_24_6 | sparse | 24 | 69 | **24** | -45 | spectrum_0 |
| B24_24_7 | sparse | 24 | 62 | **24** | -38 | spectrum_0 |
| B24_24_8 | sparse | 24 | 60 | **24** | -36 | spectrum_0 |
| B24_24_9 | sparse | 24 | 57 | **24** | -33 | spectrum_0 |
| B32_1024_1 | dense | 32 | 163 | **159** | -4 | lns_672 |
| B32_1024_10 | dense | 32 | 160 | **158** | -2 | maxmin_3 |
| B32_1024_2 | dense | 32 | 159 | **158** | -1 | lns_20160 |
| B32_1024_4 | dense | 32 | 160 | **159** | -1 | lns_199136 |
| B32_1024_7 | dense | 32 | 160 | **159** | -1 | maxmin_3 |
| B32_1024_8 | dense | 32 | 158 | **157** | -1 | lns_11584 |
| B32_1024_9 | dense | 32 | 158 | **157** | -1 | lns_5568 |
| B32_32_1 | sparse | 32 | 101 | **32** | -69 | spectrum_0 |
| B32_32_10 | sparse | 32 | 80 | **32** | -48 | spectrum_0 |
| B32_32_2 | sparse | 32 | 99 | **32** | -67 | spectrum_0 |
| B32_32_3 | sparse | 32 | 101 | **32** | -69 | spectrum_0 |
| B32_32_4 | sparse | 32 | 93 | **32** | -61 | spectrum_0 |
| B32_32_5 | sparse | 32 | 102 | **32** | -70 | spectrum_0 |
| B32_32_6 | sparse | 32 | 84 | **32** | -52 | spectrum_0 |
| B32_32_7 | sparse | 32 | 92 | **32** | -60 | spectrum_0 |
| B32_32_8 | sparse | 32 | 67 | **32** | -35 | spectrum_0 |
| B32_32_9 | sparse | 32 | 102 | **32** | -70 | spectrum_0 |
| B48_2304_1 | dense | 48 | 211 | **209** | -2 | maxmin_3 |
| B48_2304_10 | dense | 48 | 211 | **208** | -3 | lns_8800 |
| B48_2304_2 | dense | 48 | 213 | **208** | -5 | maxmin_3 |
| B48_2304_5 | dense | 48 | 211 | **210** | -1 | maxmin_3 |
| B48_2304_8 | dense | 48 | 211 | **210** | -1 | lns_4320 |
| B48_2304_9 | dense | 48 | 210 | **209** | -1 | maxmin_3 |
| B48_48_1 | sparse | 48 | 136 | **48** | -88 | spectrum_0 |
| B48_48_10 | sparse | 48 | 141 | **48** | -93 | spectrum_0 |
| B48_48_2 | sparse | 48 | 123 | **48** | -75 | spectrum_0 |
| B48_48_3 | sparse | 48 | 134 | **48** | -86 | spectrum_0 |
| B48_48_4 | sparse | 48 | 132 | **48** | -84 | spectrum_0 |
| B48_48_5 | sparse | 48 | 138 | **48** | -90 | spectrum_0 |
| B48_48_6 | sparse | 48 | 135 | **48** | -87 | spectrum_0 |
| B48_48_7 | sparse | 48 | 138 | **48** | -90 | spectrum_0 |
| B48_48_8 | sparse | 48 | 128 | **48** | -80 | spectrum_0 |
| B48_48_9 | sparse | 48 | 133 | **48** | -85 | spectrum_0 |
| B64_4096_3 | dense | 64 | 252 | **251** | -1 | w3_ilns |
| B64_4096_5 | dense | 64 | 260 | **257** | -3 | maxmin_3 |
| B64_4096_7 | dense | 64 | 257 | **255** | -2 | maxmin_3 |
| B64_4096_8 | dense | 64 | 258 | **256** | -2 | lns_154624 |
| B64_64_1 | sparse | 64 | 169 | **64** | -105 | spectrum_0 |
| B64_64_10 | sparse | 64 | 168 | **64** | -104 | spectrum_0 |
| B64_64_2 | sparse | 64 | 170 | **64** | -106 | spectrum_0 |
| B64_64_3 | sparse | 64 | 173 | **64** | -109 | spectrum_0 |
| B64_64_4 | sparse | 64 | 166 | **64** | -102 | spectrum_dup_64 |
| B64_64_5 | sparse | 64 | 171 | **64** | -107 | spectrum_0 |
| B64_64_6 | sparse | 64 | 169 | **64** | -105 | spectrum_0 |
| B64_64_7 | sparse | 64 | 163 | **64** | -99 | spectrum_0 |
| B64_64_8 | sparse | 64 | 167 | **64** | -103 | spectrum_0 |
| B64_64_9 | sparse | 64 | 166 | **64** | -102 | spectrum_0 |
| B100_10000_3 | dense | 100 | 425 | **423** | -2 | maxmin_3 |
| B100_10000_4 | dense | 100 | 424 | **421** | -3 | maxmin_3 |
| B100_10000_5 | dense | 100 | 423 | **422** | -1 | w3_ilns |
| B100_100_1 | sparse | 100 | 283 | **100** | -183 | spectrum_0 |
| B100_100_10 | sparse | 100 | 276 | **100** | -176 | spectrum_0 |
| B100_100_2 | sparse | 100 | 279 | **100** | -179 | spectrum_0 |
| B100_100_3 | sparse | 100 | 284 | **100** | -184 | spectrum_0 |
| B100_100_4 | sparse | 100 | 281 | **100** | -181 | spectrum_27_s1 |
| B100_100_5 | sparse | 100 | 275 | **100** | -175 | spectrum_0 |
| B100_100_6 | sparse | 100 | 282 | **100** | -182 | spectrum_1 |
| B100_100_7 | sparse | 100 | 282 | **100** | -182 | spectrum_4 |
| B100_100_8 | sparse | 100 | 275 | **100** | -175 | spectrum_0 |
| B100_100_9 | sparse | 100 | 282 | **100** | -182 | spectrum_0 |

## AI Disclosure

AI Disclosure: assisted

An AI coding assistant helped write C++17/OpenMP solver boilerplate, scheduling/packaging
scripts, and documentation. All solver algorithms are purely classical combinatorial optimization
(zero LLM calls inside the solver). Every solution was generated independently and verified
by the official `03-birkhoff/check` Rust checker and `misc/ci/check_submission.py`.
