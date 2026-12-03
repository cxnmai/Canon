# X12. Do Canon's diagnostics point at the weak points real critics found?

- Date: 2026-12-03 (registered before the argument list was seen)
- Owner: main agent
- Data: `x12/arguments.md`, about 30 real arguments from published sources. Each comes with a *published* critique by another author, the critic's diagnosis, and a category: hidden-premise, ambiguity, equivocation, invalid-form, false-premise, or sound. A subagent collected them under a rule that diagnoses come from the critics, never from the collector.

## Question
X10 and X11 were scored on textbook arguments chosen by us. Here the question is usefulness on arguments people actually made:
- When a careful critic found a logical weak point, does Canon's output point at it?
- When the critic found the logic fine, does Canon stay quiet?

## Method (fixed now)
1. **Blind formalization.** A fresh translator subagent formalizes every argument from `x12/excerpts.md`, which I extract mechanically from `arguments.md` and which contains only the excerpts. It must not see the critique, the diagnosis, the category, or Canon's output beyond syntax errors. It follows the translator protocol in `x12/PROTOCOL.md`:
   - state only what the text states;
   - mark the conclusion `claim`;
   - add `gloss` lines;
   - no readings.

   It may run `canon check` only to fix syntax and type errors, and it must not edit a file because of a verdict. Every edit is logged in its notes.
2. **Run.** `canon check` on every file. Record the verdict, the top 3 bridges, and the AUTO-READINGS flips.
3. **Judge.** A separate judge subagent sees, per argument, the excerpt, the critic's diagnosis, and Canon's output in English: verdict, bridges, readings. It does not see the category. It answers one rubric question:

   > Does any item in Canon's output identify the same weak point as the critic? (yes / partly / no)

   The judge also rates each bridge or reading as *relevant* (bears on the argument's dispute) or *irrelevant*. I score the same items myself, before reading the judge's answers. Both scores are reported, along with their agreement.
4. **Outcome per argument:**
   - **hit:** judge says yes;
   - **partial:** judge says partly;
   - **miss:** judge says no while the critic found a logical gap;
   - **quiet:** proved, with no bridges or readings;
   - **false alarm:** a suggestion or flip on an argument the critic called sound or false-premise, rated relevant by no one.

## Predictions
Categories are the collector's, taken from the critics.
1. **Hidden-premise:** hit or partial on ≥ 50%.
2. **Ambiguity:** hit or partial on ≥ 33%. Only structural ambiguities (scope, conditionals, closed-world) are reachable.
3. **Equivocation:** hit on ≤ 20%. Known limit (X10/A3).
4. **Invalid-form:** the verdict is "does not follow" on ≥ 2/3, and a counterexample alone counts as partial.
5. **Sound and false-premise controls:** quiet on ≥ 50%. When the translator writes the argument as stated and the logic is fine, Canon should prove it. Canon cannot judge facts, so false-premise arguments should also be quiet.
6. **Formalization failure:** ≥ 25% of all arguments fail as formalized for reasons the critic does not mention: the translator dropped a connection, or vocabulary didn't line up. I expect this to be the largest source of misses, consistent with X6, X8 and X9.
7. **Overall:** across hidden-premise, ambiguity and invalid-form together, hit or partial on ≥ 40%.

**Refutation:** the usefulness hypothesis is refuted if (7) is under 25%, or if false alarms exceed 50% of controls.

## Result (2026-12-03)
Data:
- 30 arguments: hidden-premise 9, false-premise 7, sound 5, ambiguity 4, equivocation 3, invalid-form 2.
- Blind formalizations in `x12/formal/`. The translator made 2 post-first-run edits, both for `Unsupported` errors (logged in NOTES).
- Canon output is in `x12/runs.tsv` and `x12/packets/`.
- Scores: `x12/scores-main.tsv` (mine, written before the judge's) and `x12/judge.tsv` (blind judge). Computed by `x12/score.py`.

| Prediction | Judge | Main agent | |
|---|---|---|---|
| P1 hidden-premise hit/partial ≥ 50% | 5/9 = 56% | 4/9 = 44% | holds (judge) / fails (main) |
| P2 ambiguity hit/partial ≥ 33% | 2/4 = 50% | 1/4 = 25% | holds / fails |
| P3 equivocation hit ≤ 20% | 0/3 | 0/3 | holds |
| P4 invalid-form "does not follow" ≥ 2/3 | 2/2 | 2/2 | holds |
| P5 controls quiet ≥ 50% | 3/12 = 25% | 3/12 | **fails** |
| P6 formalization failure ≥ 25% | 9/12 controls do not follow | | holds |
| P7 gap categories hit/partial ≥ 40% (refuted < 25%) | 9/15 = 60% | 7/15 = 47% | holds |
| False alarms on controls (refuted > 50%) | 0/12: the judge rated some suggestion relevant on every control | 5/12 by my rating alone | not refuted |

- Rater agreement on hit-or-partial: 26/30 (87%). The raters disagree on R04, R06, R15 and R21.
- Only 2 outright **yes** answers:
  - R27: Canon suggests "if it is cold outside, then the climate is not warming", the tie the critics say is assumed.
  - R17: Canon suggests "significance implies psi", the transposed conditional.
- Most hits are partial: Canon isolates the step the critic attacks, not the critic's reason.

Further measurements (post hoc, descriptive):
- **Readings fired on 0 of 30.** Ambiguity in real arguments is lexical or referential (R25, R26, R05), and the translator resolved it silently. The structural generators of X10 never fired.
- **80% of suggestions (32/40) have the shape "if [one stated premise], then [the conclusion]".** The judge rated 23 of these 32 relevant. On terse real arguments the bridge finder mostly *locates* the missing link; it rarely *names* it.
- **24 of 30 claims do not follow as formalized,** including all 5 sound controls. Real arguments leave obvious background premises unstated, so "does not follow" alone is weak evidence of a flaw.
- **Misses from formalization:**
  - R18: the translator gave the multiplied probability as a premise, which hides the independence assumption.
  - R13: the equivocation was baked into one atom.
  - R20: a function was rewritten as relations.

## Verdict
**Supported with qualifications.** Canon's output pointed at the critic's weak point in about half the logical-gap cases: 60% by the judge, 47% by me. The registered refutation line was 25%.

The qualifications matter for usefulness:
1. **Canon cannot tell a harmless enthymeme from a contested one.** Controls were quiet only 25% of the time (P5 failed). Every terse argument gets suggestions, and whether a suggested link is uncontroversial ("0.4% of income tax is negligible") or the crux ("cold outside, so no warming") is a plausibility judgement, not a logical one.
2. **Location, not diagnosis.** Most matches are "partly".
3. **Automatic structural readings did not transfer** from textbook to real arguments (0/30).

**Implication:** the next gain is ranking and filtering suggestions by contestedness. That belongs outside the trusted path: a model or the user rates which certified bridges a reasonable opponent would deny. Lexical and referential ambiguity also needs detection at translation time, where X8's reading elicitation worked.
