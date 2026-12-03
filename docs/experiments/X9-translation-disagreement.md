# X9. Do independent translations disagree exactly where fidelity fails?

- Date: 2026-12-03
- Owner: main agent. Translators: three *fresh* blind subagents (T1, T2, T3) with the X6 instructions (no readings), each working alone.
- Motivation: a post-hoc observation in [X8](X8-translator-readings.md). The X6 and X8 translations disagreed on exactly the arguments with fidelity problems. Post-hoc patterns are cheap, so this experiment tests the pattern on new data.

## Hypothesis
For each argument, run Canon on k = 3 independent blind translations. Verdict disagreement among them is a usable fidelity signal:
- **disagreement** indicates that at least one translation's verdict contradicts the sourced diagnosis;
- **unanimity** indicates the common verdict matches it.

This is the redundancy idea behind AWS's `TRANSLATION_AMBIGUOUS` check (research 07), applied to *certified* verdicts instead of raw translations.

## Verdict categories
- `follows` (proved, premises not inconsistent);
- `vacuous` (proved, with certified inconsistency in the declared premises);
- `fails` (certified countermodel);
- `undecided`.

The diagnosis verdict per argument, from research 08 and fixed now:

| A1 | A2 | A3 | A4 | A5 | A6 | A7 | A8 |
|---|---|---|---|---|---|---|---|
| fails | fails | fails (equivocation) | vacuous | vacuous (inconsistent) | follows (closed-world reading) | fails (wide scope) | fails |

## Prediction (registered before the translators run)
1. **Agreement on the safe arguments:** on A1, A5, A8 (no interpretive trap), all 3 verdicts agree in at least 2 of the 3 arguments.
2. **Disagreement on the traps:** on A2, A3, A4, A6, A7, the verdicts disagree in at least 3 of the 5.
3. **Signal quality:** take "disagreement" as a prediction that some translation mismatches the diagnosis. Over the 8 arguments, at least 6 of 8 are classified correctly. Refuted if 4 or fewer.
4. **Unanimous verdicts:** when all 3 agree, the common verdict matches the diagnosis in at least 80% of those arguments.

## Method
The three translators receive exactly the X6 inputs (`x6/arguments.md`, the format docs). Each writes `x9/T{1,2,3}/A*.cn`. The main agent runs `canon check` on all 24 files, maps each to a verdict category, and scores.

## Result
Three fresh blind translators (same subagent model, claude-sonnet-5-5) each formalized A1–A8. Deviations, disclosed:
- Two translators first failed with an API rate-limit error. Each was asked to retry with the same instructions; T1 reported its files were already complete from the first attempt.
- T2 removed an unstated premise from A1 before finishing.
- All three needed one syntax fix in A4 (`<=>` is not an operator).

Scored by `x9/score.py` (written before the data):

| Arg | T1 | T2 | T3 | Diagnosis | Disagree | Some mismatch | Signal correct |
|---|---|---|---|---|---|---|---|
| A1 | fails | fails | fails | fails | no | no | yes |
| A2 | fails | fails | fails | fails | no | no | yes |
| A3 | follows | follows | follows | fails | no | **yes** | no |
| A4 | vacuous | vacuous | vacuous | vacuous | no | no | yes |
| A5 | vacuous | vacuous | vacuous | vacuous | no | no | yes |
| A6 | fails | fails | fails | follows | no | **yes** | no |
| A7 | follows | follows | follows | fails | no | **yes** | no |
| A8 | fails | fails | fails | fails | no | no | yes |

- P1 (safe arguments unanimous): 3/3. Predicted ≥ 2: **holds**.
- P2 (disagreement on traps): **0/5**. Predicted ≥ 3: **refuted**.
- P3 (signal correct): 5/8. Predicted ≥ 6; the refutation line was ≤ 4: **not met, not formally refuted**.
- P4 (unanimous verdicts match the diagnosis): **5/8 = 62%**. Predicted ≥ 80%: **refuted**.

## Verdict
**Refuted.** Verdict disagreement among independent translations by the *same* model is not a fidelity signal here. The three translations agree on every argument, including three where all three are wrong (A3 equivocation, A6 closed-world exception, A7 scope). The model's interpretive choices are correlated: each time it takes the surface-literal reading (desire suffices for desirability; the exclusion one-way; necessity on the consequent).

What this changes:
- **Unanimity of redundant translations is not evidence of fidelity.** This bears on redundancy-based checks such as AWS's `TRANSLATION_AMBIGUOUS` (research 07), at least when one model family supplies all translators. *Speculation, untested:* translators from different model families or with different prompts may decorrelate.
- The X8 observation that motivated this test (X6 and X8 disagreeing) is explained by the *instruction* difference (declare readings), not by sampling independence.
- Combined with X8: **eliciting readings explicitly recovered 2 of the 3 diagnoses that unanimous redundant translation missed.** Canon's design choice, readings with interpretation-sensitivity checked by the kernel, is supported over majority-vote redundancy.
- A4 matched in all three translations here: all used `shaves x x`. The X8 regression (a flattened reflexive) was a one-off choice of that translator.
