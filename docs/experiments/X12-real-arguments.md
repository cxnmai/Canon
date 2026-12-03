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

## Result, Verdict
To be filled in after the run.
