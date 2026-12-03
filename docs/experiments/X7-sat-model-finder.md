# X7: a SAT-backed model finder removes the brute-force cap

## Hypothesis

Replacing the brute-force search step of `canon_audit::countermodel` with a SAT-backed search (ground the formulas over the finite domain into propositional logic: one SAT variable per table entry of each predicate/relation parameter, one-hot encoding for individual constants of a sort, `bool` parameters as variables, Tseitin encoding of the connectives and unrolled quantifiers, varisat as solver) finds the countermodels that brute force missed in X1 and keeps the X1 target population under 1 s. The solver stays untrusted: its model is decoded into the same `Val` assignment and certified by the kernel exactly as before.

## Prediction (written before any run of the new search)

Same inputs as X1 (`crates/audit/examples/x1_scaling.rs`, same generator, same seed, `max_domain = 4`). The only code change is `crates/audit/src/lib.rs` (search step); the benchmark's random-case skip rule (which estimated brute-force cost) is removed, so all 80 random cases run. Predictions:

1. **Coverage.** All 12 designed arguments that X1 missed (population: invalid, minimal size at most 3, `u+r <= 4`, `np <= 5`; `r >= 2`, or `r=1, u=3`) return a kernel-certified countermodel. Threshold: 12/12. **Refuted if any is missed.**
2. **Time on the X1 target population.** All 80 population cases (the cases X1 answered, plus the 12 newly found, 92 in total if prediction 1 holds) take under 1 s in a release build, and the one X1 failure (`k=3, u=2, r=1, qd=3`, 1157 ms) drops under 600 ms. **Refuted if any population case takes 1 s or more.**
3. **Search is no longer the cost center.** Kernel certification dominates: `total - cert` (SAT grounding + solving + setup) is under 50 ms in at least 90% of the designed cases of the grid that return a model, including the former `capped@3` and `capped@4` ones. **Refuted if fewer than 90% meet it.**
4. **Cap gone for the grid.** No designed case (`k` 1..4, `nr` 0..3, `nu` 0..5, `nu+nr <= 5`) returns `NoModel`: all 104 of them with a designed minimal model of at most 4 elements are found at exactly their designed size `k`. **Refuted if any returns `NoModel` or a size different from `k`.** Slowest designed case I expect is `k=4, u=5, qd=3` (certification only, about 1 to 2 s, as it was for `k=4, u=3`).
5. **Soundness of exhaustion.** For every random case that X1 measured without hitting the cap, the new search returns the same outcome class (model at the same size, or no model up to 4). Threshold: 0 disagreements. (Validity of the argument is decided by UNSAT at each size; a bug in grounding would show as a disagreement or a certification failure.)
6. **Random valid arguments.** Without symmetry breaking, UNSAT proofs at size 4 with two relations may be slow. I expect at most 10% of the 80 random cases to exceed 1 s, and none to exceed 10 s. **Refuted if more than 10% exceed 1 s.**

Design decision to be justified in the verdict: brute force is removed rather than kept for tiny problems, if the SAT path is not measurably slower on the size-1 and size-2 cases (prediction: the difference is under 1 ms, hidden by certification at 1.7 ms or more).

## Method

* Grounding (untrusted, `crates/audit/src/lib.rs`): each parameter of a type that X1 supported becomes a symbolic value (`Sym`): `bool` is one literal, an individual is a one-hot vector of `n` literals with an exactly-one constraint, a predicate/relation is a nested table of fresh literals. The formulas (after definition expansion, as before) are evaluated symbolically; lambdas and quantifiers are unrolled over the domain; application to a symbolic index is a multiplexer over the table; equality of individuals is `OR_i(a_i AND b_i)`. Gates are Tseitin-encoded with constant folding. Premises are asserted true, the conclusion false.
* Limit: grounding stops at `MAX_ASSIGNMENTS = 2^22` variables per domain size and the outcome reports it as `capped_at` (the name of the constant is historical). Solver effort is not limited (varisat 0.2 has no budget API); this is stated in the docs.
* Certification: unchanged. The kernel proves every premise instance and the negated conclusion by `Logic::eval`.
* Benchmark: the X1 program, with the random-case skip removed and the cap detection taken from `Outcome::NoModel::capped_at`. Command:

```
CARGO_TARGET_DIR=target/x7 cargo run --release -p canon-audit --example x1_scaling
```

Machine as in X1 (AMD Ryzen AI 7 PRO 350, search is single-threaded).

## Results

Raw output (`CARGO_TARGET_DIR=target/x7`, release, nothing else running; wall time 159.6 s for 213 measured cases, against 76.7 s for 176 in X1; the X1 table is in `X1-countermodel-scaling.md`). Columns as in X1; `capped@n` now means the grounding exceeded `MAX_ASSIGNMENTS` ground variables at size `n` (none occurred); `log2asg` is the X1 brute-force assignment-space estimate, kept only to compare with X1.

```
MAX_ASSIGNMENTS (ground variables) = 2^22 ; max_domain = 4
(k* = designed minimal size; u/r/c = unary preds/relations/constants; qd = quantifier depth; np = premises; times best-of-3 when <200ms)
family   k*  u  r  c qd np | outcome   log2asg |   total_ms  lower_ms   cert_ms   rest_ms
designed  1  1  0  1  1  2 | model@1       1.0 |      1.868     0.000     1.730     0.138
designed  1  1  0  1  3  2 | model@1       1.0 |      2.221     0.000     2.058     0.163
designed  1  2  0  1  1  3 | model@1       2.0 |      2.970     0.000     2.788     0.182
designed  1  2  0  1  3  3 | model@1       2.0 |      3.668     0.000     3.454     0.214
designed  1  3  0  1  1  4 | model@1       3.0 |      4.089     0.000     3.814     0.276
designed  1  3  0  1  3  4 | model@1       3.0 |      5.113     0.000     4.793     0.320
designed  1  4  0  1  1  5 | model@1       4.0 |      5.175     0.000     4.883     0.292
designed  1  4  0  1  3  5 | model@1       4.0 |      6.551     0.000     6.175     0.376
designed  1  5  0  1  1  6 | model@1       5.0 |      6.294     0.000     5.892     0.402
designed  1  5  0  1  3  6 | model@1       5.0 |      8.016     0.000     7.523     0.493
designed  1  1  1  1  1  3 | model@1       2.0 |      3.366     0.000     3.116     0.250
designed  1  1  1  1  3  3 | model@1       2.0 |      4.125     0.000     3.850     0.275
designed  1  2  1  1  1  4 | model@1       3.0 |      4.480     0.000     4.176     0.304
designed  1  2  1  1  3  4 | model@1       3.0 |      5.572     0.000     5.294     0.278
designed  1  3  1  1  1  5 | model@1       4.0 |      5.565     0.000     5.207     0.357
designed  1  3  1  1  3  5 | model@1       4.0 |      6.982     0.000     6.545     0.437
designed  1  4  1  1  1  6 | model@1       5.0 |      6.656     0.000     6.242     0.414
designed  1  4  1  1  3  6 | model@1       5.0 |      8.407     0.000     7.907     0.499
designed  1  1  2  1  1  4 | model@1       3.0 |      4.820     0.000     4.476     0.343
designed  1  1  2  1  3  4 | model@1       3.0 |      5.980     0.000     5.596     0.384
designed  1  2  2  1  1  5 | model@1       4.0 |      5.939     0.000     5.545     0.394
designed  1  2  2  1  3  5 | model@1       4.0 |      7.422     0.000     6.975     0.447
designed  1  3  2  1  1  6 | model@1       5.0 |      7.050     0.000     6.567     0.482
designed  1  3  2  1  3  6 | model@1       5.0 |      8.885     0.000     8.345     0.540
designed  1  1  3  1  1  5 | model@1       4.0 |      6.321     0.000     5.858     0.463
designed  1  1  3  1  3  5 | model@1       4.0 |      7.868     0.000     7.352     0.516
designed  1  2  3  1  1  6 | model@1       5.0 |      7.420     0.000     6.911     0.509
designed  1  2  3  1  3  6 | model@1       5.0 |      9.320     0.000     8.763     0.557
designed  2  0  0  2  1  1 | model@2       2.0 |      2.506     0.035     2.352     0.155
designed  2  1  0  2  1  2 | model@2       4.0 |      8.167     0.051     7.844     0.323
designed  2  1  0  2  3  2 | model@2       4.0 |     28.943     0.083    28.464     0.478
designed  2  2  0  2  1  3 | model@2       6.0 |     13.737     0.064    13.335     0.401
designed  2  2  0  2  3  3 | model@2       6.0 |     55.994     0.097    55.334     0.660
designed  2  3  0  2  1  4 | model@2       8.0 |     19.441     0.075    18.903     0.538
designed  2  3  0  2  3  4 | model@2       8.0 |     82.808     0.138    81.392     1.416
designed  2  4  0  2  1  5 | model@2      10.0 |     25.009     0.088    24.276     0.733
designed  2  4  0  2  3  5 | model@2      10.0 |    108.835     0.182   108.202     0.634
designed  2  5  0  2  1  6 | model@2      12.0 |     31.225     0.145    30.086     1.139
designed  2  5  0  2  3  6 | model@2      12.0 |    137.464     0.197   133.789     3.675
designed  2  0  1  2  1  2 | model@2       6.0 |      9.934     0.053     9.543     0.391
designed  2  0  1  2  3  2 | model@2       6.0 |     36.701     0.069    36.110     0.591
designed  2  1  1  2  1  3 | model@2       8.0 |     15.427     0.065    14.966     0.460
designed  2  1  1  2  3  3 | model@2       8.0 |     63.624     0.107    62.637     0.986
designed  2  2  1  2  1  4 | model@2      10.0 |     21.115     0.078    20.556     0.559
designed  2  2  1  2  3  4 | model@2      10.0 |     90.050     0.148    88.523     1.526
designed  2  3  1  2  1  5 | model@2      12.0 |     27.125     0.130    26.169     0.956
designed  2  3  1  2  3  5 | model@2      12.0 |    118.557     0.180   114.950     3.607
designed  2  4  1  2  1  6 | model@2      14.0 |     32.088     0.138    31.254     0.834
designed  2  4  1  2  3  6 | model@2      14.0 |    142.768     0.211   141.806     0.962
designed  2  0  2  2  1  3 | model@2      10.0 |     17.271     0.108    16.727     0.544
designed  2  0  2  2  3  3 | model@2      10.0 |     71.989     0.136    71.547     0.442
designed  2  1  2  2  1  4 | model@2      12.0 |     22.827     0.100    22.255     0.572
designed  2  1  2  2  3  4 | model@2      12.0 |     98.916     0.163    96.975     1.941
designed  2  2  2  2  1  5 | model@2      14.0 |     28.576     0.112    27.696     0.879
designed  2  2  2  2  3  5 | model@2      14.0 |    127.033     0.198   123.268     3.765
designed  2  3  2  2  1  6 | model@2      16.0 |     34.275     0.150    33.283     0.992
designed  2  3  2  2  3  6 | model@2      16.0 |    156.557     0.233   155.768     0.789
designed  2  0  3  2  1  4 | model@2      14.0 |     24.414     0.121    23.770     0.644
designed  2  0  3  2  3  4 | model@2      14.0 |    105.858     0.164   103.974     1.884
designed  2  1  3  2  1  5 | model@2      16.0 |     30.171     0.145    31.851    -1.681
designed  2  1  3  2  3  5 | model@2      16.0 |    133.284     0.187   129.788     3.496
designed  2  2  3  2  1  6 | model@2      18.0 |     35.653     0.153    35.504     0.150
designed  2  2  3  2  3  6 | model@2      18.0 |    157.457     0.215   156.613     0.844
designed  3  0  0  3  1  1 | model@3       4.8 |      8.352     0.167     7.872     0.480
designed  3  1  0  3  1  2 | model@3       7.8 |     20.451     0.253    19.889     0.562
designed  3  1  0  3  3  2 | model@3       7.8 |    125.768     0.294   123.514     2.253
designed  3  2  0  3  1  3 | model@3      10.8 |     31.186     0.424    33.708    -2.522
designed  3  2  0  3  3  3 | model@3      10.8 |    274.976     0.378   236.780    38.196
designed  3  3  0  3  1  4 | model@3      13.8 |     42.740     0.315    41.778     0.962
designed  3  3  0  3  3  4 | model@3      13.8 |    360.096     0.421   358.490     1.606
designed  3  4  0  3  1  5 | model@3      16.8 |     53.565     0.345    53.036     0.529
designed  3  4  0  3  3  5 | model@3      16.8 |    495.443     0.486   475.948    19.495
designed  3  5  0  3  1  6 | model@3      19.8 |     66.235     0.378    64.886     1.350
designed  3  5  0  3  3  6 | model@3      19.8 |    587.828     0.598   582.036     5.793
designed  3  0  1  3  1  2 | model@3      13.8 |     23.974     0.268    23.365     0.609
designed  3  0  1  3  3  2 | model@3      13.8 |    155.270     0.300   156.368    -1.098
designed  3  1  1  3  1  3 | model@3      16.8 |     35.083     0.312    33.492     1.591
designed  3  1  1  3  3  3 | model@3      16.8 |    269.781     0.371   266.683     3.098
designed  3  2  1  3  1  4 | model@3      19.8 |     46.064     0.349    44.298     1.766
designed  3  2  1  3  3  4 | model@3      19.8 |    384.373     0.437   382.791     1.582
designed  3  3  1  3  1  5 | model@3      22.8 |     57.075     0.339    55.771     1.304
designed  3  3  1  3  3  5 | model@3      22.8 |    506.606     0.497   495.091    11.515
designed  3  4  1  3  1  6 | model@3      25.8 |     69.535     0.387    68.439     1.097
designed  3  4  1  3  3  6 | model@3      25.8 |    613.706     0.578   612.239     1.467
designed  3  0  2  3  1  3 | model@3      22.8 |     38.188     0.317    37.317     0.871
designed  3  0  2  3  3  3 | model@3      22.8 |    323.280     0.378   295.405    27.875
designed  3  1  2  3  1  4 | model@3      25.8 |     49.139     0.299    47.931     1.208
designed  3  1  2  3  3  4 | model@3      25.8 |    417.119     0.440   413.639     3.480
designed  3  2  2  3  1  5 | model@3      28.8 |     60.764     0.349    58.904     1.860
designed  3  2  2  3  3  5 | model@3      28.8 |    533.249     0.500   528.967     4.282
designed  3  3  2  3  1  6 | model@3      31.8 |     72.329     0.378    70.682     1.647
designed  3  3  2  3  3  6 | model@3      31.8 |    649.818     0.610   661.575   -11.756
designed  3  0  3  3  1  4 | model@3      31.8 |     54.033     0.331    51.425     2.608
designed  3  0  3  3  3  4 | model@3      31.8 |    448.720     0.451   456.815    -8.095
designed  3  1  3  3  1  5 | model@3      34.8 |     65.254     0.366    64.107     1.147
designed  3  1  3  3  3  5 | model@3      34.8 |    604.481     0.506   569.497    34.984
designed  3  2  3  3  1  6 | model@3      37.8 |     77.023     0.393    75.202     1.821
designed  3  2  3  3  3  6 | model@3      37.8 |    692.492     0.590   677.881    14.611
designed  4  0  0  4  1  1 | model@4       8.0 |     19.112     0.642    17.542     1.570
designed  4  1  0  4  1  2 | model@4      12.0 |     38.588     0.639    36.487     2.101
designed  4  1  0  4  3  2 | model@4      12.0 |    347.457     0.695   347.402     0.056
designed  4  2  0  4  1  3 | model@4      16.0 |     56.414     0.660    54.588     1.826
designed  4  2  0  4  3  3 | model@4      16.0 |    669.281     0.825   663.084     6.197
designed  4  3  0  4  1  4 | model@4      20.0 |     74.681     0.695    72.296     2.385
designed  4  3  0  4  3  4 | model@4      20.0 |    979.227     0.970   979.803    -0.575
designed  4  4  0  4  1  5 | model@4      24.0 |     94.145     0.778    90.558     3.587
designed  4  4  0  4  3  5 | model@4      24.0 |   1331.644     1.195  1310.249    21.395
designed  4  5  0  4  1  6 | model@4      28.0 |    109.613     0.785   107.740     1.873
designed  4  5  0  4  3  6 | model@4      28.0 |   1621.800     1.165  1621.875    -0.075
designed  4  0  1  4  1  2 | model@4      24.0 |     42.506     0.609    40.954     1.552
designed  4  0  1  4  3  2 | model@4      24.0 |    426.731     0.719   428.856    -2.126
designed  4  1  1  4  1  3 | model@4      28.0 |     60.433     0.676    59.200     1.233
designed  4  1  1  4  3  3 | model@4      28.0 |    782.265     0.827   733.516    48.749
designed  4  2  1  4  1  4 | model@4      32.0 |     78.083     0.702    76.137     1.946
designed  4  2  1  4  3  4 | model@4      32.0 |   1298.169     3.320  1918.713  -620.544
designed  4  3  1  4  1  5 | model@4      36.0 |    258.119     1.202   155.002   103.117
designed  4  3  1  4  3  5 | model@4      36.0 |   3732.291     1.106  1623.532  2108.759
designed  4  4  1  4  1  6 | model@4      40.0 |    121.014     1.187   118.571     2.443
designed  4  4  1  4  3  6 | model@4      40.0 |   1989.386     1.192  1709.231   280.155
designed  4  0  2  4  1  3 | model@4      40.0 |     65.318     0.658    63.209     2.108
designed  4  0  2  4  3  3 | model@4      40.0 |    824.469     0.959   835.421   -10.952
designed  4  1  2  4  1  4 | model@4      44.0 |     85.892     0.757    81.297     4.596
designed  4  1  2  4  3  4 | model@4      44.0 |   1135.647     0.959  1127.174     8.473
designed  4  2  2  4  1  5 | model@4      48.0 |    101.940     0.776   101.075     0.865
designed  4  2  2  4  3  5 | model@4      48.0 |   1474.164     1.110  1449.144    25.020
designed  4  3  2  4  1  6 | model@4      52.0 |    119.663     0.815   116.754     2.909
designed  4  3  2  4  3  6 | model@4      52.0 |   1810.176     1.201  1782.429    27.748
designed  4  0  3  4  1  4 | model@4      56.0 |     88.237     0.708    86.334     1.903
designed  4  0  3  4  3  4 | model@4      56.0 |   1209.936     0.985  1215.726    -5.790
designed  4  1  3  4  1  5 | model@4      60.0 |    106.705     0.750   104.195     2.509
designed  4  1  3  4  3  5 | model@4      60.0 |   1549.662     1.104  1548.240     1.421
designed  4  2  3  4  1  6 | model@4      64.0 |    124.113     0.810   121.359     2.753
designed  4  2  3  4  3  6 | model@4      64.0 |   1871.622     1.240  1860.460    11.162
random    0  1  0  0  1  2 | model@1       1.0 |      7.886     0.000     7.470     0.416
random    0  2  2  0  2  4 | model@1       4.0 |     13.955     0.000    13.224     0.731
random    0  3  1  1  2  5 | model@1       4.0 |     17.103     0.000    16.430     0.673
random    0  1  1  1  3  2 | none<=4      22.0 |      0.394     0.000     0.000         -
random    0  1  1  0  3  4 | none<=4      20.0 |      2.053     0.000     0.000         -
random    0  3  1  1  3  3 | model@2       7.0 |     93.807     0.192    91.727     2.079
random    0  1  2  0  1  3 | none<=4      20.0 |      0.396     0.000     0.000         -
random    0  1  2  1  1  2 | none<=4      38.0 |      0.820     0.000     0.000         -
random    0  3  0  0  1  4 | none<=4      12.0 |      0.841     0.000     0.000         -
random    0  1  0  2  3  2 | model@1       1.0 |     13.352     0.000    12.840     0.513
random    0  2  1  1  1  5 | model@1       3.0 |     13.218     0.000    12.368     0.850
random    0  1  0  0  1  3 | none<=4       4.0 |      0.408     0.000     0.000         -
random    0  1  0  0  2  4 | none<=4       4.0 |      0.918     0.000     0.000         -
random    0  3  0  1  2  2 | model@1       2.0 |      6.815     0.000     6.535     0.280
random    0  3  1  2  3  2 | model@1       3.0 |     17.694     0.000    16.853     0.841
random    0  3  1  0  2  3 | none<=4      28.0 |      1.208     0.000     0.000         -
random    0  2  1  1  3  5 | none<=4      26.0 |      3.640     0.000     0.000         -
random    0  2  1  1  3  2 | model@2       5.0 |     53.434     0.171    52.155     1.279
random    0  1  0  0  1  3 | none<=4       4.0 |      0.745     0.000     0.000         -
random    0  1  1  2  2  3 | model@2       8.0 |     52.202     0.258    50.586     1.616
random    0  1  2  2  2  5 | none<=4      24.0 |      2.240     0.000     0.000         -
random    0  2  0  0  3  3 | none<=4       4.0 |      0.928     0.000     0.000         -
random    0  3  0  2  2  2 | none<=4      16.0 |      0.903     0.000     0.000         -
random    0  3  1  0  3  5 | none<=4      28.0 |      1.831     0.000     0.000         -
random    0  1  2  1  1  5 | none<=4      38.0 |      1.244     0.000     0.000         -
random    0  3  1  2  1  4 | none<=4      32.0 |      1.889     0.000     0.000         -
random    0  2  2  2  3  2 | model@2      14.0 |    178.538     0.300   173.713     4.826
random    0  1  2  1  3  4 | none<=4      22.0 |      4.525     0.000     0.000         -
random    0  1  1  1  2  2 | none<=4      18.0 |      0.698     0.000     0.000         -
random    0  3  1  0  1  5 | none<=4      24.0 |      0.926     0.000     0.000         -
random    0  3  1  1  3  3 | none<=4      30.0 |      6.041     0.000     0.000         -
random    0  2  2  0  3  3 | none<=4      20.0 |      1.219     0.000     0.000         -
random    0  1  0  1  3  4 | none<=4       6.0 |      1.805     0.000     0.000         -
random    0  2  2  2  1  4 | model@2      14.0 |     68.765     0.303    66.021     2.745
random    0  2  0  1  1  3 | model@2       5.0 |     42.861     0.222    41.616     1.245
random    0  2  1  1  3  2 | none<=4      26.0 |      1.601     0.000     0.000         -
random    0  3  1  0  1  2 | none<=4      20.0 |      0.517     0.000     0.000         -
random    0  3  1  0  2  5 | model@2      10.0 |    217.750     0.376   216.127     1.623
random    0  1  1  0  1  5 | none<=4      20.0 |      1.164     0.000     0.000         -
random    0  2  0  1  1  5 | none<=4      10.0 |      1.015     0.000     0.000         -
random    0  3  1  1  3  4 | none<=4      22.0 |      3.326     0.000     0.000         -
random    0  2  2  2  2  5 | none<=4      44.0 |      4.092     0.000     0.000         -
random    0  3  1  0  1  4 | none<=4      24.0 |      0.529     0.000     0.000         -
random    0  1  0  1  3  2 | model@2       3.0 |    210.689     0.253   210.857    -0.168
random    0  3  1  0  2  5 | model@1       4.0 |     10.327     0.000     9.620     0.706
random    0  2  1  0  2  2 | model@2       8.0 |    123.749     0.267   121.572     2.177
random    0  3  1  0  1  3 | none<=4      20.0 |      0.422     0.000     0.000         -
random    0  3  1  2  2  4 | model@1       4.0 |     11.882     0.000    11.049     0.833
random    0  3  1  1  3  2 | model@1       2.0 |      8.800     0.000     8.467     0.333
random    0  2  0  0  3  5 | none<=4       8.0 |      2.106     0.000     0.000         -
random    0  3  1  2  3  5 | model@2      12.0 |    237.592     0.425   234.073     3.519
random    0  1  2  2  3  3 | none<=4      40.0 |      2.429     0.000     0.000         -
random    0  1  2  2  3  2 | model@1       3.0 |      5.820     0.000     5.286     0.534
random    0  3  0  0  3  5 | model@2       6.0 |    386.427     0.424   373.681    12.745
random    0  3  1  1  2  4 | none<=4      26.0 |      1.224     0.000     0.000         -
random    0  2  0  0  1  5 | none<=4       8.0 |      0.724     0.000     0.000         -
random    0  2  0  1  1  3 | none<=4      10.0 |      0.518     0.000     0.000         -
random    0  3  1  0  1  3 | none<=4      20.0 |      0.476     0.000     0.000         -
random    0  1  2  1  2  5 | none<=4      38.0 |      3.350     0.000     0.000         -
random    0  2  1  2  2  2 | model@2       8.0 |     63.311     0.246    61.702     1.609
random    0  2  1  2  2  5 | none<=4      28.0 |      3.661     0.000     0.000         -
random    0  2  2  0  2  3 | none<=4      36.0 |      0.974     0.000     0.000         -
random    0  1  1  0  3  3 | none<=4      20.0 |      2.327     0.000     0.000         -
random    0  3  0  1  2  2 | none<=4       6.0 |      0.289     0.000     0.000         -
random    0  1  2  1  1  2 | model@1       3.0 |      7.649     0.000     7.067     0.582
random    0  1  2  1  3  4 | none<=4      38.0 |      3.403     0.000     0.000         -
random    0  1  0  0  3  2 | none<=4       4.0 |      0.814     0.000     0.000         -
random    0  2  2  2  1  4 | model@2      14.0 |    102.501     0.265   100.321     2.180
random    0  1  1  1  1  4 | none<=4      22.0 |      1.796     0.000     0.000         -
random    0  3  1  2  3  3 | none<=4      28.0 |      6.452     0.000     0.000         -
random    0  3  0  0  2  4 | none<=4       8.0 |      0.807     0.000     0.000         -
random    0  3  1  0  1  5 | none<=4      28.0 |      1.148     0.000     0.000         -
random    0  2  0  1  1  2 | model@2       5.0 |     17.611     0.103    16.991     0.620
random    0  3  1  2  3  4 | model@2      12.0 |    282.093     0.312   279.435     2.658
random    0  1  1  2  3  5 | model@2       8.0 |    308.151     0.452   291.133    17.018
random    0  1  2  0  3  3 | model@1       3.0 |     22.685     0.000    21.681     1.004
random    0  2  0  1  3  2 | none<=4      10.0 |      1.032     0.000     0.000         -
random    0  3  1  0  3  5 | none<=4      28.0 |      2.215     0.000     0.000         -
random    0  2  0  0  2  3 | none<=4       4.0 |      0.712     0.000     0.000         -
random    0  1  0  1  3  2 | none<=4       6.0 |      0.788     0.000     0.000         -

== hypothesis population (invalid, min size<=3, u+r<=4, np<=5) ==
cases: 103
total < 1 s: 103/103; max total = 604.481 ms
cert > rest (cert dominates): 103/103
  among cases with total >= 10 ms: 74/74
known-invalid designed cases in the population: 74; no certified countermodel returned (cap): 0
cases hitting MAX_ASSIGNMENTS (capped): 0/213; slowest model-found case: 3732.3 ms
wall time: 159.6 s
```

### Prediction by prediction

| # | Prediction | Result | Verdict |
|---|---|---|---|
| 1 | the 12 cases X1 missed return a certified countermodel | 12/12, all at size 3, 38 to 605 ms | supported |
| 2 | all population cases under 1 s; the X1 failure under 600 ms | 103/103 under 1 s (X1: 79/80), max 604 ms; `k=3,u=2,r=1,qd=3`: 1157 ms to 384 ms | supported |
| 3 | `total - cert` under 50 ms in at least 90% of designed cases | 130/133 (97.7%). Exceptions: `k=4,u=3,r=1` at `qd=1` (103 ms) and `qd=3` (2109 ms), `k=4,u=4,r=1,qd=3` (280 ms): solving at size 4, see below | supported |
| 4 | no designed case returns `NoModel`; all found at exactly `k` | 133/133 found at exactly `k` (my count of 104 in the prediction was wrong: the grid has 133 designed cases); X1 had 46 `capped` among them. Slowest 3732 ms (`k=4,u=3,r=1,qd=3`), not the 1 to 2 s I expected for `k=4,u=5,qd=3` (that one: 1622 ms) | supported on the substance; my slowest-case guess was wrong |
| 5 | same outcome as X1 on every random case X1 measured uncapped | 34 compared, 0 disagreements. The 9 that X1 reported as `capped` are all `none<=4` now (valid arguments, exhausted in 0.5 to 4.1 ms each) | supported |
| 6 | at most 10% of random cases over 1 s, none over 10 s | 0/80 over 1 s, max 386 ms; 51 of 80 are exhausted (`none<=4`), including the 37 that X1 had to skip | supported |
| side | removing brute force costs under 1 ms on size-1/2 cases | `k=1,u=1`: 1.83 to 1.87 ms; `k=2,u=0`: 2.48 to 2.51 ms; `k=2,u=1,qd=3`: 29.0 to 28.9 ms (certification dominates) | supported, brute force removed |

### The 12 cases X1 missed

Designed arguments with `k=3` (size-3 countermodel), time in ms. X1 returned `NoModel` for every one (cap hit at size 3).

| u | r | qd | X1 | X7 total | X7 cert | X7 search+setup |
|---|---|---|---|---|---|---|
| 3 | 1 | 1 | capped@3 | 57.1 | 55.8 | 1.3 |
| 3 | 1 | 3 | capped@3 | 506.6 | 495.1 | 11.5 |
| 0 | 2 | 1 | capped@3 | 38.2 | 37.3 | 0.9 |
| 0 | 2 | 3 | capped@3 | 323.3 | 295.4 | 27.9 |
| 1 | 2 | 1 | capped@3 | 49.1 | 47.9 | 1.2 |
| 1 | 2 | 3 | capped@3 | 417.1 | 413.6 | 3.5 |
| 2 | 2 | 1 | capped@3 | 60.8 | 58.9 | 1.9 |
| 2 | 2 | 3 | capped@3 | 533.2 | 529.0 | 4.3 |
| 0 | 3 | 1 | capped@3 | 54.0 | 51.4 | 2.6 |
| 0 | 3 | 3 | capped@3 | 448.7 | 456.8 | (noise) |
| 1 | 3 | 1 | capped@3 | 65.3 | 64.1 | 1.1 |
| 1 | 3 | 3 | capped@3 | 604.5 | 569.5 | 35.0 |

### X1 population and grid, before and after

| | X1 (brute force) | X7 (SAT) |
|---|---|---|
| hypothesis population under 1 s | 79/80, max 1157 ms | 103/103, max 604 ms |
| known-invalid designed cases with no certified countermodel (population) | 12/74 | 0/74 |
| designed grid cases found at size `k` | 87/133 (46 capped) | 133/133 |
| cases hitting the cap, all measured | 55/176 | 0/213 |
| random cases measured | 43/80 (37 skipped as too slow) | 80/80 |
| slowest case that returned a model | 2267 ms | 3732 ms (`k=4,u=3,r=1,qd=3`) |
| max `total` over the 87 grid cases X1 found | 2267 ms | 979 ms |

The population is larger in X7 (103 against 80) because the 12 newly found designed cases and random cases that X1 had skipped or capped now qualify.

Cost center. Where X1 found a model and certification dominated, X7's `total` equals X1's within noise (`k=3,u=1,qd=3`: 119.6 ms before, 125.8 ms after). Where brute-force search dominated, X7 is much faster: `k=3,u=5,qd=3` 2267 to 588 ms, `k=3,u=5,qd=1` 363 to 66 ms, `k=3,u=2,r=1,qd=1` 241 to 46 ms, `k=3,u=2,r=1,qd=3` 1157 to 384 ms. The 46 designed cases that were `capped` in X1 now cost between 38 ms and 3.7 s, certification-bound except the three listed under prediction 3.

### Residual search cost: `k=4`, `r=1`, `u>=3`

`lower` (exhausting sizes 1 to 3) is 1.1 to 1.2 ms in these cases, so the extra 100 ms to 2.1 s is the size-4 solve (or its grounding) with one relation, three or four unary predicates, four pairwise-distinct constants and quantifier depth 3. It is not monotone in the vocabulary (`u=4` takes 280 ms where `u=3` takes 2109 ms), so it looks like solver luck on a symmetric search space (no symmetry breaking is done). I did not investigate further: a single measurement (best-of-3 applies only under 200 ms). Symmetry breaking (fix the first constant to `dom_0`, order the rest) is the obvious next step and would also shrink UNSAT proofs.

## Verdict

**Supported.** All six pre-registered predictions hold: 12/12 missed cases found and certified, 103/103 population cases under 1 s (max 604 ms; the X1 failure now 384 ms), certification dominates in 130 of 133 designed cases, no designed case is capped, 0 disagreements with X1 on the 34 comparable random cases, no random case over 1 s. Two of my numeric guesses were off and are recorded above (the size of the grid: 133, not 104; the slowest case: a size-4 solver outlier, 3.7 s, not a certification-bound 1 to 2 s).

Decisions:

* **Brute force removed.** The SAT path costs the same on size-1/2 problems to within 0.1 ms (certification dominates), and one search path is less code to keep honest. The odometer evaluator, `count`, `values_of` and the native `value` function are deleted.
* **The solver is untrusted.** The decoded `Val` assignment goes through the unchanged `certify`: the kernel proves every premise instance and the negated conclusion. A grounding bug can only miss a model (a wrong UNSAT) or fail certification (a wrong model, which surfaces as an error from `eval`/`eqt_elim`, not as a bogus certificate). The converse risk, an unsound UNSAT, is bounded evidence exactly as before ("no countermodel up to n"); the 34 agreeing random cases and the exhausted valid arguments are the evidence against it.
* **Limits.** `Outcome::NoModel::capped_at` is now set when grounding at a domain size needs more than `MAX_ASSIGNMENTS` (2^22) propositional variables (parameter table entries plus Tseitin gates). The constant keeps its name because `canon check` prints it (`crates/cli/src/main.rs`, message "too many assignments (cap ...)" should be reworded to "ground problem too large"). There is no limit on solver effort: varisat 0.2 has no budget or interrupt, so a pathological UNSAT proof is unbounded in time. Tests: unit test `grounding_budget_is_reported_as_capped_at` (a small budget gives `capped_at: Some(2)` and the full budget finds the model); `tests/kant.rs`: two relations at size 3, one relation with three unary predicates at size 3, one relation at size 4, and a valid two-relation claim that is exhausted instead of capped (the former cap test).
* **Open.** Symmetry breaking; a solver-effort limit (needs a different solver API or a thread with a deadline); cheaper certification (still the cost center, X1 recommendation unchanged).

## Reproduce

```
CARGO_TARGET_DIR=target/x7 cargo run --release -p canon-audit --example x1_scaling
```
