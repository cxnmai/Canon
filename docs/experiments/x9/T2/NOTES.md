# X9 T2 notes

Syntax fixes only (A4: `<=>` is not an operator, so I used bool `=`). Formalizations were not changed based on proof results.

- A1: Duhem-style. "Predicts orbit" and "orbit not observed" are modelled as `(newton /\ seven /\ reliable) ==> observed` and `~observed`. The seven-planets and reliable-telescopes assumptions appear only as conjuncts of the antecedent, so they are not asserted. Conclusion: `~newton`.
- A2: `illegal`, `lawful`, `foreign` and `pow` ("deserves to be treated as a POW") are predicates on persons. Premise 1 is `illegal x ==> ~lawful x`. Premise 2 is existential. Conclusion: `illegal x ==> ~pow x`. No bridge premise from "not lawful" to "not a POW" is added.
- A3: "The only proof that something is desirable is that people desire it" is read as the Mill-style criterion `desired x ==> desirable x`. Desired happiness, desired virtue and `part virtue happiness` are premises. Conclusion: `desirable happiness`.
- A4: The barber is a villager who, for every villager x, shaves x iff x does not shave himself (`shaves b x = (~shaves x x)`). "All villagers are men" and "some villager" are premises. Conclusion: the prop `god`. The premises are inconsistent, so the claim follows.
- A5: Five premises, with heap one/two/three/four as constants of a sort 'n. The conditionals are the stated ones. Conclusion: `heap one`. The premises are inconsistent.
- A6: The rule is `(ukc /\ abode /\ ~excl) ==> british`. "The exclusion applies to anyone of whom P holds" is `pcond x ==> excl x`. I read it one-way, as stated. Dana's status, `~pcond dana` and `tall dana` are premises. Conclusion: `british dana`.
- A7: Uses the `must` def over accessibility `r`. Premise 1 is `know w0 ==> must r sin w0` (the "if K then must S" reading, as the text is worded). Premise 2 is `know w0`. Conclusion: `must r sin w0`.
- A8: Uses a `may` def (`? v. r w v /\ p v`). Existence is world-relative via `ex : 'w -> 'b -> bool`. Premise 1 is `contingent x ==> may r (\w. ~ex w x) w0`. Premise 2 is `? x. contingent x /\ ex w0 x`. Conclusion: `may r (\w. ~? x. contingent x /\ ex w x) w0`. No further premises are added (for example, no seriality or reflexivity of `r`).
