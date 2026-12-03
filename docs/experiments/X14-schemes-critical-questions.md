# X14. Do sourced critical questions let Canon accept good real arguments and catch bad ones?

- Date: 2026-12-04 (registered before the scheme library was written and before any formalization)
- Owner: main agent
- Data: the 30 X12 excerpts (`x12/excerpts.md`) with their critics' diagnoses (`x12/arguments.md`).
  - **Not fresh:** I have seen these arguments and diagnoses in X12 and X13.
  - Mitigation: the scheme library uses only critical-question lists taken from published sources (research 11, sections 1, 2 and 3.1, verified). No question is added or reworded with these arguments in mind.

## Motivation
X13 and X13b: as deductions, good real arguments have contestable steps, so a deductive checker either flags everything or hides real flaws. ADR 0015 added a defeasible layer. A presumptive rule with critical questions as exceptions can be **accepted** when the text (or plain background knowledge) answers its questions, and **rejected** when a question is answered against it.

## Method (fixed now)
1. **Scheme library** (`x14/schemes.md`), copied from research 11 with each source cited:
   - Position to Know, Expert Opinion, Analogy (Walton, Reed & Macagno 2008, via the quoting sources);
   - Sample, Causal, Policy (Song et al. 2014, Table 1);
   - Generalizing (Hample & Dai, ARSD questions).

   Each scheme is shown as premises ⇒ conclusion, followed by its numbered critical questions.
2. **Blind translator** (fresh subagent). Input: `x12/excerpts.md`, `x14/schemes.md` and `x14/PROTOCOL.md` only. For each argument it:
   - picks the one scheme the excerpt uses, or "deductive" if none fits;
   - writes the stated reasons as `premise`s;
   - writes the scheme instance as a `rule`;
   - writes every critical question of that scheme as an `unless` exception: a statement that is true when the question is answered *against* the argument;
   - then, per question: if the excerpt answers it, states that as a premise. If plain, uncontroversial background knowledge answers it, adds a `background` line and gives the reason in NOTES. Otherwise leaves it open.
   - writes the goal `assess Conclusion: …`.

   The translator never sees critiques, categories, or X12/X13 outputs.
3. **Run** `canon check`. Per argument, record:
   - the status: accepted / rejected / undecided;
   - the standing exceptions;
   - the answered exceptions;
   - the defeating exceptions (those proved).
4. **Blind judge** (fresh subagent). Sees the excerpt, the critic's diagnosis and Canon's output, but not the category. It answers:

   > Does Canon's output identify the critic's weak point?
   > - `yes`: an exception that *defeats* the argument (or makes it undecided) is the critic's point;
   > - `partly`: a *standing* (open) exception is the critic's point, or a defeat names a related but different point;
   > - `no`;
   > - `quiet`: accepted with no standing exception relevant to the critic.

   I also score every argument myself, before reading the judge's scores.

## Predictions
Controls are the 12 sound and false-premise arguments. Gap arguments are the 18 others (hidden-premise, ambiguity, invalid-form, equivocation).
1. **Controls accepted** (with or without standing exceptions): ≥ 60% (X12: 25% even counted generously).
2. **Sound controls accepted:** ≥ 4/5.
3. **Gap arguments, judge `yes` or `partly`:** ≥ 50%.
4. **False alarms:** controls rejected ≤ 3/12.
5. **Discrimination:** the share rejected or undecided is ≥ 25 percentage points higher on gap arguments than on controls.
6. **`yes` (a defeat naming the critic's point):** ≥ 25% of gap arguments. A lower rate means the matches come only from listing open questions, which is weak evidence.

**Refutation:** the hypothesis is refuted if (1) < 40% or (3) < 30%.

## Result (2026-12-04)
- Formalizations: `x14/formal/` (scheme choices in NOTES). The translator made no post-first-run edits and used **no `background` lines**. It answered 8 critical questions from the excerpts and left all others open. 13/30 were written as deductive (D).
- Canon output: `x14/runs.tsv` and `x14/packets/`. Scores: `x14/scores-main.tsv` (mine, before the judge's) and `x14/judge.tsv`. Computed by `x14/score.py`.

| Prediction | Observed | |
|---|---|---|
| P1 controls accepted ≥ 60% | 12/12 | holds |
| P2 sound accepted ≥ 4/5 | 5/5 | holds |
| P3 gap yes/partly ≥ 50% (refuted < 30%) | judge 4/18 = 22%; main 5/18 = 28% | **fails; refutation line crossed** |
| P4 controls rejected ≤ 3 | 0 | holds |
| P5 discrimination ≥ 25 points | gap 6% vs controls 0% | fails |
| P6 gap `yes` ≥ 25% | 0/18 | fails |

- 29/30 arguments were accepted.
- The one rejection (R25) has no stated premises at all; it was not defeated by a critical question.
- Judge and main agreed on 21/30 (70%).

## Verdict
**Refuted.** The defeasible layer swung from X12's "everything has a gap" to "everything is accepted". Neither version discriminates.

**Cause (not post hoc in kind; the protocol predicts it).** An argument is defeated only when an exception is *proved*. Proving one takes world knowledge: "one snowy day in Washington is not representative of the global climate". The protocol told the translator to use background "sparingly", and it used none. So every critical question stayed open and was presumed in the argument's favour, which is the Carneades burden-on-the-objector default.

What X12 through X14 show together:
1. **Canon structures the evaluation; it does not supply it.** It can say exactly which question decides the argument (R27: "is a snowball on one day in Washington representative of the global climate?") and certify what follows from each answer. It cannot answer the question.
2. **Whoever answers the critical questions decides the outcome.** In X13 a rater answered implicitly and rejected everything; in X14 nobody answered and everything passed.
3. **The open-question list is useful as a checklist.** The critic's point was among the open questions in 4–5 of 18 gap arguments. Generic template questions dilute it.

## Next (X15, to register before running)
Make answering a separate, explicit and auditable role: an **objector**, blind to the critiques. It answers each open critical question with an `objection` that is a stated, checkable claim with its reason. Canon then evaluates the dialectic, and the reply side can attack objections. This replaces an implicit judgement (X13) and a missing one (X14) with explicit premises that are certified downstream and inspectable upstream. The question is whether objector answers discriminate the controls from the gap arguments.
