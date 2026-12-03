# X6 translator notes (X6Translator)

All eight files parsed and type-checked on the first run. Syntax-fix iterations: A1–A8 = 0 each. No formalization was changed after seeing results. I did not open anything outside the permitted inputs.

## A1 (Newton / Uranus)
- Propositional, with five atoms: `newton`, `sevenplanets`, `telescopes`, `predicts_orbit`, `orbit_observed`. I considered a first-order version with orbits as objects and rejected it because the text names one orbit.
- "Predicts" is a separate atom, so the text's premise is `(N /\ S /\ T) ==> predicts_orbit`. I also stated `predicts_orbit` as its own premise, because the text asserts that the prediction is made.
- "Was not observed" is `~ orbit_observed`.
- I added no bridge such as "if predicted then observed". The text does not state it, so the argument as written needs that gap filled. I considered adding it and decided not to.
- The conclusion is `~ newton`, not `~ (N /\ S /\ T)`. I translated the text as written, even though the text arguably only licenses the weaker conclusion.

## A2 (illegal entrants)
- Sort `'person`. Predicates: `entered_illegally`, `lawful_combatant`, `foreign_national`, `deserves_pow`.
- "Anyone who enters illegally is not a lawful combatant" is a universal implication.
- "Some illegal entrants are foreign nationals" is an existential with a conjunction. I did not read it as implying that existence is presupposed elsewhere.
- The conclusion is a universal: entered illegally implies not deserves_pow. I did not link `lawful_combatant` to `deserves_pow`, since the text states no such link.

## A3 (Mill)
- Sort `'thing` for happiness and virtue. Constants `happiness` and `virtue`. Predicates `desired`, `desirable`, `part_of`.
- The hardest reading is "the only proof that something is desirable is that people actually desire it". I read it as `desired x ==> desirable x`, meaning desire suffices as proof of desirability.
  - The alternative is the biconditional (desirable iff desired). The "only" suggests it, but "proof" is epistemic, so I chose the implication.
  - I also considered an epistemic or proof predicate and rejected it as over-engineering.
- "People actually desire it" is flattened to the unary predicate `desired`. "Actual" is dropped, and so is the "people" quantification.
- "Virtue is desired too, as a part of happiness" is `desired virtue /\ part_of virtue happiness`. This is one premise, since it is one sentence.

## A4 (barber, God)
- Sort `'person`. Predicates `villager`, `man`, `shaves` (binary). Constant `barber`. The conclusion is an atom `god_exists : bool`.
- The text says "there is a barber" in the village. I read this as the barber being a villager, and put `villager barber` into the barber premise. The text is not explicit. Without this reading the paradox does not arise, so I chose it. This is an added structural assumption, though arguably implied by "in a certain village".
- "Shaves all and only villagers who do not shave themselves" is `! x. villager x ==> (shaves barber x = ~ shaves x x)`, with `=` on booleans as the biconditional.
- I used a constant `barber` instead of `? b`. This is equivalent in strength for the conclusion, but there is no existential in the premise.
- I considered making "barber" a predicate with an existential, and rejected it for simplicity.
- Nonempty village: `? x. villager x`. "All villagers are men" is a universal.

## A5 (sorites)
- Propositional, with atoms `heap1..heap4`. I considered numerals plus a `heap` predicate on a numeric sort and rejected it as more structure than the text has.
- "One grain is not a heap" is `~ heap1`. Each conditional is `~ heap_n ==> ~ heap_{n+1}`. "Four grains are a heap" is `heap4`.
- The conclusion offered is `heap1`. It follows because the premises are inconsistent. I made no attempt to choose the "right" consequence.

## A6 (British citizenship)
- Sort `'person`. Constant `dana`. Predicates `ukc_before`, `abode_before`, `excluded`, `cond_p`, `becomes_british`, `tall`.
- The rule is `! x. ukc x /\ abode x /\ ~ excluded x ==> becomes_british x`. I read "unless" as a conjunct `~ excluded x` in the antecedent, not as an exception that adds a separate rule.
- "Immediately before commencement" is folded into the predicate names, with a single time point. I did not model time.
- The exclusion is `! x. cond_p x ==> excluded x`. This is the literal reading of "applies to anyone of whom P holds".
  - The alternative is the biconditional (excluded iff P). It would be the natural way to read a definition of the exclusion.
  - I chose the one-directional version as the more literal one. Under it, `~ cond_p dana` does not by itself give `~ excluded dana`.
- Dana's two facts are in one premise (a conjunction), because the text states them in one sentence. The remaining premises each state one fact: `~ cond_p dana`, `tall dana`.
- "Dana is tall" is an irrelevant premise. I kept it, because the instructions say not to drop stated premises.

## A7 (foreknowledge)
- I used possible worlds. Sort `'w`, accessibility `r`, actual world `w0`, and `def must` as in the instructions. Propositions are `'w -> bool`: `knows_you_sin` and `you_sin`.
- Premise 1: `knows_you_sin w0 ==> must r you_sin w0`. This is the narrow-scope reading, with the necessity inside the consequent, exactly as the text is worded.
- The classic ambiguity is the wide-scope reading (necessity of the conditional: `must (knows ==> sin)`). I considered it and rejected it as not what the sentence says.
- Premise 2 is evaluated at the actual world. I did not make "must" factive or add reflexivity of `r`.
- The `know` and `sin` predicates are propositional, with the time and "you" indexing flattened.

## A8 (contingent beings)
- Sorts `'being` and `'w`. Accessibility `r`, actual world `w0`. `def could` is the dual of `must` (exists an accessible world). Predicates `contingent : 'being -> bool` and `exists_at : 'being -> 'w -> bool`.
- "Contingent" is world-independent: a plain predicate on beings. I did not define it as "exists at some world, not at others".
- Premise 1: `! x. contingent x ==> could r (\w. ~ exists_at x w) w0`.
- Premise 2: `? x. contingent x /\ exists_at x w0`. "Exists" is existence at the actual world.
- Conclusion: `could r (\w. ~ ? x. contingent x /\ exists_at x w) w0`. This reads "no contingent being existed" as a negated existential at the other world.
- I considered a varying domain with quantification restricted to existents. I chose the constant domain with an `exists_at` predicate.
- The conclusion has the classic quantifier-shift structure, and I did not add anything to repair it.
- I did not impose reflexivity, seriality or other conditions on `r`.
