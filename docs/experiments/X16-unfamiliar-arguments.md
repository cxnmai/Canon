# X16. Does the objector pipeline work on arguments it cannot have seen?

- Date: 2026-12-04 (registered before any argument was generated)
- Owner: main agent

## Motivation
X15 was the first configuration to discriminate: sound arguments 5/5 accepted, the others 76% rejected or undecided, and the gap match 50–61%. But the 30 arguments are famous, and the objector's points tracked the published critiques closely, so recall is a likely confound. X16 removes recall by using arguments that did not exist before this experiment.

## Data (fixed now)
A **generator** subagent writes 24 short arguments (60–150 words each), in realistic prose, about invented, specific, local matters: a fictional town council, a small company, a school, a lab, a club. No real names or events. They divide as follows:
- **8 sound controls.** The reasons, if true, strongly support the conclusion, and nothing important is missing.
- **16 flawed,** each with exactly one planted weakness: 3 hidden premise, 3 unrepresentative or too-small sample, 3 confounding / alternative cause, 2 ambiguity or equivocation, 2 false or seriously doubtful stated premise, 3 invalid form (affirming the consequent, transposed conditional, base-rate neglect).

The generator writes the arguments to `x16/arguments.md` (text only, IDs U01–U24, in shuffled order). It writes the key (category and planted weakness, in one sentence) to `x16/key.md`. No downstream agent sees the key.

**Caveat (synthetic data):** the generator is the same model family as the downstream agents, and planted flaws may be cleaner than real ones. X16 tests *recall*, not realism; X15's real-argument results remain the realism evidence.

## Pipeline (same as X14 + X15, except as noted)
1. **Translator:** the X14 protocol and scheme library, with `x16/arguments.md` as input.
2. **Objector:** the X15 protocol. One change: objections are inserted **before** the `assess` line, which fixes the X15 ordering deviation. The CLI now also warns about late declarations.
3. **Judge:** the X15 rubric. The key's one-sentence weakness takes the place of the critic's diagnosis, and the category is withheld. I score first.

## Predictions
1. Sound controls accepted: ≥ 6/8.
2. Flawed arguments, judge `yes` or `partly`: ≥ 50%. `yes`: ≥ 30%.
3. Discrimination: the rejected-or-undecided rate on flawed arguments is ≥ 40 points above the rate on sound ones.
4. **Recall test:**
   - If the flawed-argument yes/partly rate is ≥ 45%, X15's match rate was not mainly recall.
   - If it is < 35%, recall carried X15.
   - Between 35% and 45% is inconclusive.

**Refutation** of the pipeline's usefulness: sound accepted < 5/8, or flawed yes/partly < 30%.

## Deviation (disclosed)
The translator reported that U10 and U18 (both sound) came out "No argument for the claim was found".
- **Cause:** an engine bug. Every argument search received every exception clause, which pushed `Logic::prove` past its 20-atom cap.
- **Fix, made before the objector ran:** only relevant clauses are passed, which is sound because an exception clause can only conclude `~ok(R)`. Regression test `many_exceptions_many_answers` in `crates/argue`.
- **Without the fix,** P1 would have been 6/8: still at its threshold, but lower.

## Result (2026-12-04)
- Generator: `x16/arguments.md` and `x16/key.md`, with the registered composition. Translations: `x16/translated/` (snapshot) and `x16/formal/` (with objections).
- The objector raised 17 objections on 16 arguments, none on any sound one. Reasons are in `x16/formal/OBJECTIONS.md`; the harness checked it only inserted lines.
- Runs: `x16/runs.tsv`. Scores: `x16/scores-main.tsv` (mine, written before the judge's) and `x16/judge.tsv`. Computed by `x16/score.py`.

| Prediction | Judge | Main | |
|---|---|---|---|
| P1 sound accepted ≥ 6/8 | 8/8 | | holds |
| P2 flawed yes/partly ≥ 50% | 14/16 = 88% | 14/16 = 88% | holds |
| P2 flawed yes ≥ 30% | 10/16 = 62% | 14/16 = 88% | holds |
| P3 discrimination ≥ +40 points | 88% vs 0% | | holds |
| P4 recall test (≥ 45%: X15 not mainly recall) | 88% | | X15 not mainly recall |

**Why the two scores differ.** I scored the objector's written reasons. The judge scored what Canon prints: the critical-question atom each objection uses. The four cases where they differ (U09, U14, U15, U16) are all cases where the **scheme library has no slot for the flaw**, so the objector used the nearest atom:
- U09, base-rate neglect, used "not in a position to know";
- U15, transposed conditional, used "another factor explains it";
- U16, equivocation, used "the cases differ";
- U14 used generic "side effects".

The objector's reasons named the flaw exactly every time. Research 11 found no sourced critical-question list for base rates or transposed conditionals.

## Verdict
**Supported.** On arguments that cannot be in training data, the pipeline (blind translator with sourced schemes, then an objector, then Canon) did the following:
- accepted all 8 sound arguments;
- rejected or left undecided 14 of 16 flawed ones;
- named the planted weakness outright in 10 (judge) or 14 (main) of 16.

The X15 match rate on famous arguments was therefore not mainly recall.

**Caveats.**
1. **Synthetic, planted flaws,** written by the same model family as the objector. They are cleaner than real ones, and a same-family objector may find them especially easy. X16 shows that recall was not driving X15. It does not show this accuracy carries over to messy real arguments; X15 (50–61%) is the realism estimate.
2. **The engine bug** (above) was fixed mid-experiment, before the objector ran.
3. **One generator,** n = 24.

**Lessons for the product:**
- **Objections need their own vocabulary.** Fixed critical-question slots blurred 4 of 14 correct objections. Either let objections introduce glossed atoms freely, which the protocol allowed but discouraged, or extend the library with sourced statistical questions (base rate, transposed conditional, equivocation).
- **The decisive step is explicit.** The deciding judgement is an inspectable `objection` with a reason, and the logic around it is kernel-checked.
