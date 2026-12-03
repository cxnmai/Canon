# X2: a scope-enumerating controlled-English fragment

Status: supported (see Verdict).

## Hypothesis

A small controlled-English fragment (proper names, common nouns, intransitive and transitive verbs, `every/some/no`, `not`, `must/may`, `if ... then`, `and/or`, `knows that`) whose parser enumerates all scope readings of each sentence has these properties:

1. It yields at most 4 readings on typical argument sentences.
2. It includes the readings that the literature identifies for the example sentences below.
3. Unambiguous sentences get exactly one reading.

The enumeration is over operator orderings (quantifiers, negation, modal, disjunction), with a clause-internal constraint set and two scope islands (`if`-clauses are separate; `that`-clauses are separate), plus one cross-clause move: a modal in the consequent of a conditional may take scope over the whole conditional.

## Prediction (pre-registered)

Corpus: 26 sentences, 13 from the literature, 13 unambiguous controls. Configuration "Free+FC" = all permissible orderings plus the free-choice strengthening of `may (A or B)`.

- **P1 (count bound).** Every sentence of the corpus that has at most two scope bearers (quantifier, `not`, modal, disjunction, not counting the conditional) has at most 4 readings. Refuted if any such sentence has 5 or more.
- **P2 (coverage).** 100% of the literature readings listed in the tests are produced. Refuted if even one is missing.
- **P3 (controls).** 100% of the 13 controls get exactly 1 reading. Refuted if any gets 0 or 2+.
- **P4 (explosion).** At least one sentence with three or more scope bearers exceeds 4 readings, in particular `every employee may enter or wait` (quantifier, modal, disjunction) will have 5 to 9 readings in Free+FC. Refuted (in the good direction) if every 3-bearer sentence stays at 4 or fewer.
- **P5 (restriction).** Restricting to surface order (one ordering per clause, no modal raising) gives exactly 1 reading per sentence before free choice and at most 2 with it, and loses at least 3 of the literature readings. Refuted if surface order loses fewer than 3.

Overall hypothesis is **supported** only if P1, P2, P3 hold; P4 and P5 characterise the cost.

## Method

Code: `crates/lab/src/cnl_proto.rs` (std only, untrusted). Tests and corpus checks: `crates/lab/tests/cnl_proto.rs`. Command:

```
CARGO_TARGET_DIR=target/x2 cargo test --release -p canon-lab --test cnl_proto
```

Machine: AMD Ryzen AI 7 PRO 350, Linux x86-64, release profile (run time is below 1 ms for the whole corpus, so no timing is reported).

**Grammar.** Names (`John Mary God you tea coffee`), nouns (`student employee man woman teacher book`), verbs (`sin pass fail enter wait sleep` intransitive; `love have read see` transitive; `knows that S`), determiners `every/each/some/a/an/no`, pronouns `everyone/someone/no one`, `not` (after `must/may` or `did/does/do`), `must/may`, `if A, B` / `if A then B`, clause `and`/`or`, NP `or` (names) and VP `or` (verbs of equal arity).

**Underspecified form.** A clause is a list of *scope bearers* in surface order (quantifier NP, `not`, modal, disjunction of names or verbs) plus a core atom that refers to the bearers by slot (a Cooper-storage-like arrangement where storing a quantifier is leaving it in the list).

**Readings.** One reading per admissible permutation of the clause's bearers, built inside-out. Constraints and moves:

1. A modal that precedes `not` stays above it (`must not` is prohibition).
2. Adjacent bearers of the same commuting kind (`every,every`; `some,some`; `no,no`; `or,or`) are kept only in surface order, since the swap is logically equivalent. This is the "easy" deduplication; the final list is also deduplicated by structural equality of the formula tree.
3. `if`-antecedent, `if`-consequent, each `and`/`or` clause and each `that`-clause are scope islands (no quantifier leaves them).
4. A modal in the consequent of a conditional may also scope over the whole conditional (`must (A -> B)`), the necessity-of-the-consequence reading of the fatalism premise.
5. Free choice (optional flag `FC`): `may (A or B)` additionally gives `may A and may B`.

Configurations: **Free+FC** (all of the above), **Free** (no FC), **Surface** (identity order, no modal raising), **Surface+FC**.

**Output.** Canon core notation with worlds as sort `'w` (`must P` at `w` is `! v. r w v ==> P v`; `may P` is `? v. r w v /\ P v`; `knows` is a constant `'w -> 'e -> ('w -> bool) -> bool` applied to a lambda), and a compact readable form used in the tests. The emitted core strings were checked for balanced parentheses only; they were **not** parsed by `canon-logic` (the lab crate does not depend on it).

**Corpus** (26 sentences: 13 literature, 13 controls; list in `CORPUS`). Literature items and sources (cited from memory of the standard examples; I did not re-read the sources inside this experiment, so the claim "the literature identifies these readings" rests on their being textbook cases):

- fatalism, `if God knows that you sin, you must sin`: necessity of the consequence vs necessity of the consequent. https://plato.stanford.edu/entries/free-will-foreknowledge/ (the same example drives `crates/audit/examples/fatalism.rs`).
- `every student did not pass`, `someone loves everyone`, `every man loves some woman`, `some student must pass`, `no student passed or failed`, `John or Mary did not sleep`: quantifier / negation / disjunction scope ambiguity. https://en.wikipedia.org/wiki/Scope_(formal_semantics)
- `you may have tea or coffee`, `every employee may enter or wait`: free-choice permission. https://en.wikipedia.org/wiki/Free_choice_inference and https://plato.stanford.edu/entries/logic-deontic/
- `John must not sleep`, `every employee must not enter`, `every man must love some woman`, `if every man sleeps then John must wait`: modal/negation/quantifier interaction and modal scope over conditionals (Iatridou and Zeijlstra 2013, "Negation, polarity and deontic modals"; Kratzer on conditionals as restrictors; no URL fetched).

The 13 controls have no scope bearer, or one bearer, so no ordering choice.

## Result

Raw counts of distinct readings (`reading_counts` test). "Bearers" = scope bearers in the busiest clause.

| # | Sentence | Src | Bearers | Free+FC | Free | Surface+FC | Surface |
|---|---|---|---|---|---|---|---|
| 1 | if God knows that you sin, you must sin | lit | 1 | 2 | 2 | 1 | 1 |
| 2 | every student did not pass | lit | 2 | 2 | 2 | 1 | 1 |
| 3 | someone loves everyone | lit | 2 | 2 | 2 | 1 | 1 |
| 4 | every man loves some woman | lit | 2 | 2 | 2 | 1 | 1 |
| 5 | you may have tea or coffee | lit | 2 | 3 | 2 | 2 | 1 |
| 6 | every employee may enter or wait | lit | 3 | **8** | 6 | 2 | 1 |
| 7 | every employee must not enter | lit | 3 | 3 | 3 | 1 | 1 |
| 8 | some student must pass | lit | 2 | 2 | 2 | 1 | 1 |
| 9 | John must not sleep | lit | 2 | 1 | 1 | 1 | 1 |
| 10 | no student passed or failed | lit | 2 | 2 | 2 | 1 | 1 |
| 11 | if every man sleeps then John must wait | lit | 2 | 2 | 2 | 1 | 1 |
| 12 | every man must love some woman | lit | 3 | **6** | 6 | 1 | 1 |
| 13 | John or Mary did not sleep | lit | 2 | 2 | 2 | 1 | 1 |
| 14-26 | 13 controls (`John sleeps`, `every student passed`, `no student passed`, `John loves Mary`, `John did not pass`, `you must sin`, `if John sleeps then Mary waits`, `John sleeps and Mary waits`, `John sleeps or Mary waits`, `God knows that you sin`, `every student loves John`, `John loves some woman`, `someone sleeps`) | ctl | 0-1 | 1 | 1 | 1 | 1 |

Summary under Free+FC: literature sentences have 1 to 8 readings (median 2); 11 of 13 have at most 3, 2 of 13 exceed 4 (#6 with 8, #12 with 6); all 13 controls have exactly 1. Sentences with at most 2 bearers: maximum 3 (#5). Sentences with 3 bearers: 8, 3, 6. Under Surface, all 26 sentences have 1 reading; with FC the two disjunctive modal sentences have 2.

Coverage: every expected reading asserted in the tests is produced (fatalism A and B; `all>not` and `not>all`; `some>all` and `all>some`; `may(A|B)`, `may A | may B`, `may A & may B`; `all>may>or`, `may>all>or` for the employee sentence). Under Surface, the box-over-conditional fatalism reading is lost, as are readings in 12 of the 13 literature sentences (every one except #9).

Where it explodes: with $b$ bearers the count is up to $b!$ (halved or worse by the modal-over-`not` constraint and commutation), so three bearers already give 6, four give up to 24. The two cases here are quantifier + modal + disjunction (#6, 8 readings with FC) and two quantifiers + modal (#12, 6). A quantifier-modal sentence like #6 also shows that FC multiplies the count: 6 base readings, 2 more from FC.

Not tested: de re/de dicto readings of quantifiers inside `knows that` (islands make counts lower than the real ambiguity), cumulative/collective readings, plural and mass nouns, `may not`, `or` with `not` inside VP.

## Verdict

- P1 (at most 4 readings for at most 2 bearers): **supported** (max 3).
- P2 (coverage of the listed readings): **supported**, with the caveat that the expected readings were chosen by the experimenter from textbook cases, so a missing reading outside my list would not have been noticed.
- P3 (controls exactly 1): **supported** (13/13).
- P4 (explosion at 3 bearers): **supported** (8 and 6 readings).
- P5 (surface order is 1 reading, loses at least 3): **supported** (lost readings in 12 of 13; one reading everywhere without FC).

The headline hypothesis ("few readings, at most 4 on typical sentences, includes the literature readings, controls get one") is **supported for the fragment as built**, with the stated limits: "typical" has to mean at most two scope bearers; with a modal and two other bearers the count exceeds 4.

## Consequences for M5 (controlled English)

1. Do not make the parser enumerate silently. Enumerating is cheap (sub-millisecond) but the reader cannot choose among 6 to 8 readings. The count should be an output: a sentence with more than one reading is reported with all of them (Canon formulas) for the author to choose, and a surface-order policy is the default when the author does not say otherwise.
2. A hybrid works on this data: default to Surface order (1 reading), and require an explicit marker (a bracketed scope annotation or a rewrite such as `it is not the case that every student passed`) only for the readings that differ. The cost is concrete: surface order alone loses the second reading in 12 of 13 literature sentences, including both fatalism readings, so the fatalism case is exactly one where the author must be able to select the box-over-conditional reading (`necessarily, if ... then ...`).
3. Treat free choice as a separate, explicit choice (`may A and may B` vs `may (A or B)`), not as a scope reading. It added a reading to 2 of 2 disjunctive-modal sentences.
4. Limit bearers per clause in the controlled fragment (e.g. at most 2 among quantifier/not/modal/disjunction, or require an explicit scope marker beyond that). With at most 2 bearers every corpus sentence is within 3 readings; the three 3-bearer sentences (3, 6 and 8 readings) are exactly the ones the rule flags.
5. Treat `that`-clauses as islands in the fragment and give de re reading a syntax of its own (not tested here).
6. M5 should parse every emitted reading with `canon-logic`; this prototype only checked the output for balanced parentheses.

## Follow-up (2026-12-03): do the emitted readings parse?

The original run only checked balanced parentheses. Test `every_core_reading_parses_as_a_bool_term` now parses every emitted core-notation reading with `canon_logic::Logic::new_classical()?.parse` (`canon-logic` is a dev-dependency of `canon-lab` only) and asserts the term has type `bool`. It covers all 26 sentences under Free+FC (50 readings) and Surface+FC (28 readings), 78 strings in total.

| | parsed as bool | failed |
|---|---|---|
| Before (parentheses check only) | not measured | not measured |
| After the parse test | 78 / 78 | 0 |

No emitter change was needed: the first run of the test passed. The caveat in Method ("not parsed by `canon-logic`") is closed. This establishes well-formedness only, not that each formula says what the sentence means; that check remains the tests' compact-form assertions.
