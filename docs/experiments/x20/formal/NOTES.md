# X20 translator notes

Final state: every file runs `canon check` with exit 0 and no `TRANSLATION:` line.

**Background lines:** none. No file has a `background` line.

**Edits after a file's first run:** only one kind. The first run of Q01, Q03, Q08, Q11, Q14 and Q20 failed to parse (`unknown type operator person/act/thing/activity/substance`) because the quantifier was written `! x : person.`. I changed it to `! x : 'person.` (kind names take a leading `'` in a quantifier). No other file was edited after its first run, and no edit followed from a verdict.

**Sub-steps:** where the excerpt states a reason for one of its own premises or intermediate claims, I wrote it as a second `rule`. These have no `unless` lines, because the scheme's questions are attached to the main inference only: Q01 `Acknowledged`, Q03 `Attribution`, Q08 `Origin`, Q10 `Sum`, Q15 `Could`/`Better`, Q19 all three rules (Q19 is D).

**Common choices.** Every scheme question is one `unless` atom. Question E is left to Canon. S5 and S4/S7/S6 atoms follow the library's questions, one atom each. For S9 the atoms are `misfit` (classification), `contested_def` (rule), `sign_only` (kind of definition).

## Q01 Dred Scott. Scheme S9
- Reason: the Court classifies the class of persons as outside "the people", hence outside the word "citizens".
- Classifying word: "citizens" -> `citizen` (property). Its definition term, "a portion of this people / constituent members of this sovereignty" -> `people_member`.
- Premise `History` only records that the legislation, histories and Declaration are the evidence cited. The excerpt gives none of their content, and the finding drawn from them is the conclusion of rule `Acknowledged`. "nor intended to be included" is not modelled: the final step uses only membership in the people.
- `plaintiff` stands for the class described in the plea in abatement.

## Q02 Romney. Scheme S5
- Reason: taking office is the cause, restoration of the cuts the effect (cause-to-effect).
- Premises `President` and `VP` are the supposition under which the claim is made ("if I become president..."). They are not asserted by the text as true; the rule would otherwise never apply.
- Classifying word: none.

## Q03 Lee v. Weisman. Scheme S9
- Reason: the Court applies the criterion "act in a way which establishes a religion or tends to do so" to the school prayers.
- Classifying word: "establishes a [state] religion ... or tends to do so" -> `establishes` (property). The principle itself (government may not coerce or establish) is premise `Principle`, with `coerces` and `violates`.
- Facts used: principal's decision, choice of the rabbi, divisiveness, overt religious exercise (premises `Principal`, `Rabbi`, `Divisive`, `Overt`). "Attributable to the State" is the conclusion of `Attribution`.
- Left open: the excerpt says divisiveness alone does not necessarily invalidate state action. It is not entered as an answer to `sign_only`, because the text then says divisiveness is of particular relevance here, so it does not plainly answer it either way.

## Q04 Biden. Scheme S4
- Reason: monthly job averages under two presidents are the sample; the claim is a pattern over the whole term. S4 was chosen over S7 because the data are measured averages.
- The comparison with every other presidency since the Depression is not in the text, so none is stated.
- Biden's average is in the rule's condition because the text gives it as the contrast ("Our record is a little different"). The claim that his record is different is not a separate goal.
- Classifying word: "worst jobs record" is not classified by a stated criterion in the text. None declared.

## Q05 Scott. Scheme S6
- Reason: a problem (both programs going bankrupt), a goal (preserving them, which "no one wants to sunset") and a proposed course (figure out how to preserve them).
- The plan "figure out how to preserve" is the conclusion itself. The text does not say separately how it addresses the problem, so no premise says so (`plan_undefined` and `better_alternative` stay open).
- Classifying word: none.

## Q06 Trump. Scheme S5
- Reason: policies as cause, lowest-ever Black unemployment as effect.
- Classifying word: none.

## Q07 Tversky and Kahneman. Scheme S4
- Reason: a sample of subjects ranks conjunctions above their constituents; the claim is that people's judgments violate the conjunction rule.
- The excerpt gives the design of the indirect tests but not their result, so `indirect_design` records only the design.
- Classifying word: none ("conjunction rule" is the rule tested, not a classification of an individual).

## Q08 Krauss. Scheme S9
- Reason: the text identifies "nothing" with empty space. Empty space fits that definition; so what the universe came from is "nothing".
- Classifying word: "nothing" -> `nothing` (property of `thing`). Definition term: `empty` ("empty space"). The text's own remark that the "nature of nothing had changed" could be read as two senses of "nothing"; I kept one symbol, as the protocol requires, since the text does not say it uses two senses.
- Instability and "has properties" of empty space are the premises of `Origin`, a sub-step.

## Q09 Griswold. Scheme S7
- Reason: four amendments, each shown to create a zone of privacy, are the cases; the claim is a general right of privacy.
- The Mapp reference and later case citations are not used as separate premises.
- Classifying word: "zone(s) of privacy" -> `creates_privacy` (property), applied to the four individuals.

## Q10 Trump. Scheme S9
- Reason: the people who are not working are counted as unemployed in a "real" rate.
- Classifying word: "(real) unemployment" -> `unemployed` (property of `group`). Definition term: `not_working`.
- "A lot of people who want to work" is stated as premise `Want`; the text does not say these are the same people, so it is a sentence symbol, not a property of the group.
- The 42% step is the sub-rule `Sum`. The ninety-three million are the individual `nonworkers`.

## Q11 Gonzales v. Raich. Scheme S9
- Reason: the dictionary definition of "economics" applies to what the CSA regulates.
- Classifying word: "economic" -> `economic` (property of `activity`). Definition term: `commodity_activity`.
- The second reason (prohibiting intrastate possession is a rational means of regulating commerce) concludes a different, unstated claim; it is not modelled.
- "quintessentially" and the contrast with Lopez and Morrison are not modelled.

## Q12 Fredrickson and Losada. Scheme S4
- Reason: N=188 sample showing mean ratio above 2.9 for the flourishing and below it for the rest, generalized to the claim about flourishing individuals.
- "Together with other evidence" is not modelled; the text does not name it.
- Classifying word: "flourishing" is used as a label in the sentence symbols, not as a classification criterion. None declared.

## Q13 Roe v. Wade. Scheme S7
- Reason: three periods (common law, adoption of the Constitution, most of the 19th century) each show less disfavor of abortion; the claim is a broader right.
- Classifying word: none.

## Q14 Wong Kim Ark. Scheme S9
- Reason: the clause "subject to the jurisdiction thereof" classifies children born in the United States; two lines of support, one rule each.
  - `Allegiance`: a domiciled alien is within allegiance and protection, so his child is subject to the jurisdiction.
  - `Exceptions`: the clause's real object was to exclude only three classes, and the child is in none of them.
- Classifying word: "subject to the jurisdiction thereof" -> `subject` (property of `person`). `citizen` is the property that the fundamental rule (premise `Fundamental`, "fundamental rule of citizenship by birth") assigns to those who are born here and subject.
- The excerpt argues in general. `child` is an arbitrary child born here of a domiciled alien, standing for the cases the argument covers. `Born` and `Domiciled` are the facts of that case.
- Nothing states that the child is outside the excluded classes. That is left to `misfit_exclusions`, as the first S9 question.

## Q15 Mackie. Scheme S7 (main inference), then deductive steps
- Reason: from "no logical impossibility in freely choosing good on one or several occasions" to "on every occasion" is a generalization from some to all.
- `Some` is a premise: the text states it as the antecedent of the conditional. `Could` and `Better` are sub-steps without questions.
- Classifying word: none.

## Q16 OPERA. Scheme S4
- Reason: measured early arrival over a measured baseline, from high-statistics data, generalized to the muon-neutrino velocity.
- The excerpt answers two questions itself, so I added the answers as premises:
  - `HighStatistics: ~ small_sample` (data taken in 2009, 2010 and 2011, "high-statistics");
  - `Upgrades: ~ invalid_measure` (dedicated upgrades and geodesy campaign gave comparable systematic and statistical accuracies).
- The conclusion is stated neutrally ("differs from the speed of light by (v-c)/c = ..."), as the abstract does.
- Classifying word: none.

## Q17 Lott and Mustard. Scheme S5
- Reason: correlation-to-cause: right-to-carry adoption is followed by fewer violent crimes in the county and state data; the claim is that the laws deter crime.
- The "association" premise is how I read "county- and state-level data indicate ...". The text does not use the word.
- Not modelled: substitution to property crime, effects of arrest rates, the dollar estimates.
- Classifying word: none.

## Q18 Acemoglu, Johnson and Robinson. Scheme S5
- Reason: cause-to-effect through a chain (mortality, extractive institutions, persistence) with mortality as an instrument; the claim is a large effect of institutions on income.
- `geo_no_effect` ("once institutions are controlled for, Africa and equator do not have lower incomes") is in the rule as a reason the excerpt gives; it also partly answers the alternative-factor question. Only geography is answered, so `no_link` stays open.
- Classifying word: none.

## Q19 Malthus. Scheme D
- Reason: arithmetic comparison of two growth laws and a law of nature (food is necessary); no scheme's questions fit, and the author presents each step as necessary.
- Premises: the two growth laws and the necessity of food, asserted without argument in the excerpt. The three rules follow the three consequences the text draws.
- Classifying word: none.

## Q20 Bond. Scheme S9
- Reason: the statute's reach is limited by the ordinary meaning of "chemical weapon"; Bond's chemicals do not fit that meaning.
- Classifying word: "chemical weapon" (ordinary meaning) -> `ordinary_cw` (property of `substance`). Statute reach: `covered`.
- `Fit` concludes the classification of Bond's chemicals from Bond's crime being "worlds apart" from poisoning a water supply and from the detergent and stain remover not being ordinarily called chemical weapons. The Government's claim about section 229 is not stated as a premise.
