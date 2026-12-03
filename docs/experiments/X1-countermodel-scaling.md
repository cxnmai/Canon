# X1: countermodel search scales to short arguments

## Hypothesis

Brute-force finite countermodel search plus kernel certification (`canon_audit::countermodel`, which `necessity` calls once per premise) is practical for short invalid arguments. Short means at most 4 predicate/relation parameters, at most 5 premises, and a smallest countermodel of at most 3 elements. Kernel certification (`Logic::eval` on the instantiated formulas) costs more than the search itself.

## Prediction (written before any run)

For every case in that population:

1. Total time (search + certification + setup) is under 1 s in a release build. **Refuted if any case in the population takes 1 s or more.**
2. Certification time exceeds the remaining time (`total - cert`, an upper bound on search) in at least 50% of the cases that take 10 ms or more. **Refuted if it dominates in fewer than half of them.**

Outside the population I expect the 1 s wall to appear when the assignment space reaches about 2^16 to 2^18 (search cost, about 1 to 4 µs per assignment), and `MAX_ASSIGNMENTS` (2^22) to be hit at domain size 4 as soon as there are two binary relations (2·16 = 32 bits), or one relation plus four unary predicates, or similar. Size-3 domains with two relations and two predicates (2·9+2·3 = 24 bits) are also capped.

## Method

Code: `crates/audit/examples/x1_scaling.rs`. Command:

```
CARGO_TARGET_DIR=target/x1 cargo run --release -p canon-audit --example x1_scaling
```

(Unchanged audit crate; no `crates/audit/src` edits.)

Inputs: two families, all over one sort `'w`, `max_domain = 4`.

* **designed**: `k` pairwise distinct constants (premise `c0 ≠ c1 ∧ …`) and conclusion `∀x. x = c0 ∨ … ∨ x = c(k-2)`, which forces a smallest countermodel of exactly `k` elements. For `k = 1` the argument is `u0 c0 ⊬ ¬u0 c0`. Added to it, for each of `nu` unary predicates and `nr` binary relations, a premise `∃x. u x` / `∃x. r x x` wrapped in `qd-1` dummy `∀` quantifiers (`qd` ∈ {1, 3}). `k` ∈ 1..4, `nr` ∈ 0..3, `nu` ∈ 0..5, `nu+nr` ≤ 5. This is the scaling grid; it goes past the hypothesis population on purpose.
* **random**: 80 arguments from a fixed-seed xorshift generator (`0x9E3779B97F4A7C15`): 1 to 3 unary predicates, 0 to 2 relations (with `nu+nr` ≤ 4), 0 to 2 constants, quantifier depth 1 to 3, 2 to 5 premises, random `∧ ∨ ⇒ ¬ =` bodies. Some are valid, so they measure exhaustion.

Timing split without editing the audit crate:

* `total`: one `countermodel` call, best of 3 when under 200 ms.
* `lower`: `countermodel` with `max_domain = k-1`, so it is exactly the exhaustive search of the smaller sizes and certifies nothing.
* `cert`: `Logic::eval` re-run on the certificate's closed formulas (`Certificate.premises` and `negated_conclusion` conclusions). It reproduces the kernel work of `certify`, minus the cheap instantiation and truth-table construction.
* `rest = total - cert`: upper bound on the final-size search plus setup.
* `log2asg`: log2 of the assignment space at the minimal (or last tried) size, computed from the parameters that occur.

Machine: AMD Ryzen AI 7 PRO 350 w/ Radeon 860M, `nproc` = 16 (the search is single-threaded). Profile: release (`CARGO_TARGET_DIR=target/x1`). Wall time of the whole run: 76.7 s.

Two random-case caveats. Random arguments that are valid cost a full exhaustive search, so 37 of the 80 generated cases were skipped when their estimated cost exceeded 3 s (at a pessimistic 50 µs per assignment). The random sample is therefore biased toward small vocabularies. An earlier run of the same code without the skip rule (killed at 10 minutes) measured exhaustive searches on valid random arguments: 2^12 assignments (sizes 1 to 4) in 18 ms; 2^18 in 2.3 s; 2^20 in 3.4 s, 7.7 s, 9.4 s, 20 s and 56 s; 2^22 in 89 s and 129 s. These are not in the table below.

## Result

Columns: `k*` designed minimal size, `u`/`r`/`c` unary predicates, relations, constants declared, `qd` quantifier depth, `np` premises, `log2asg` log2 of the assignment space at the minimal (or last tried) size, times in ms. `lower` is pure exhaustive search below size `k`; `cert` is eval of the certificate formulas; `rest = total - cert`. `capped@n` means domain size `n` exceeded `MAX_ASSIGNMENTS` (2^22), the search stopped there and `NoModel` was returned although a countermodel exists. `none<=4` means all sizes up to 4 were exhausted. Full raw output:

```
   Compiling canon-syntax v0.0.0 (/home/chin/Projects/formalize-reason/crates/syntax)
   Compiling canon-logic v0.0.0 (/home/chin/Projects/formalize-reason/crates/logic)
   Compiling canon-audit v0.0.0 (/home/chin/Projects/formalize-reason/crates/audit)
    Finished `release` profile [optimized] target(s) in 5.09s
     Running `target/x1/release/examples/x1_scaling`
MAX_ASSIGNMENTS = 2^22 ; max_domain = 4
(k* = designed minimal size; u/r/c = unary preds/relations/constants; qd = quantifier depth; np = premises; times best-of-3 when <200ms)
family   k*  u  r  c qd np | outcome   log2asg |   total_ms  lower_ms   cert_ms   rest_ms
designed  1  1  0  1  1  2 | model@1       1.0 |      1.826     0.000     1.714     0.112
designed  1  1  0  1  3  2 | model@1       1.0 |      2.234     0.000     2.053     0.181
designed  1  2  0  1  1  3 | model@1       2.0 |      2.937     0.000     2.765     0.172
designed  1  2  0  1  3  3 | model@1       2.0 |      3.690     0.000     3.444     0.246
designed  1  3  0  1  1  4 | model@1       3.0 |      4.127     0.000     3.832     0.294
designed  1  3  0  1  3  4 | model@1       3.0 |      5.142     0.000     4.818     0.324
designed  1  4  0  1  1  5 | model@1       4.0 |      5.236     0.000     4.871     0.365
designed  1  4  0  1  3  5 | model@1       4.0 |      6.669     0.000     6.212     0.457
designed  1  5  0  1  1  6 | model@1       5.0 |      6.337     0.000     5.990     0.347
designed  1  5  0  1  3  6 | model@1       5.0 |      8.148     0.000     7.574     0.574
designed  1  1  1  1  1  3 | model@1       2.0 |      3.314     0.000     3.095     0.220
designed  1  1  1  1  3  3 | model@1       2.0 |      4.098     0.000     3.845     0.254
designed  1  2  1  1  1  4 | model@1       3.0 |      4.440     0.000     4.163     0.277
designed  1  2  1  1  3  4 | model@1       3.0 |      5.539     0.000     5.222     0.317
designed  1  3  1  1  1  5 | model@1       4.0 |      5.652     0.000     5.236     0.416
designed  1  3  1  1  3  5 | model@1       4.0 |      7.058     0.000     6.643     0.415
designed  1  4  1  1  1  6 | model@1       5.0 |      6.781     0.000     6.283     0.497
designed  1  4  1  1  3  6 | model@1       5.0 |      8.571     0.000     7.990     0.580
designed  1  1  2  1  1  4 | model@1       3.0 |      4.848     0.000     4.507     0.341
designed  1  1  2  1  3  4 | model@1       3.0 |      6.046     0.000     5.626     0.420
designed  1  2  2  1  1  5 | model@1       4.0 |      5.993     0.000     5.555     0.439
designed  1  2  2  1  3  5 | model@1       4.0 |      7.583     0.000     7.216     0.367
designed  1  3  2  1  1  6 | model@1       5.0 |      7.127     0.000     6.595     0.532
designed  1  3  2  1  3  6 | model@1       5.0 |      9.006     0.000     8.359     0.647
designed  1  1  3  1  1  5 | model@1       4.0 |      6.404     0.000     5.891     0.514
designed  1  1  3  1  3  5 | model@1       4.0 |      7.937     0.000     7.425     0.512
designed  1  2  3  1  1  6 | model@1       5.0 |      7.516     0.000     6.936     0.580
designed  1  2  3  1  3  6 | model@1       5.0 |      9.456     0.000     8.796     0.660
designed  2  0  0  2  1  1 | model@2       2.0 |      2.484     0.027     2.362     0.122
designed  2  1  0  2  1  2 | model@2       4.0 |      8.077     0.048     7.864     0.213
designed  2  1  0  2  3  2 | model@2       4.0 |     29.000     0.064    28.623     0.377
designed  2  2  0  2  1  3 | model@2       6.0 |     13.661     0.051    13.189     0.471
designed  2  2  0  2  3  3 | model@2       6.0 |     55.327     0.085    54.658     0.669
designed  2  3  0  2  1  4 | model@2       8.0 |     19.502     0.073    18.767     0.734
designed  2  3  0  2  3  4 | model@2       8.0 |     82.694     0.100    81.521     1.173
designed  2  4  0  2  1  5 | model@2      10.0 |     25.491     0.088    24.216     1.275
designed  2  4  0  2  3  5 | model@2      10.0 |    111.837     0.133   107.793     4.044
designed  2  5  0  2  1  6 | model@2      12.0 |     34.274     0.123    31.186     3.088
designed  2  5  0  2  3  6 | model@2      12.0 |    151.063     0.164   134.086    16.977
designed  2  0  1  2  1  2 | model@2       6.0 |      9.833     0.047     9.475     0.358
designed  2  0  1  2  3  2 | model@2       6.0 |     36.772     0.069    36.338     0.433
designed  2  1  1  2  1  3 | model@2       8.0 |     15.803     0.067    14.942     0.861
designed  2  1  1  2  3  3 | model@2       8.0 |     63.950     0.092    63.869     0.081
designed  2  2  1  2  1  4 | model@2      10.0 |     21.405     0.080    20.444     0.961
designed  2  2  1  2  3  4 | model@2      10.0 |     92.086     0.115    91.322     0.764
designed  2  3  1  2  1  5 | model@2      12.0 |     28.919     0.091    25.755     3.164
designed  2  3  1  2  3  5 | model@2      12.0 |    123.366     0.143   114.980     8.386
designed  2  4  1  2  1  6 | model@2      14.0 |     43.273     0.121    31.293    11.980
designed  2  4  1  2  3  6 | model@2      14.0 |    181.548     0.168   140.285    41.264
designed  2  0  2  2  1  3 | model@2      10.0 |     17.211     0.058    16.447     0.765
designed  2  0  2  2  3  3 | model@2      10.0 |     70.827     0.083    69.553     1.274
designed  2  1  2  2  1  4 | model@2      12.0 |     23.936     0.077    21.846     2.090
designed  2  1  2  2  3  4 | model@2      12.0 |    100.663     0.123    96.367     4.296
designed  2  2  2  2  1  5 | model@2      14.0 |     36.465     0.106    27.770     8.695
designed  2  2  2  2  3  5 | model@2      14.0 |    147.819     0.147   125.292    22.526
designed  2  3  2  2  1  6 | model@2      16.0 |     72.931     0.122    32.659    40.272
designed  2  3  2  2  3  6 | model@2      16.0 |    290.659     0.178   152.764   137.894
designed  2  0  3  2  1  4 | model@2      14.0 |     27.010     0.075    23.574     3.436
designed  2  0  3  2  3  4 | model@2      14.0 |    114.523     0.126   103.108    11.415
designed  2  1  3  2  1  5 | model@2      16.0 |     52.582     0.109    29.068    23.515
designed  2  1  3  2  3  5 | model@2      16.0 |    203.673     0.145   141.612    62.061
designed  2  2  3  2  1  6 | model@2      18.0 |    167.903     0.127    36.316   131.587
designed  2  2  3  2  3  6 | model@2      18.0 |    585.857     0.181   154.714   431.143
designed  3  0  0  3  1  1 | model@3       4.8 |      8.253     0.123     7.840     0.412
designed  3  1  0  3  1  2 | model@3       7.8 |     19.389     0.159    18.775     0.614
designed  3  1  0  3  3  2 | model@3       7.8 |    119.644     0.211   118.433     1.211
designed  3  2  0  3  1  3 | model@3      10.8 |     30.796     0.286    29.681     1.114
designed  3  2  0  3  3  3 | model@3      10.8 |    242.658     0.360   238.091     4.567
designed  3  3  0  3  1  4 | model@3      13.8 |     46.793     0.649    40.870     5.924
designed  3  3  0  3  3  4 | model@3      13.8 |    372.377     0.703   339.285    33.092
designed  3  4  0  3  1  5 | model@3      16.8 |     87.314     2.267    52.240    35.074
designed  3  4  0  3  3  5 | model@3      16.8 |    625.551     2.296   454.277   171.274
designed  3  5  0  3  1  6 | model@3      19.8 |    363.192     8.894    62.487   300.705
designed  3  5  0  3  3  6 | model@3      19.8 |   2266.700     9.438   566.179  1700.521
designed  3  0  1  3  1  2 | model@3      13.8 |     23.076     0.254    21.976     1.101
designed  3  0  1  3  3  2 | model@3      13.8 |    151.180     0.285   149.795     1.385
designed  3  1  1  3  1  3 | model@3      16.8 |     52.619     0.629    34.997    17.622
designed  3  1  1  3  3  3 | model@3      16.8 |    330.050     0.669   259.528    70.522
designed  3  2  1  3  1  4 | model@3      19.8 |    241.453     2.181    44.199   197.254
designed  3  2  1  3  3  4 | model@3      19.8 |   1156.540     2.179   373.380   783.159
designed  3  3  1  3  1  5 | capped@3     22.8 |      8.382     0.000     0.000         -
designed  3  3  1  3  3  5 | capped@3     22.8 |      8.524     0.000     0.000         -
designed  3  4  1  3  1  6 | capped@3     25.8 |     35.292     0.000     0.000         -
designed  3  4  1  3  3  6 | capped@3     25.8 |     35.461     0.000     0.000         -
designed  3  0  2  3  1  3 | capped@3     22.8 |      2.041     0.000     0.000         -
designed  3  0  2  3  3  3 | capped@3     22.8 |      2.084     0.000     0.000         -
designed  3  1  2  3  1  4 | capped@3     25.8 |      8.243     0.000     0.000         -
designed  3  1  2  3  3  4 | capped@3     25.8 |      8.245     0.000     0.000         -
designed  3  2  2  3  1  5 | capped@3     28.8 |     34.135     0.000     0.000         -
designed  3  2  2  3  3  5 | capped@3     28.8 |     34.603     0.000     0.000         -
designed  3  3  2  3  1  6 | capped@3     31.8 |    144.838     0.000     0.000         -
designed  3  3  2  3  3  6 | capped@3     31.8 |    145.107     0.000     0.000         -
designed  3  0  3  3  1  4 | capped@3     31.8 |     33.616     0.000     0.000         -
designed  3  0  3  3  3  4 | capped@3     31.8 |     33.686     0.000     0.000         -
designed  3  1  3  3  1  5 | capped@3     34.8 |    137.657     0.000     0.000         -
designed  3  1  3  3  3  5 | capped@3     34.8 |    139.825     0.000     0.000         -
designed  3  2  3  3  1  6 | capped@3     37.8 |    588.881     0.000     0.000         -
designed  3  2  3  3  3  6 | capped@3     37.8 |    589.507     0.000     0.000         -
designed  4  0  0  4  1  1 | model@4       8.0 |     17.209     0.426    16.324     0.885
designed  4  1  0  4  1  2 | model@4      12.0 |     36.003     1.278    33.875     2.128
designed  4  1  0  4  3  2 | model@4      12.0 |    354.680     1.147   324.444    30.236
designed  4  2  0  4  1  3 | model@4      16.0 |     66.883     7.194    51.457    15.426
designed  4  2  0  4  3  3 | model@4      16.0 |    662.985     7.178   630.294    32.691
designed  4  3  0  4  1  4 | model@4      20.0 |    279.353    57.228    69.707   209.646
designed  4  3  0  4  3  4 | model@4      20.0 |   1578.787    56.371   932.312   646.475
designed  4  4  0  4  1  5 | capped@4     24.0 |    508.083     0.000     0.000         -
designed  4  4  0  4  3  5 | capped@4     24.0 |    463.413     0.000     0.000         -
designed  4  5  0  4  1  6 | capped@4     28.0 |   4376.573     0.000     0.000         -
designed  4  5  0  4  3  6 | capped@4     28.0 |   4419.906     0.000     0.000         -
designed  4  0  1  4  1  2 | capped@4     24.0 |     49.727     0.000     0.000         -
designed  4  0  1  4  3  2 | capped@4     24.0 |     50.028     0.000     0.000         -
designed  4  1  1  4  1  3 | capped@4     28.0 |    425.684     0.000     0.000         -
designed  4  1  1  4  3  3 | capped@4     28.0 |    428.124     0.000     0.000         -
designed  4  2  1  4  1  4 | capped@4     32.0 |   3711.671     0.000     0.000         -
designed  4  2  1  4  3  4 | capped@4     32.0 |   3662.838     0.000     0.000         -
designed  4  3  1  4  1  5 | capped@3     24.3 |     18.452     0.000     0.000         -
designed  4  3  1  4  3  5 | capped@3     24.3 |     18.586     0.000     0.000         -
designed  4  4  1  4  1  6 | capped@3     27.3 |     77.266     0.000     0.000         -
designed  4  4  1  4  3  6 | capped@3     27.3 |     77.640     0.000     0.000         -
designed  4  0  2  4  1  3 | capped@3     24.3 |      4.465     0.000     0.000         -
designed  4  0  2  4  3  3 | capped@3     24.3 |      4.495     0.000     0.000         -
designed  4  1  2  4  1  4 | capped@3     27.3 |     18.095     0.000     0.000         -
designed  4  1  2  4  3  4 | capped@3     27.3 |     17.995     0.000     0.000         -
designed  4  2  2  4  1  5 | capped@3     30.3 |     76.066     0.000     0.000         -
designed  4  2  2  4  3  5 | capped@3     30.3 |     78.668     0.000     0.000         -
designed  4  3  2  4  1  6 | capped@3     33.3 |    346.742     0.000     0.000         -
designed  4  3  2  4  3  6 | capped@3     33.3 |    325.615     0.000     0.000         -
designed  4  0  3  4  1  4 | capped@3     33.3 |     75.485     0.000     0.000         -
designed  4  0  3  4  3  4 | capped@3     33.3 |     72.526     0.000     0.000         -
designed  4  1  3  4  1  5 | capped@3     36.3 |    305.962     0.000     0.000         -
designed  4  1  3  4  3  5 | capped@3     36.3 |    307.404     0.000     0.000         -
designed  4  2  3  4  1  6 | capped@3     39.3 |   1295.093     0.000     0.000         -
designed  4  2  3  4  3  6 | capped@3     39.3 |   1319.880     0.000     0.000         -
random    0  1  0  0  1  2 | model@1       1.0 |      8.175     0.000     7.474     0.701
random    0  2  2  0  2  4 | model@1       4.0 |     23.083     0.000    14.682     8.401
random    0  1  2  1  1  2 | capped@3     22.6 |      8.038     0.000     0.000         -
random    0  3  0  0  1  4 | none<=4      12.0 |     18.067     0.000     0.000         -
random    0  1  0  2  3  2 | model@1       1.0 |     13.313     0.000    12.868     0.446
random    0  1  0  0  1  3 | none<=4       4.0 |      0.579     0.000     0.000         -
random    0  1  0  0  2  4 | none<=4       4.0 |      0.642     0.000     0.000         -
random    0  3  0  1  2  2 | model@1       2.0 |      6.823     0.000     6.551     0.272
random    0  2  1  1  3  2 | model@2       5.0 |     48.608     0.141    47.519     1.089
random    0  1  0  0  1  3 | none<=4       4.0 |      0.821     0.000     0.000         -
random    0  1  1  2  2  3 | model@2       8.0 |     52.754     0.235    57.451    -4.698
random    0  1  2  2  2  5 | capped@4     24.0 |    381.030     0.000     0.000         -
random    0  2  0  0  3  3 | none<=4       4.0 |      1.354     0.000     0.000         -
random    0  1  2  1  1  5 | capped@3     22.6 |     12.470     0.000     0.000         -
random    0  2  2  2  3  2 | model@2      14.0 |    119.888     0.421   118.417     1.471
random    0  3  1  0  1  5 | capped@4     24.0 |    173.898     0.000     0.000         -
random    0  1  0  1  3  4 | none<=4       6.0 |      9.521     0.000     0.000         -
random    0  2  2  2  1  4 | model@2      14.0 |     67.334     0.329    41.898    25.435
random    0  2  0  1  1  3 | model@2       5.0 |     43.066     0.180    41.630     1.436
random    0  2  0  1  1  5 | none<=4      10.0 |     15.753     0.000     0.000         -
random    0  2  2  2  2  5 | capped@3     27.2 |    162.611     0.000     0.000         -
random    0  3  1  0  1  4 | capped@4     24.0 |     56.668     0.000     0.000         -
random    0  1  0  1  3  2 | model@2       3.0 |    155.264     0.228   153.769     1.496
random    0  2  1  0  2  2 | model@2       8.0 |     75.005     0.319    72.461     2.545
random    0  2  0  0  3  5 | none<=4       8.0 |     15.802     0.000     0.000         -
random    0  1  2  2  3  3 | capped@3     24.2 |     88.771     0.000     0.000         -
random    0  1  2  2  3  2 | model@1       3.0 |      5.757     0.000     5.283     0.475
random    0  3  0  0  3  5 | model@2       6.0 |    340.293     0.482   335.404     4.889
random    0  2  0  0  1  5 | none<=4       8.0 |      5.286     0.000     0.000         -
random    0  2  0  1  1  3 | none<=4      10.0 |      5.476     0.000     0.000         -
random    0  1  2  1  2  5 | capped@3     22.6 |     44.863     0.000     0.000         -
random    0  2  1  2  2  2 | model@2       8.0 |     63.752     0.200    62.000     1.752
random    0  3  0  1  2  2 | none<=4       6.0 |      1.083     0.000     0.000         -
random    0  1  2  1  1  2 | model@1       3.0 |      7.573     0.000     7.073     0.500
random    0  1  2  1  3  4 | capped@3     22.6 |     34.174     0.000     0.000         -
random    0  1  0  0  3  2 | none<=4       4.0 |      1.017     0.000     0.000         -
random    0  2  2  2  1  4 | model@2      14.0 |     70.563     0.302    68.750     1.813
random    0  3  0  0  2  4 | none<=4       8.0 |     11.100     0.000     0.000         -
random    0  2  0  1  1  2 | model@2       5.0 |     18.849     0.101    18.377     0.472
random    0  1  1  2  3  5 | model@2       8.0 |    257.031     0.282   255.322     1.710
random    0  2  0  1  3  2 | none<=4      10.0 |      1.071     0.000     0.000         -
random    0  2  0  0  2  3 | none<=4       4.0 |      1.575     0.000     0.000         -
random    0  1  0  1  3  2 | none<=4       6.0 |      0.546     0.000     0.000         -
random cases skipped as too slow to measure (estimated exhaustive cost > 3000 ms at 50 us/assignment): 37/80

== hypothesis population (invalid, min size<=3, u+r<=4, np<=5) ==
cases: 80
total < 1 s: 79/80; max total = 1156.540 ms
cert > rest (cert dominates): 78/80
  among cases with total >= 10 ms: 50/52
  OVER 1s: designed  3  2  1  3  3  4 | model@3      19.8 |   1156.540     2.179   373.380   783.159
known-invalid designed cases in the population: 74; no certified countermodel returned (cap): 12
cases hitting MAX_ASSIGNMENTS (capped): 55/176; slowest model-found case: 2266.7 ms
wall time: 76.7 s
```

### Reading the numbers

**Hypothesis population** (invalid, certified countermodel of at most 3 elements, `u+r` ≤ 4, `np` ≤ 5): 80 cases, 79 under 1 s, maximum 1156 ms. The one failure is designed `k=3, u=2, r=1, qd=3`: total 1157 ms (search upper bound 783 ms, cert 373 ms). With `qd=1` the same argument takes 241 ms.

**Certification versus search.** In the population, cert exceeds `rest` in 78 of 80 cases, and in 50 of the 52 cases that take 10 ms or more. The cases where search dominates are the ones with a large assignment space: `k=3, u=2, r=1` (2^19.8; `rest` 196 ms against cert 44 ms at `qd=1`) and `k=4, u=3` (2^20; `rest` 192 ms against cert 69 ms). Search cost is also multiplied by quantifier depth, because the untrusted evaluator expands every quantifier into a truth table (`qd=3` is 3.7 to 5 times `qd=1` in `rest`).

**Certification cost.** Kernel `Logic::eval` has a large constant and scales with the product of domain sizes over nested quantifiers:
* A size-1 argument with two premises certifies in 1.7 ms; random size-1 arguments take 5 to 17 ms.
* `k=3, u=1`: cert 18.7 ms at `qd=1`, 118 ms at `qd=3` (6.3x). `k=4, u=3`: 69 ms against 942 ms (13.6x). So two extra dummy `∀` quantifiers cost between 6x and 14x, near `size^2` for size 3 to 4.
* Cert grows with the number of premises as well: for `k=4, qd=3`, cert is 322 ms with 2 premises (`u=1`), 638 ms with 3 and 942 ms with 4, roughly linear.
* Cert does not depend on the assignment space: `k=3` cert is 63 ms for `u=5, qd=1` against 52 ms for `u=4`.

**Where 1 s is crossed (found cases).** Designed arguments with `qd=3` cross 1 s at `k=3, u=2, r=1` (1157 ms), `k=4, u=3` (1646 ms) and `k=3, u=5` (2147 ms); the slowest case that returned a model took 2267 ms. With `qd=1` nothing that returns a model exceeds 363 ms. The crossing therefore sits around 2^20 assignments for `qd=3` (every `qd=3` case at 2^19.8 or more is over 1 s), while `qd=1` stays under 375 ms at that size; the multiplier is quantifier depth, through both cert and search.

**Where `MAX_ASSIGNMENTS` is hit.** Cap checks are per domain size and the search stops at the first capped size, so a countermodel at size 4 is never reached when size 3 is already capped.
* Size 3: two relations (18 bits) plus 3 constants and any further parameter (`r=2`, `k=3`: 22.8 bits, already capped with `u=0`); one relation with `u=3` at `k=3` (22.8 bits). Size 3 with `r=1` and `u≤2` is fine.
* Size 4: `u=4` unary predicates with 4 constants (24 bits) is capped; with `r=1` and `k=4`, size 4 is capped even for `u=0` (24 bits), and one relation with `u=3` is capped at size 3 already. Every `k=4` argument that has a binary relation returns `NoModel`, even `u=0` (`r=1`: 24 bits at size 4).
* Capped cases are cheap to reject when the cap is hit early (4 to 320 ms) but can still be slow when size 3 is exhausted first (up to 4.3 s for `k=4, u=5` and 3.6 s for `k=4, u=2, r=1`, spent exhausting sizes below the cap).

**Missed countermodels.** Among the 74 designed arguments that are invalid with a countermodel of at most 3 elements and pass the `u+r ≤ 4`, `np ≤ 5` filter, 12 returned `NoModel` because of the cap (all with `r ≥ 2`, or `r=1, u=3`). The audit says "no countermodel up to n" there, which is correct as bounded evidence but is silent about the cap, since `searched_up_to` is the last exhausted size. The random sample shows the same: 9 of its 43 measured cases are `capped@n`; overall 55 of 176 measured cases were capped.

**Search cost per assignment.** From the earlier unskipped run: about 4 µs per assignment for unary-only vocabularies and 7 to 55 µs with a binary relation, because each assignment clones the relation tables into the environment.

## Verdict

**Mixed: the hypothesis is refuted as stated, with a narrow miss on time and a clear miss on coverage.**

1. Prediction 1 (every population case under 1 s): **refuted**, by one case (1157 ms; `u=2, r=1, k=3, qd=3`), and 79 of 80 pass. The refutation threshold was any case. The practical reading is that short arguments are fine, but the 1 s bound fails once three nested quantifiers are combined with a space of about 2^20 assignments.
2. Prediction 2 (certification dominates search where it takes at least 10 ms): **supported**, 50 of 52 cases (96%) against a threshold of 50%. Certification dominates in the small and medium range. Search dominates only above about 2^19 assignments.
3. The side predictions: the cap is hit at size 4 with two relations (supported; it is already hit at size 3), and my per-assignment estimate of 1 to 4 µs was **too optimistic** for relations (7 to 55 µs observed), which moves the exhaustive 1 s wall from about 2^18 down to about 2^16 to 2^18 for those vocabularies.
4. Not covered by the hypothesis but more important: the population as defined (certified countermodel exists) hides that 12 of 74 known-invalid designed arguments get no countermodel at all because of the cap. Practical for tiny arguments, not for the arguments with relations that Canon is aimed at (accessibility, ordering), where two binary relations at size 3 or one at size 4 is the limit.

### Recommendations (for ROADMAP / ADR 0006 follow-up)

* **Search backend.** A SAT/SMT-backed finite model finder (Kodkod, Mace4 or Nitpick style, see the prior-art notes) is needed once a vocabulary has more than one binary relation at size 3, or any relation at size 4 with extra parameters; brute force is out of reach at about 2^22 assignments and the cap makes it silent. The kernel certificate step stays: the SAT model is only a candidate to certify.
* **Search constant factor.** Before SAT, the brute-force loop clones `Val::F` tables into a fresh `env` per assignment (4 to 55 µs); an incremental odometer that updates only the changed parameter, with premise-level pruning (evaluate premises that mention only the first parameters early), should give a 5 to 20x constant factor and push the practical wall to about 2^24.
* **Certification.** Certification dominates for small searches. `Logic::eval` expands quantifiers over the domain with a 1.7 ms floor and 6 to 14x growth per two extra quantifier levels. Options: cache subterm evaluation across premises that share the instantiated parameters; use a single combined eval of the conjunction; or certify quantifiers by a derived rule (instantiate-and-fold over a finite type) rather than rewriting. It is the right cost center to optimize for the first 100 ms to 1 s of the budget.
* **Reporting.** `Outcome::NoModel` should carry whether the cap was hit and at which size (here `searched_up_to` hides it). The report should say "search capped at size n" rather than "no countermodel up to n".
* **Symmetry.** Constants and domain elements are interchangeable; fixing the first constant to `dom_0` divides search by `n` per constant and would help the designed `k` family directly.
* **Open.** The `search` versus `cert` split here is an upper bound on search (`total - cert`, with `cert` re-measured through `Logic::eval`); a clean number needs a timer hook in `canon-audit` itself, which this experiment did not touch.

## Reproduce

```
CARGO_TARGET_DIR=target/x1 cargo run --release -p canon-audit --example x1_scaling
```

## Follow-up (2026-12-03, main agent)

Recommendation "make `NoModel` say that the cap was hit" is done. `Outcome::NoModel` now carries `capped_at: Option<usize>`, the domain size at which the search stopped because the assignments exceeded `MAX_ASSIGNMENTS`. `canon check` prints it on undecided claims. Test: `no_model_reports_when_the_assignment_cap_stopped_the_search` (two relations and three constants give `searched_up_to: 2, capped_at: Some(3)`). The other recommendations (SAT-backed search; cheaper search loop and certification) are open in the ROADMAP.
