# X18. The full pipeline on real arguments, scored against expert critiques

- Date: 2026-12-04 (registered before any X18 formalization)
- Owner: main agent
- Data: the 30 X12 arguments (`x12/excerpts.md`) with their published critiques (`x12/arguments.md`). **Not fresh** (X12–X15 used them). Recall bias is possible but bounded: X16 found X15's match rate was not mainly recall.

## What changes from X15
- **Scheme library v2** (`x18/schemes.md`): adds S8, probabilistic evidence. Its questions are derived from sourced principles (RSS 2001, Gigerenzer & Edwards 2003, ASA 2016) and labelled as derived.
- **A fresh translator** with v2, allowed one rule per independent line of support.
- **The objector** may use `objection L against R: E`; objections go before the goal.
- **A defender** answers or concedes each objection (X17 protocol).
- **Canon** has SAT-based search and reports per-objection lines of support and decisiveness.

## Method (fixed now)
Pipeline: translator → objector → defender → `canon check`, with staged snapshots and insert-only checks, as in the X17 harness. The judge sees:
- the excerpt;
- the critic's diagnosis;
- Canon's output, with objections in English and whether each was answered or conceded.

It does not see the category. It applies the X15 rubric (`yes` / `partly` / `no` / `quiet`). I score first, before reading the judge's scores.

## Predictions
Groups as in X15: sound (5), false-premise (7), gap (18).
1. Sound accepted ≥ 4/5.
2. Gap: judge `yes` or `partly` ≥ 50%; judge `yes` ≥ 33%. In X15 the judge's `yes` rate was 22%.
3. **Statistical items** R14, R16, R17, R18, whose critics name priors built into the analysis, a biased expected value, a transposed conditional, and an independence assumption: judge `yes` on ≥ 2/4. In X15 the judge said yes on R18 only.
4. Discrimination: the rejected-or-undecided rate on non-sound arguments is ≥ 40 points above that on sound ones.
5. Defender (exploratory): compare the share of `yes`-matching objections among answered vs conceded objections. Compare X17, where answered objections were 4/4 the persuasive point.

**Refutation:** sound accepted < 3/5, or gap `yes`/`partly` < 30%.

## Result (2026-12-04)
Artifacts:
- Formalizations: `x18/translated/`, `x18/objected/` and `x18/formal/`. The harness checked that each stage only inserted lines.
- Reasons: `x18/formal/{NOTES,OBJECTIONS,DEFENCE}.md`. Runs: `x18/runs.tsv` and `x18/objections.tsv`.
- Scores: `x18/scores-main.tsv` (mine, written before the judge's) and `x18/judge.tsv`, computed by `x18/score.py`.
- Process: the objector raised 21 objections on 19 arguments; the defender answered 7 and conceded 14.
- The judge reported that long packets were truncated in its viewer, so it re-read R09–R19 separately.

| Prediction | Judge | Main | X15 (judge) | |
|---|---|---|---|---|
| P1 sound accepted ≥ 4/5 | 4/5 | | 5/5 | holds |
| P2 gap yes/partly ≥ 50% | **12/18 = 67%** | 9/18 = 50% | 50% | holds |
| P2 gap yes ≥ 33% | **6/18 = 33%** | 5/18 = 28% | 22% | holds on the judge's scoring (exactly at threshold); fails on mine |
| P3 statistical items yes ≥ 2/4 | **3/4** (R14, R17, R18) | 2/4 | 1/4 | holds |
| P4 discrimination ≥ +40 points | 76% vs 20% = **+56** | | +76 | holds |

- **The sound argument rejected (R20, Cornfield) was a formalization failure.** The translator left the conditional's supposition unasserted, so there was no argument for the conclusion at all. No objection was involved.
- **P5 (exploratory) is uninformative.** The judge listed the objection related to the critic's point in almost every row, including `partly` rows: answered 7/7, conceded 13/14. Unlike X17, there is no contrast to read.

## Verdict
**Supported** on the judge's scoring. All five predictions hold, P2's `yes` rate exactly at its threshold. On my stricter scoring the `yes` rate (28%) misses.

Against X15, on the same 30 arguments, the full pipeline improved:
- **Gap match:** yes or partly from 50% to 67%, yes from 22% to 33%.
- **Statistical arguments:** 1/4 to 3/4. Scheme library v2's derived S8 questions supplied exactly the objections the critics made:
  - R18: independence;
  - R17: the base rate behind a transposed conditional;
  - R14: assumed priors.
- **Discrimination:** still clear (+56 points). It is lower than X15's +76 only because of R20's formalization failure.

**Caveats:**
1. Same data as X12–X15, so recall is possible. X16 bounded it but did not exclude it.
2. Same model family for every role.
3. One sound argument was lost to formalization: translation quality is now the main bottleneck on sound arguments.
4. Equivocation and ambiguity (R03, R04, R05, R25, R26) are still 0/5. No sourced critical question targets a term that shifts meaning, and the objector raised none.

## Erratum (2026-12-04)
R15 moves from undecided to rejected after an engine fix: its unopposed objection O2 ("the plan cannot practically be carried out") was shielded by the contradictory pair O1/D1 ([ADR 0015, amendment 2026-12-04](../decisions/0015-defeasible-layer-v1.md)). The other 29 statuses are unchanged. No score changes: R15 is a false-premise item, and P4 counts rejected and undecided alike.
