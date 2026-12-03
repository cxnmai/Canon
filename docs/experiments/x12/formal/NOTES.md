# X12 translator notes (blind formalization of R01-R30)

Edits after the first `canon check` run (only two, both made because the audit reported `Unsupported`, not because of a verdict):
- R20: first version used a function `prevratio : 'g -> 'g -> 'n`; the audit rejected it ("type outside the finite audit"). Replaced by relations `prev_gt`/`prev_ge : 'g -> 'g -> 'n -> bool`. Meaning unchanged.
- R23: first version used a second-order definition of "arises by repeated transitions" (`! q : 's -> bool. ...`); the audit could not evaluate it. Replaced by a concrete three-step chain s0 -> s1 -> s2 -> s3 (premises T1-T3). The general "any situation after any number of steps" is lost.

General: quantity/probability/tense/modals/plurals are rendered as boolean atoms with sentence glosses. "Most", "approximately", "about" are dropped into atoms. Where the text draws no conclusion, the closest stated or strongly implied inference is the claim.

## R01 Plessy
Reading: "If this be so, it is not by reason of anything in the act but solely because the race chooses to construe it" = `stamps ==> (~from_act /\ from_construal)`. The Court's own conclusion is that the plaintiff's assumption is a fallacy; claim chosen: `stamps ==> ~from_act` (the stated consequence). The reverse-law sentence is a premise (what the argument "necessarily assumes") but is left unused: the text does not say outright that the consequence is absurd. Lost: the reductio structure (rejecting `stamps`), which would need an unstated premise that the reverse case is false.

## R02 Shelby County
Claim: the preclearance requirement is now unconstitutional (what Shelby contends and the Court calls forceful). Four stated facts are premises; the legal bridge from changed conditions to unconstitutionality is unstated. Lost: "arguments have good deal of force" (hedge), "nearly 50 years later", the quotation attribution.

## R03 Citizens United
Individuals `corp`, `pac`; premises: the PAC may speak under the exemption, PAC is a separate association (`~ pac = corp`). Claim: the exemption does not let the corporation speak. The text's step "separate, so the exemption does not allow corporations to speak" is the argument; the identity of PAC-speech and corporate speech is not stated. Lost: the §441b ban sentence (not a reason for the conclusion).

## R04 Smith
Reading: "that one example is first to come to mind does not preclude other uses" = `first_to_mind ==> ~precludes_others`. Claim: the petitioner "uses" a firearm (the holding). Lost: that the "reasonable and normal" usage supports statutory meaning.

## R05 Bostock
Individuals t (fired) and e (retained). "Otherwise identical" is a relation. The text's step "the employer intentionally penalizes ..." is encoded as premise `Penalty`, a conditional with the stated facts as antecedent (it is a stated inference, "If ... retains, ... penalizes"). Claim: sex plays an impermissible role. Lost: intent, tolerance of traits, and the legal sense of "impermissible".

## R06 Heller
Reading: "unequivocally bore that idiomatic meaning only when followed by 'against'" = `idiomatic o ==> against o`. The excerpt does not say the Second Amendment occurrence lacks "against"; I did not add it, and the claim is that the occurrence `a` is not idiomatic (the implicit conclusion). Lost: the "natural vs idiomatic" distinction beyond one predicate, and the dictionary definition.

## R07 Dobbs
Reading: "guided by history and tradition ... what 'liberty' means" is the test: protected only if rooted in history and tradition (`protected r ==> rooted r`). The excerpt gives no premise that abortion is not rooted; the text offers only "the clear answer". Claim: abortion right not protected. Lost: the factual historical inquiry itself.

## R08 Reinhart-Rogoff
The excerpt draws no conclusion. Closest: growth is lower above 90 percent, which restates a premise (claim equals the Above premise generalized, so trivially follows). Lost: thresholds, medians/averages, magnitudes (one percent), "weak" relationship as correlation. A reader's causal inference (debt hurts growth) is not stated, so not formalized.

## R09 Hardin
Reading: "each rational herdsman sharing a commons adds animals without limit" and "world is limited" give ruin; `Ruin` premise states the text's "(a limited world) + (each adds without limit) = ruin for all". Claim: freedom in a commons brings ruin to all (every rational herdsman sharing a commons is ruined). Lost: utility calculus, "locked into a system", "compels", "without limit" as a quantity, the individual/collective contrast, "his own best interest".

## R10 Vote Leave
Closest inference: the money the EU takes is given to the NHS. Premises: the EU takes 350m weekly; we stop sending it; stopping means spending on "priorities". Claim: NHS gets 350m weekly. "Our priorities" vs NHS is the unstated equivocation (not added). Lost: "net" vs "gross", rebates, amount-per-week arithmetic.

## R11 Obama
The excerpt is a promise whose conclusion is itself. Premises: the two stated universal conditionals plus "no one will take it away" (`~taken_away x` for all x). Claim: the conjunction for anyone who likes both. Reading: "it" = the plan (or doctor). `taken_away` is never linked to `keeps` (not stated). Lost: "period", "no matter what", the future tense, "if you like" as a preference.

## R12 Card-Krueger
Closest stated: the finding "no evidence of reduction". Claim chosen: the rise did not reduce employment (the study's reading). Gap: absence of evidence vs evidence of absence stays implicit. The textbook-model prediction is a premise (contrast). Lost: statistics, comparison to other studies, "consistent with a growing number of studies".

## R13 McAuliffe
Single statistic atom as premise, "the gap is real" as claim. The "about 77 cents" and "for the same job" cannot be expressed numerically; "for the same job" is folded into the atom (the reading chosen: the statistic is of equal-job comparisons). Lost: the numbers, the quantification over women/men.

## R14 Ioannidis
Premise: it can be proven that most findings are false. Claim: most findings are false. "can be proven" is rendered as an atom, with no link to truth (the kernel cannot see that provable implies true). "Most" is an atom; "may be the majority or vast majority" is dropped.

## R15 Great Barrington
Reading: "the most compassionate approach that balances risks and benefits ... is to allow ..." names the approach `focused`. "Our goal should therefore be ..." is premise `goal`. Claim: we should adopt focused protection. Lost: normative ought, "therefore" from earlier text, "minimal risk"/"highest risk" as groups, natural infection mechanism, "until herd immunity".

## R16 Gilovich
Four premises: the belief atom, and three "no evidence of positive correlation" atoms. Claim: no hot hand (the paper's stated conclusion: belief is a misperception). Reading: "chance ... greater following a hit" = `hot_hand`. Gap: "no evidence" vs "no effect" is unbridged. Lost: statistics, sample, "tend to believe".

## R17 Bem
Premises: nine experiments, mean effect 0.22, all but one significant. The excerpt (abstract) draws no explicit conclusion; the title says "evidence for anomalous retroactive influences". Claim: retroactive influence exists (psi). Lost: sample size, effect-size d, significance threshold, "all but one" quantification.

## R18 Meadow
Reading: "you have to multiply 1 in 8,543 times 1 in 8,543 ... gives approx 1 in 73 million" is `Multiply: each ==> joint` (independence is implicit in "have to multiply", not added as a premise). "So it is saying by chance that happening will occur about once every hundred years" is `So: (joint /\ births) ==> century`. These two stated inferences are premises since their content is exactly the text. Lost: the probability arithmetic (1/8543^2, 73m/700k), independence, "approximately".

## R19 Snow
Three observations as premises; claim: the 300,000 persons are divided into two groups by no other circumstance than water supply (the text's own summary). The text's higher conclusion ("conclusive evidence", i.e. causal inference about cholera) is not stated in the excerpt. Lost: counts, population, the natural-experiment inference itself.

## R20 Cornfield
`General`: for agents a (apparent risk ratio r, not causal) explained by b, the prevalence ratio of b exceeds r (the text says "greater than r"). The specific application says "at least 9 times" (the text's own slide from > to >=), so the claim uses `prev_ge` while the general premise gives `prev_gt` (a `>`-to-`>=` step the kernel cannot see unless linked; I did not add the link). Lost: numerical arithmetic of ratios; "positive correlation" between A and B; "only because" is encoded by `explains`.

## R21 Marquis
Premises: greatest loss (atom), loss of life deprives of future (conditional). Claim: killing is wrong. The text's "Therefore ... primarily because the killing inflicts one of the greatest losses on the victim" needs a bridge (killing inflicts loss of life; greatest losses are wrong to inflict), not stated, so not added. Lost: "primarily because" (explanatory, not a quantifier), "one of".

## R22 Searle
Readings chosen: "syntax by itself is neither constitutive nor sufficient for semantics" = nothing syntactic is semantic (`syntactic p ==> ~semantic p`), the strong universal reading needed for the argument; "programs are neither constitutive of nor sufficient for minds" = `program p ==> ~mind p`. Lost: "constitutive" vs "sufficient" (collapsed), "by itself", and the weaker, existential reading of sufficiency.

## R23 Nozick
Premise `Preserve` states justice is preserved by steps; `Start` states s0 is just. See edits: general repeated application is expressed only as a three-step chain. Lost: arbitrary-length repetition (induction), the inference-rule analogy (analogy to truth preservation), the "principle of justice in transfer" as a concept.

## R24 Gettier
Premises: e true, Smith believes and is justified, d false, e inferred from d. Claim: Smith does not know e (the text's "equally clear" conclusion). No premise links "inferred from a false (d)" to non-knowledge; the text relies on intuition. Lost: Jones/coins details, the three-part definition (JTB) the example attacks.

## R25 Singer
Premises: the principle (stated) and the definition of "without sacrificing anything of comparable moral importance" as a three-way disjunction (stated as "I mean"). Claim: the principle with the definition substituted. "Within our power" is folded into `prevents_bad`. Lost: modality ("in our power", "ought, morally"), "comparable", the "bad" vs "good" scale.

## R26 Obama (Roanoke)
Reading: "you didn't build that" with "that" = the business ("If you've got a business -- you didn't build that"), read as "did not build it alone", not "did nothing". Premises: if successful, somebody helped; roads/bridges investment; government research created the Internet. Claim: anyone with a business did not build it alone. The text does not link success to having a business, nor help to not-building-alone; not added. Lost: "somebody" (existential, unspecified), "great teacher", "government research" as agents, "made money off the Internet".

## R27 Inhofe
The excerpt draws no stated conclusion. Implicit: the claim that 2014 was the warmest year (and by extension, warming) is called into question by the snowball. Claim: `~warming` ("warming is false") as the closest implicit inference. A weaker reading (merely rhetorical doubt) is not expressible. Premises: the snowball, the cold weather. Lost: weather/climate distinction, record year vs current weather, irony.

## R28 Bill Nye
Reading: the conclusion implied by "wouldn't take the bet" is that Carlson's side does not sincerely hold its position (deniers' lack of confidence), not that warming is real (which 2016 being hottest supports separately). Claim chosen: `~sincere`; the alternative claim "warming is real" is unstated and not chosen. Lost: bet amounts, the two bets, decade/year records, "Fox News heretofore supports".

## R29 Larson
Excerpt includes only reason 1 of 2 ("remember these 2 things"). Claim: Republicans who bemoan the mandate are hypocritical (closest stated implication; the text implies they own the situation). Premises: Republicans can overturn; they refuse (`~overturns`). Reading: "they" = each WI Republican legislator (as individuals), "refuse" = do not overturn. The bridge "can overturn and doesn't, yet complains => hypocritical" is not stated. Lost: joint-resolution mechanism, collective vs individual action, "whenever" generality, reason 2.

## R30 Portman
Excerpt gives three statistics about the tax's size and no stated conclusion. Claim chosen: the tax is negligible against the national debt (the implied purpose). Lost: dollar amounts, 0.4 percent, "per year" vs "one week's interest", comparisons.
