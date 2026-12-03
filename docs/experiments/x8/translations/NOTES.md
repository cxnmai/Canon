# X8 translation notes

Syntax-fix iterations: 0 for every file (all eight ran on the first `canon check`). One content correction to A1 before any verdict was used: I had written the three assumptions (Newton, seven planets, reliable telescopes) as asserted premises, but the text only says they jointly yield the prediction, so they appear only in the antecedent. I did not re-run A1 after that deletion.

All conclusions are `question`s.

## A1
Readings (all about what the prediction is a prediction *of*):
- [observable]: (newton & planets7 & telescopes) ==> obs. The prediction is about what is observed.
- [occurrence]: the same antecedent ==> occurs. The prediction is about the orbit actually occurring, while "not observed" is a separate fact (`~obs`), so the two are unconnected.
- [implicit]: as [occurrence], plus a Link premise `occurs <-> obs`. The text does not state it, so it lives only in this reading.
Undeclared: "predicts" is a material implication. The conclusion is `~newton` as stated, not `~(conjunction)`. "Not observed" is a plain negation.

## A2
Readings:
- [stated]: only the stated premises. It carries a tautology (`pow x ==> pow x`) under the label Link so that the reading exists as a tag.
- [implicit]: adds `pow x ==> lawful x`, i.e. POW status requires being a lawful combatant. The text does not state this.
Undeclared: "Anyone" is a universal. "Some" is an existential. The conclusion is `! x. entrant x ==> ~pow x`, read as the universal "no one who ... deserves".

## A3
Readings of "the only proof that something is desirable is that people actually desire it":
- [sufficient]: desired x ==> desirable x.
- [necessary]: desirable x ==> desired x.
- [both]: the two together.
Undeclared: "desirable" is a single predicate. I did not split "can be desired" from "ought to be desired", though that equivocation is a known issue with this argument. "Part of happiness" is a `part` relation with no further meaning. "Desired" is one predicate, so "desired by people" is not separated from "desired".

## A4
Readings:
- [outsider]: the barber is not stated to be a villager. The rule quantifies over villagers only.
- [member]: the barber is also a villager, which is the usual form of the paradox.
Undeclared: "all and only" is a biconditional. "Shaves themselves" is a separate predicate `shavesself x`, not `shaves x x`. This is a modelling choice. The conclusion is a bare proposition `god_exists`.

## A5
No readings declared. Premises are the five statements, conditionals as material implication. The offered conclusion is `heap g1`. The grains are individuals g1..g4 of a sort 'n. I saw no real ambiguity in the text itself. Vagueness semantics (non-classical conditionals) are not modelled.

## A6
Readings of the exclusion clause "applies to anyone of whom condition P holds":
- [sufficient]: p x ==> excl x.
- [exact]: excl x <-> p x.
Undeclared: "unless" is a material exception: (ukc & right & ~excl) ==> brit. "Immediately before commencement" is dropped: the two conditions are plain predicates of the person. "Dana is tall" is included as an irrelevant premise. "Becomes" is the predicate `brit`.

## A7
Readings of the conditional "If God knows ..., then you must sin" (`must` is a universal box over accessibility `r`):
- [wide]: must (know ==> sin) at w0.
- [narrow]: know w0 ==> must sin at w0.
Undeclared: "you will sin" is `sin` at the world. Factivity of knowledge is not added. The conclusion is `must r sin w0`.

## A8
No readings declared. `may` is a diamond over `r`; `exists x w` is world-relative existence over a constant domain. "Every contingent being could have failed to exist" is `contingent x ==> may (~exists x)`. The conclusion `may (~ ? x. contingent x & exists x)` is the quantifier-shifted claim as stated. "Contingent" is a plain predicate, not defined from modality. No frame conditions on `r`.
