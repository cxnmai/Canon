# X8. Making interpretive choices explicit: readings recover what blind translation missed

- Date: 2026-12-03
- Owner: main agent (design, scoring). Translator: a *fresh* subagent, blind as in X6 (it sees `x6/arguments.md` and the format docs only). The X6 translator is not reused because it saw Canon's verdicts.
- Builds on [X6](X6-blind-formalization.md). In X6, 3 of the 4 misses came from interpretive choices (A3 equivocation, A6 closed-world exception, A7 scope) that the translator recorded only in prose.

## Hypothesis
If the translator must declare every reading it considers as tagged premises (`premise L [R]: …`), and claims are checked under each reading (`question`), then Canon flags the interpretation-sensitive arguments. The sourced diagnosis then appears as one of the per-reading verdicts. The cost is a modest number of readings.

## Prediction (registered before the translator runs)
- **Recovered:** at least 2 of A3, A6, A7. Refuted if fewer than 2. An argument counts as recovered if the file declares at least 2 readings, Canon prints INTERPRETATION-SENSITIVE, and one reading's verdict is the sourced diagnosis:
  - A3: a reading where "desirable" ≠ "desired" and the claim does not follow.
  - A6: a reading where it follows (exclusion only if P) and one where it does not.
  - A7: a wide-scope reading that is refuted.
- **No regression:** A1, A2, A5, A8 keep their X6 verdicts, and A4 matches with the current prover. At most 1 regression.
- **Cost:** at most 3 readings per argument on average, and at most 2 arguments marked sensitive that the sources do not treat as ambiguous (spurious flags).

## Method
1. The fresh translator gets `x6/arguments.md` and the `canon check` format docs (which now describe `premise L [R]`, `question`, `from`, `def`). It must write `x8/translations/A*.cn` with one `question` per argument's conclusion, and declare every reading it considered as tagged premises. It may run `canon check` only to fix syntax.
2. The main agent runs `canon check` and scores against research 08 using the criteria above.

## Result
The fresh blind translator declared readings in 6 of 8 files. All files ran first time (0 syntax fixes). One post-run edit to A1 is disclosed in its NOTES.md: it removed three premises the text does not assert. Canon on 2026-12-03:

| Arg | Readings | Canon | Score |
|---|---|---|---|
| A1 | [observable] [occurrence] [implicit] | `~newton` does not follow under any reading | no regression |
| A2 | [stated] [implicit] | INTERPRETATION-SENSITIVE: follows only with the implicit premise `pow ==> lawful` | no regression; the enthymeme's hidden premise surfaces as a reading |
| A3 | [sufficient] [necessary] [both] (direction of "the only proof…") | INTERPRETATION-SENSITIVE: fails under [necessary] | **not recovered** by the registered criterion: the readings split the direction of the bridge premise, not the equivocation on "desirable" the diagnosis names. Flagged, but for a different ambiguity |
| A4 | [outsider] [member] | does not follow under either reading (1-element countermodels) | **regression**: "do not shave themselves" became a separate predicate `shavesself x`, not `shaves x x`. That destroys the paradox, and no reading can detect it |
| A5 | — | follows; inconsistency certified (as X6) | no regression |
| A6 | [sufficient] [exact] | INTERPRETATION-SENSITIVE: does not follow one-way; follows with the exact reading | **recovered** |
| A7 | [wide] [narrow] | INTERPRETATION-SENSITIVE: wide refuted (2-world countermodel), narrow follows | **recovered** |
| A8 | — | does not follow (2 elements) | no regression |

- Recovered: 2 of 3 (A6, A7); predicted ≥ 2.
- Regressions: 1 (A4); predicted ≤ 1.
- Readings per argument: 16/8 = 2.0 (counting 1 for a file without readings); predicted ≤ 3.
- Spurious flags: 0. The four flagged arguments (A2, A3, A6, A7) are all ones the sources treat as turning on interpretation; predicted ≤ 2.

## Verdict
**Supported.** Declaring readings turns silent interpretive choices into visible INTERPRETATION-SENSITIVE verdicts. In two cases (A6, A7) it recovered exactly the sourced diagnosis; in a third (A2) it surfaced the hidden premise.

Two limits are now clear:
- **Readings only cover ambiguities the translator notices** (A3: it found a different ambiguity from the one the literature names).
- **A loss of logical form is invisible to readings** (A4: a reflexive relation flattened into an unrelated predicate). The formalization is internally fine; it just is not the argument.

Post-hoc observation (not a result): across X6 and X8 the two independent translations reach *different* verdicts on A3, A4, A6, A7 (and partly A2), exactly the arguments with fidelity problems, and agree on A1, A5, A8, where Canon matched the diagnosis. That motivates a pre-registered test of verdict disagreement between independent translations as a fidelity signal: [X9](X9-translation-disagreement.md).
