# X13. Can a blind rater separate harmless gaps from the crux?

- Date: 2026-12-04 (registered before any rating was collected or any baseline computed)
- Owner: main agent
- Data: the X12 runs (`x12/formal/`, `x12/runs.tsv`), unchanged.

## Motivation
In X12, Canon pointed at the critic's weak point in about half of the logical-gap cases. But it said "does not follow" and proposed unstated assumptions for almost everything: only 3 of 12 controls (sound or false-premise) were quiet. Real arguments leave obvious steps unstated. Whether a certified bridge is obvious ("0.4% of income tax is negligible next to the national debt") or the crux ("it is cold outside, so the climate is not warming") is a plausibility judgement, not a logical one. Such a judgement can sit outside the trusted path: it only decides what Canon *highlights*, never what it certifies.

## Hypothesis
An untrusted rater, shown only the argument excerpt and Canon's certified bridges in English, can label each bridge **granted** (a reasonable opponent of the conclusion would readily accept it) or **contested** (an opponent could reasonably deny it, and the argument leans on it). Treating all-granted arguments as "follows, given granted background" makes most controls quiet while keeping most of Canon's hits.

## Method (fixed now)
1. **Rater packets** (`x13/packets/R##.md`, built by `x13/packets.py`) contain:
   - the excerpt and its source attribution, from `x12/excerpts.md`;
   - the glosses;
   - Canon's verdict and its bridges, in English and as formulas.

   They contain no critique, diagnosis, category or judge output.
2. **Two independent rater subagents (A, B)** label every bridge `granted` or `contested`, with one sentence of reasoning each. A is primary; B is used for agreement and robustness.
3. **Filtering rule.** An argument with ≥ 1 bridge is **quiet after filtering** if every bridge is granted, or **flagged** otherwise. Arguments without bridges are unchanged: proved means quiet; does not follow or undecided means not quiet.
4. **Retention.** A judge-rated hit (`yes` or `partly` in `x12/judge.tsv`, 11 arguments) is **retained** if the argument is flagged after filtering *and* either:
   - at least one bridge the judge listed as relevant is contested; or
   - the judge listed no relevant bridges (the hit came from the verdict alone).

   An argument without bridges keeps its hit.
5. **Baseline B0 (syntactic).** Every bridge of the form "if [one stated premise], then [the conclusion]" is granted; every other bridge is contested. The same rules 3–4 then apply.

## Predictions
1. **Controls quiet** (12 sound or false-premise arguments) with rater A: ≥ 50% (X12: 25%).
2. **Hits retained** with rater A: ≥ 8/11.
3. **The rater beats the baseline.** B0 either retains ≤ 6/11 hits or makes ≤ 50% of controls quiet. It cannot reach both thresholds of (1) and (2).
4. **Rater agreement** (A vs B) on bridge labels: ≥ 70%.
5. **Robustness:** with rater B, controls quiet ≥ 40% and hits retained ≥ 7/11.

**Refutation:** the hypothesis is refuted if rater A makes < 40% of controls quiet or retains < 6/11 hits.

**Known bias:** the arguments are famous, and the rater model may know their published critiques. That would inflate retention. The rater is told not to use outside knowledge of critiques, but this cannot be enforced.

## Result (2026-12-04)
Scored by `x13/score.py`; labels in `x13/rater-a.tsv` and `x13/rater-b.tsv`.

| | Controls quiet | Hits retained | Bridges contested |
|---|---|---|---|
| no filtering (X12) | 3/12 = 25% | 11/11 | – |
| rater A | **3/12 = 25%** | 9/11 (lost R05, R06) | 37/40 |
| rater B | 3/12 = 25% | 9/11 (lost R05, R06) | 37/40 |
| baseline B0 | 8/12 = 67% | 3/11 | 8/40 |

- P1 (controls quiet ≥ 50%): **fails**, 25%.
- P2 (hits retained ≥ 8/11): holds, 9/11. But this is trivial, since almost nothing was filtered.
- P3 (B0 cannot reach both thresholds): holds.
- P4 (agreement ≥ 70%): 40/40. These are two raters from the same model; following X9 this is correlation, not evidence of reliability.
- P5 (rater B robustness): fails on controls, like A.

## Verdict
**Refuted** (controls quiet 25%, below the 40% refutation line). Asked whether each bridge is a claim a reasonable opponent could deny, the raters said yes for 37 of 40, including every bridge on the five sound controls.

**Diagnosis (post hoc).** 80% of the bridges are single-premise links: "if [one premise], then [the whole conclusion]". Read as a standalone claim about the world, such a link overstates, because it lets one reason carry the whole conclusion. So it is deniable even when the argument is fine. Snow's three facts *jointly* support "the groups differ only in water supply"; no single fact does. Contestedness is a property of the step the author actually takes: the joint inference from all the stated reasons. A single-premise bridge locates *where* a step can fail. It is the wrong unit for asking *whether* the step is acceptable.

This motivates X13b (registered separately below, before implementation).

## X13b (registered 2026-12-04, before implementation)
**Change.** For a claim that does not follow, Canon also reports **the step itself**: "if [all stated premises], then [conclusion]". This is the argument's corresponding conditional, certified like any bridge (proof, plus a model with the claim's subjects). A rater labels *the step* granted or contested. Display rule:
- step granted: Canon reports "follows, given the intended step" (quiet);
- step contested: Canon shows the step and the localized single-premise bridges, as now.

**Data.** The same X12 formalizations, so this is **not held-out**. The diagnosis above was made on this data. X13b is exploratory, and a fresh argument set is needed to confirm it.

**Raters.** Two fresh blind raters with the X13 packet contents, plus the step. They rate only the step.

**Predictions.**
1. Controls quiet ≥ 50%.
2. Hits retained ≥ 8/11. A hit is retained when the step is contested (or the argument has no bridges).
3. Raters agree on ≥ 70% of steps.

**Refutation:** controls quiet < 40% or hits retained < 6/11.

## X13b result (2026-12-04)
Labels: `x13/step-rater-a.tsv`, `x13/step-rater-b.tsv`. Steps: `x13/steps.tsv` (22 arguments that do not follow). Scored by `x13/score.py`.

| | Controls quiet | Hits retained | Steps granted |
|---|---|---|---|
| rater A | **4/12 = 33%** | 10/11 (lost R04) | 4/22 (R04, R13, R14, R20) |
| rater B | 4/12 = 33% | 10/11 (lost R04) | same 4 |

- P1 (controls quiet ≥ 50%): **fails**, 33%.
- P2 (hits retained ≥ 8/11): holds, 10/11.
- P3 (agreement ≥ 70%): 22/22. Same model, so this is correlation (X9), not reliability.
- Disclosed: rater A said two long step lines (R05, R20) were cut off by its file viewer and rated them from the visible part.

## X13b verdict
**Refuted** (controls quiet 33%, below the 40% line).

The raters' reasons locate the cause precisely, and it is not rater quality. On the controls the critics found sound, they rejected the step *as a deductive step*:
- R19, Snow: "makes the grouping plausibly quasi-random but does not logically exclude other differences";
- R24, Gettier: the conclusion "rests on an intuition";
- R30: "negligibility is a normative judgment".

These are good inductive, abductive or evaluative arguments. Asked whether the stated reasons *establish* the conclusion, a careful reader correctly says no.

## Conclusions from X12–X13b
1. **The quiet-on-good-arguments target was mis-specified for a deductive checker.** Most good real arguments are defeasible. A deductive gap is the normal state of a good inductive argument, so no contestedness filter over deductive bridges can make sound real arguments quiet without also hiding the flawed ones.
2. **The useful unit is the step**, not single-premise bridges. Both raters handled it consistently, and it keeps 10/11 hits. The CLI now prints it ("The step the argument takes"). Granting it explicitly with `background` turns an enthymeme into a deductively checked argument whose report separates what is stated from what is granted.
3. **The next real advance is a defeasible layer**: ROADMAP M10 (argumentation) and the probability work from the limitations discussion. Then "Snow's step is a strong inductive step; Inhofe's is not" becomes something Canon can represent and audit, instead of something a rater must flatten into granted or contested.
4. I stopped here rather than try a third rubric on the same 30 arguments. Further rubric tuning on this data would be forking paths. Any new rater design needs a fresh argument set.

