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
Pending.

## Verdict
Pending.
