# X10. Can Canon surface interpretive choices itself, without the translator noticing them?

- Date: 2026-12-03
- Owner: main agent
- Motivation: in X9, three blind translations unanimously missed A3 (equivocation), A6 (closed-world exception) and A7 (scope); redundancy did not help. X8 recovered A6 and A7 only when the translator *declared* the readings. If Canon generates the standard alternative readings itself, detection no longer depends on the translator.

## Hypothesis
A small set of mechanical reading generators, applied premise by premise to an *existing* formalization, flags the interpretation-sensitive arguments as INTERPRETATION-SENSITIVE: the verdict changes under some variant. They also rarely flag the arguments whose diagnosis does not turn on interpretation. The generators:
- a one-way conditional read two-way: `!x. P x ==> Q x` as `!x. P x = Q x`; also the converse;
- the scope of a modal definition: `a w ==> D r p w` vs `D r (\v. a v ==> p v) w`;
- the order of quantifiers: `!x. ?y. R` vs `?y. !x. R`.

## Prediction (registered before implementation)
Applied to the 24 blind X9 translations (`x9/T{1,2,3}/A*.cn`), unchanged:
1. **A6 (closed world):** flagged in at least 2 of 3 translations, with a two-way reading of the exclusion under which the claim follows.
2. **A7 (scope):** flagged in at least 2 of 3, with the wide-scope variant refuted.
3. **A3 (equivocation):** *not* recovered by these generators. Equivocation is not a conditional, scope or quantifier variant. I predict 0 of 3 show the equivocation diagnosis. Any flag will be the direction of "only proof", as in X8.
4. **Spurious flags:** among A1, A4, A5, A8 (12 files), at most 3 are flagged. A flag is spurious when the sources do not treat the argument as turning on interpretation.
5. **Cost:** median under 2 s per file.

Refutation: the hypothesis is refuted if (1) and (2) together recover fewer than 3 of 6, or spurious flags exceed 5 of 12.

## Method
- `crates/audit/src/readings.rs` (`variants`) generates the standard readings: two-way, converse, wide-scope, narrow-scope, quantifier order. It recurses through leading universals and top-level conjunctions.
- `canon check` replaces one premise at a time by each variant and reports variants that change a *certified* verdict (`AUTO-READINGS`):
  - a proved claim flips only if the kernel finds a countermodel;
  - a refuted claim flips only if the variant premises prove it *and* have a certified model, so no flip is vacuous.
- Run on the 24 X9 blind translations, unchanged.

## Result (as registered)
| Prediction | Observed | |
|---|---|---|
| (1) A6 flagged in ≥ 2/3, via a two-way exclusion | 3/3, two-way (and converse) exclusion makes the claim follow | holds |
| (2) A7 flagged in ≥ 2/3, wide-scope refutes | 3/3, wide-scope variant refutes the claim | holds |
| (3) A3 equivocation not recovered; any flag is the "only proof" direction | 0/3 equivocation; 3/3 flagged via the converse of "only proof" | holds |
| (4) ≤ 3 of 12 spurious flags (A1, A4, A5, A8) | **4/12**: A5 in 3/3 (converse of a sorites step), A4 in 1/3 (converse of the barber rule) | **fails** |
| (5) median under 2 s per file | all 24 files in about 5 s total | holds |

Refutation criteria: (1)+(2) recover 6/6 (needed ≥ 3), spurious 4/12 (limit 5). **Supported**, with prediction (4) missed narrowly.

## Follow-up measurement: noise by generator (post hoc)
All four spurious flags were *converse* readings on *proved* claims. Across the corpus plus the X6 and X8 translations (42 files, 59 goals):

| Generator | Proved claims flagged (of 27) | Refuted claims flagged (of 32) |
|---|---|---|
| converse | 23 | 4 |
| wide/narrow scope | 5 | 4 |
| two-way | – (cannot flip a proof: it is stronger) | 4 |
| quantifier order | 1 | 1 |

On proved claims a converse flip says only that the premise is needed in its stated direction. It fires on 85% of proved claims and carries almost no information.

**Change (post hoc, on seen data):** converse readings are no longer tried on proved claims. On the X9 files this removes all 4 spurious flags and also the 3 A3 flags; A3 was not the predicted diagnosis anyway. Because this was chosen after seeing these files, the 0/12 spurious rate after the change is **not** evidence. A fresh test set is needed to estimate precision.

## Verdict
**Supported.** Canon recovers, by itself, the closed-world (A6) and scope (A7) diagnoses that all three blind translators missed in X9. Equivocation (A3) remains out of reach for structural generators, as predicted: it needs a judgement about meaning, not about logical form.
