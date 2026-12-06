# X20. Equivocation objections: does an attackable form let an objector catch a shifting word?

- Date: 2026-12-05 (registered before any X20 data was collected)
- Owner: main agent
- Data: 20 **fresh** real arguments (`x20/arguments.md`): 10 term-shift items (a published critic by another author says a named word shifts meaning) and 10 controls (other diagnoses). None from X12–X19 or the corpus. Collected by a separate agent, with the X19 collection brief.

## Background
In X19, Canon listed the shifting word in 9/10 items (5/10 as a word of its own), but an objector shown the list did no better than one without it (4/10 each). The objector had no line it could write to raise the problem. Canon now has one: `equivocation O: word in A and B`, which defeats the argument through an attackable `Same(word)` link, and the same-meaning checklist offers that line (ADR 0015 amendment, 2026-12-05).

## Hypothesis
With the equivocation form and a checklist that offers it, an objector states the critic's point on term-shift items more often than one without them, at little cost on controls.

## Method (fixed now)
- **Translator** (fresh agent): the X19 protocol and scheme library v3 (same as X19, copied to `x20/schemes.md`). One addition: *the word a definition, statute or criterion classifies by must be declared as its own `property` or `individual`, not hidden inside a sentence symbol.* Both arms share this translation.
- **Objectors** (two fresh agents, the X19 protocol with labels `O1`, `O2`, …):
  - **A:** Canon's full output, including the same-meaning section and checklist, and the extra form 5, `equivocation On: word in A and B`.
  - **B:** Canon's output without the same-meaning section and without form 5, as X19 arm B.
- **Judge** (fresh agent, blind to arm and category): the X19 rubric (`yes` / `partly` / `no`) plus X19's Part 2 (is the critic's word among the listed words). Equivocation objections are shown to the judge in English ("'is a law' means one thing in Every and another in GoodLaw").
- **Scoring** by `x20/harness.py score`. I score P1 before the judge runs.

## Predictions
1. **Strict recall:** the critic's term is its own symbol (a property, relation or individual whose gloss contains the term) among Canon's pivots in **≥ 7/10** term-shift items. Refuted if ≤ 4/10. X19: 5/10.
2. **Arm A, term-shift:** judge `yes`/`partly` **≥ 6/10**, and `yes` ≥ 3/10. Refuted if `yes`/`partly` ≤ 4/10, X19's level.
3. **The form helps:** arm A's term-shift `yes`/`partly` count exceeds arm B's by **≥ 2**. Refuted if A ≤ B.
4. **Cost on controls:** arm A raises equivocation objections on **≤ 2/10** controls, and its control `yes`/`partly` count is at least arm B's minus 1. Refuted if equivocation objections appear on ≥ 5/10 controls.
5. **Effect in Canon (exploratory):** on term-shift items, how often an arm-A equivocation objection changes the verdict to rejected.

## Caveats known in advance
- The same model family plays every role.
- 10 items per group: one item is 10 points.
- Arm A differs from B in two ways (the form and the checklist that offers it). X20 tests the pair, not each part.

## P1, scored before the objectors ran (2026-12-05)
- **Strict recall: 5/10**, on Q08 `nothing`, Q09 `creates_privacy`, Q10 `unemployed`, Q14 `subject` and Q20 `ordinary_cw`. Not met and not refuted. Median pivots: 5.
- **Misses:**
  - Q02 (cuts), Q05 (bankrupt) and Q07 (probability): the word sits inside sentence symbols, so these are loose hits only.
  - Q11: the translator's classifying word was "economic", while the critic's term is "commerce".
  - Q03: "coercion" occurs once, as "coerce". The translator classified by "establishes".

## Result (2026-12-05)
Artifacts: `x20/translated/`, `x20/arm-A/`, `x20/arm-B/`, `x20/OBJECTIONS-{A,B}.md`, `x20/runs.tsv`, `x20/pivots.json`, `x20/judge.tsv`, `x20/judge-p1.tsv`, `x20/hidden/map.json`; computed by `harness.py score`.

| Prediction | Result | |
|---|---|---|
| P1 strict recall ≥ 7/10 | **5/10** (judge on the loose criterion: 8/10) | not met, not refuted |
| P2 arm A term-shift yes/partly ≥ 6/10, yes ≥ 3/10 | **6/10, yes 3/10** | holds, at threshold |
| P3 arm A − arm B ≥ 2 | **6 − 6 = 0** | **refuted** |
| P4 equivocations on ≤ 2/10 controls; control match ≥ B − 1 | 1/10 (Q15); controls A 8/10, B 7/10 | holds |
| P5 verdict change (exploratory) | the one term-shift equivocation (Q08, Krauss on "nothing") changed accepted → rejected | |

- **Per item:** the arms tie on every term-shift item (yes: Q08, Q10, Q20; partly: Q03, Q05, Q11; no: Q02, Q07, Q09, Q14). The only difference is a control: Q15 (Mackie), where arm A's equivocation, from "logically possible" to "God could have made", was judged `partly` against Plantinga's critique and arm B got `no`.
- **How the term-shift matches came about:** both arms matched through S9's definition questions (`misfit`, `contested_def`), or by denying a premise (Q05, "going bankrupt"). Arm A used the equivocation form on 2 of 20 items.

## Verdict
**P3 refuted again.** With S9 in the scheme library, an objector catches the same term shifts with or without the equivocation form: 6/10 in both arms here, 4/10 in both arms in X19. The form works as designed: when used, it states the shift precisely and Canon defeats the argument through it (Q08), with no false alarms on controls. But it adds no detection.

Across X19 and X20, the term-shift catches came from the definition questions ("does the case fit the definition?", "is the definition contested?"). X20's higher level than X19 (6 vs 4) holds in both arms, so it is not due to the form. It may come from the translator's added instruction, from different items, or from noise.

Changes:
- Keep the equivocation form and the pivot list. They are cheap, correct, and the form gives an exact, attackable statement of an equivocation.
- Stop building detection aids for equivocation. The remaining misses (Q02 "cuts", Q07 "probability", Q09 "privacy", Q14 "subject to the jurisdiction") are interpretive judgements that no scheme question made the objector raise.
- ROADMAP: equivocation closed; next priorities move on.

## Deviations
- **Objector B, Q16 (a control):** the reason cites memory ("I recall the result was later traced to a fault"), against the protocol. B was judged `no` there, so it does not affect the scores.
- **Judge:** its first reads cut long lines at 768 bytes. I asked it to re-read every packet in full before I looked at any score. It reported no change to any row.
