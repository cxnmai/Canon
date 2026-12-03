# X15. Does an explicit objector make the defeasible layer discriminate?

- Date: 2026-12-04 (registered before the objector ran)
- Owner: main agent
- Data: the X14 formalizations (`x14/formal/R##.cn`), unchanged, plus the X12 critics' diagnoses. **Not fresh** (see X14).

## Motivation
- X12: the deductive check flagged everything.
- X13: raters asked whether a step was contested said yes to almost everything.
- X14: nobody answered the critical questions, so open questions defaulted in the argument's favour and 29/30 arguments were accepted.

In each case someone's judgement decided the outcome: implicitly (X13), or by its absence (X14). Hypothesis: making that judgement an **explicit, separate, attackable role** gives discrimination. Every answer then becomes a stated `objection` that Canon evaluates under grounded semantics, and that anyone can inspect.

## Method (fixed now)
1. **Objector** (fresh subagent, blind to critiques). Input:
   - `x12/excerpts.md`;
   - the X14 file for each argument (copied to `x15/formal/R##.cn`);
   - `x15/PROTOCOL.md`.

   It may only **append** `objection` lines; nothing already in the file may change. Per argument it may:
   - **answer an open critical question against the argument:** `objection Ok: <that exception's atom>`;
   - **dispute a stated premise:** `objection Ok: ~ <premise>`, only when the premise is false or seriously disputed on common knowledge;
   - **do nothing**, when it finds the argument acceptable.

   Each objection gets a one-sentence reason in `x15/formal/NOTES.md`. The objector is told not to use any knowledge of published critiques of these specific texts. This cannot be enforced: these are famous arguments, so recall is a **known bias** that could inflate matches.
2. No defender replies (a later experiment can add them).
3. **Run** `canon check`. Record status (accepted/rejected/undecided), objections, defeating items, and standing exceptions.
4. **Blind judge** (fresh subagent). Sees the excerpt, the critic's diagnosis, Canon's output, and each objection's text. It rates:
   - `yes`: an objection that defeats the argument (or makes it undecided) states the critic's weak point;
   - `partly`: it is related but not the critic's point, or the critic's point is only a standing question;
   - `no`;
   - `quiet`: accepted, and nothing flagged bears on the critic's dispute.

   I score first, before reading the judge's scores.

## Predictions
Groups: sound (5), false-premise (7), gap (18: hidden-premise, ambiguity, invalid-form, equivocation).
1. **Sound accepted:** ≥ 4/5.
2. **Gap, judge `yes` or `partly`:** ≥ 50%. **Gap `yes`:** ≥ 33%.
3. **False-premise rejected or undecided** via an objection to the disputed premise: ≥ 3/7.
4. **Discrimination:** the rejected-or-undecided rate on non-sound arguments is ≥ 40 points above the rate on sound ones.
5. **Restraint:** median ≤ 3 objections per argument.

**Refutation:** sound accepted < 3/5, or gap `yes`/`partly` < 30%.

## Deviation (disclosed)
The protocol told the objector to append its lines at the end of each file, which put them after the `assess` goal. `canon check` evaluates a goal only against earlier lines, so the first run ignored every objection: 29/30 were accepted, as in X14. The harness (`x15/packets.py`) therefore moves each file's `assess` line to the end, writing the result to `x15/ordered/`. No line is added, removed or changed. All results below use the reordered files.

The trap is real for users, so `canon check` now warns when premises, rules, exceptions or objections are declared after every goal (CLI test `declarations_after_every_goal_are_reported`).

## Result (2026-12-04)
The objector raised 18 objections on 18 of the 30 arguments, and none on any sound argument. Reasons are in `x15/formal/NOTES.md`. Runs: `x15/runs.tsv`. Scores: `x15/scores-main.tsv` (mine, before the judge's) and `x15/judge.tsv`. Computed by `x15/score.py`.

| Prediction | Judge | Main | |
|---|---|---|---|
| P1 sound accepted ≥ 4/5 | 5/5 | | holds |
| P2 gap yes/partly ≥ 50% (refuted < 30%) | 9/18 = 50% | 11/18 = 61% | holds, exactly at the line on the judge's scoring |
| P2 gap yes ≥ 33% | **4/18 = 22%** | 7/18 = 39% | fails on the judge's scoring, holds on mine |
| P3 false-premise rejected/undecided ≥ 3/7 | 7/7 | | holds |
| P4 discrimination ≥ +40 points | **76% vs 0%** | | holds |
| P5 median objections ≤ 3 | 1 | | holds |

- On false-premise arguments, the objection states the critic's point in 3/7 (judge) or 4/7 (main).
- Judge and main agree exactly on 23/30.
- Objections against stated premises leave the argument **undecided**, not rejected, because a premise and its denial attack each other and v1 has no preferences.

## Verdict
**Supported, with one prediction failed and serious caveats.** This is the first configuration in X12–X15 that separates sound arguments from flawed ones:
- all 5 sound arguments accepted;
- 76% of the others rejected or undecided;
- the defeating objection matched the critic outright in 22–39% of gap arguments;
- adding near-misses, the match rate is 50–61%.

What changed from X14 is not the logic but **who answers the critical questions**: an explicit objector whose every answer is a stated, attackable claim with a recorded reason.

**Caveats:**
1. **Recall bias, likely large.** These arguments are famous, and the objector's points closely track the published critiques (R10 "gross figure ignoring the rebate", R18 independence, R22 the Churchlands' target premise). The objector was told not to use such memory, but that cannot be enforced. Some of the match rate is probably retrieval, not reasoning.
2. **Not fresh data.** These are the same 30 arguments, seen in X12–X14.
3. **Same model family** for objector, judge, translator and earlier raters (X9: correlated judgements).
4. **Deviation:** the goal was reordered (above).

**Next:**
- **X16 on unfamiliar arguments** that cannot be in training data (e.g. recent local-government or forum arguments, with critiques collected separately, or arguments written fresh by one agent and critiqued by another). The main question is whether the match rate survives without recall.
- **Add the defender role** (replies to objections), so a weak objection can lose.
- **Preferences**, so that undermining a stated premise can reject rather than only leave undecided.
