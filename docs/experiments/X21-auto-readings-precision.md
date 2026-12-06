# X21. Precision of automatic readings on fresh arguments

- Date: 2026-12-05 (registered before any X21 translation or run)
- Owner: main agent
- Data: the 40 excerpts of X19 and X20 (`x19/excerpts.md`, `x20/excerpts.md`). These are real published arguments that X10's generators and its post-hoc converse filter never saw.

## Background
X10 found that Canon's automatic readings recover closed-world and scope diagnoses that blind translators miss. It then dropped converse readings on proved claims, a filter chosen *after* seeing the data, and noted: "A fresh test set is needed to estimate precision." Every flag a reader has to check costs attention, so precision decides whether `AUTO-READINGS` earns its place in the default report.

## Hypothesis
On fresh deductive formalizations of real arguments, most readings Canon flags (variants of one premise that change a certified verdict) are readings a careful reader could take the source sentence to have.

## Method (fixed now)
- **Translator** (fresh agent; sees the excerpts only): formalizes each of the 40 excerpts **deductively**, following `x21/PROTOCOL-translator.md`:
  - premises are the reasons the text gives;
  - the goal is `question Conclusion: …` (no rules, objections or `background`);
  - one file per item, `x21/formal/{X19,X20}-Q##.cn`.
- **Canon** runs `canon check` on each file, unchanged. Every `AUTO-READINGS` entry is one flag.
- **Decoys:** for each flagged premise, the harness also builds one wrong reading. If the premise is a quantified or plain conditional, the decoy negates its consequent; otherwise it negates the whole premise. Its English comes from Canon's verbalizer, as for real flags.
- **Judge** (fresh agent; blind to which items are flags and which are decoys; shuffled with seed 21): for each item it gets the excerpt, the premise as the translator wrote it (English), and one alternative reading (English). It answers `yes` if a careful reader could reasonably take the source sentence to mean the alternative, or the text leaves the difference open; otherwise `no`.
- **Scoring:** `x21/harness.py score`.

## Predictions
1. **Precision:** judge `yes` on **≥ 60%** of flags. Refuted if < 40%.
2. **Judge validity:** judge `yes` on ≤ 20% of decoys. If it is above 20%, P1 is reported as uninterpretable, not as supported or refuted.
3. **Burden:** at most **half** the files (≤ 20/40) carry any flag; the median number of flags per flagged file is ≤ 2.
4. **By generator (exploratory):** precision of two-way, converse (on refuted claims), scope and quantifier-order flags, reported separately.

## Caveats known in advance
- The same model family plays every role.
- The excerpts were chosen for defeasible arguments (and term shifts), not for conditional or scope structure, so few flags may occur. If fewer than 10 flags occur in total, the precision estimate is reported as underpowered.

## Result (2026-12-05)
- **The translation:** 40 deductive files, all parsed on the first run, none edited afterwards.
  - Verdicts: 8 proved, 31 refuted, 1 undecided (X20-Q14). The premises contain 47 conditionals in core notation, plus English general statements in 4 files.
- **AUTO-READINGS fired on 0 of 40 files.** No variant of any premise changed any certified verdict, so there were 0 flags and 0 decoys, and no judge was needed.

| Prediction | Result | |
|---|---|---|
| P1 precision ≥ 60% | no flags | **underpowered** (registered rule: fewer than 10 flags) |
| P2 decoy yes ≤ 20% | no decoys | not applicable |
| P3 burden ≤ 20/40 files flagged | 0/40 | holds, trivially |
| P4 by generator | none fired | – |

**Verdict: underpowered; precision remains unmeasured.** The informative finding is the firing rate. On fresh real arguments, automatic readings fired on 0/40 files here, as structural readings did on 0/30 in X12. Their X10 successes were on arguments built around a scope or closed-world choice. On ordinary published arguments the missing step is rarely the converse or the two-way version of a stated premise, so these generators stay silent. They cost a reader nothing, and on this evidence they catch little outside their target cases. No change to the default report.

**By-product (automation):** X20-Q14 was the first undecided deductive verdict on a real file. Its goal has an existential inside the antecedent of an implication (`! y. (? x. parent x y /\ alien x) /\ born y ==> citizen y`, from Binney's universal premise). This is the ROADMAP's open "quantifiers below connectives" gap. `Logic::prove` now proves such goals by introduction: strip the universals, assume the antecedent's conjuncts, prove the consequent, then discharge and generalize, all as kernel rules. X20-Q14 is now proved from exactly the Binney premise.
- **Tests:** logic `quantifier_in_goal_antecedent`, covering this case, a universal in the antecedent, and a non-entailment that must not be proved.
- **No stored verdict changed:** checked against X15, X16 and X18 `runs.tsv` (apart from R15's known erratum), X17's stored statuses, and both arms of X19 and X20.
