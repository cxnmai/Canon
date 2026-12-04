# X18 translator notes (blind translation, scheme library v2)

Each file `formal/R##.cn` states the excerpt's reasons as `premise`, one `rule` per line of support, one `unless` atom per critical question of the chosen scheme (true when the question is answered against the argument), and `assess` as the last line.

## R01: Plessy: reversal
- Scheme: S3 (Analogy). Reason: The Court argues from a hypothetical reversed case (same law enacted by a colored-majority legislature) to the actual case.
- Rule `Reversal` (S3): reversed_similar /\ reversed_no_inferior => ~ stamps
  - answered: none
  - background: none
  - open: differ, wrongconc, othercase
- Note: The excerpt says the plaintiff's argument "assumes" the reversed law would relegate whites; the Court's own view that it would not is implicit and stated as ReversedNoBadge.

## R02: Shelby County: preclearance
- Scheme: S6 (Policy). Reason: Preclearance is a plan for the problem of voting discrimination; the Court argues the problem has changed so the plan is no longer warranted.
- Rule `Obsolete` (S6): turnout_parity /\ evasions_rare /\ office_high /\ tests_banned => preclearance_unconstitutional
  - answered: none
  - background: none
  - open: noproblem, badgoal, impractical, undefined, sidefx, alt
- Note: Excerpt gives no explicit answer to any Policy question; the plan is evaluated against a problem the premises say has diminished. The CQ atoms are phrased against the argument, e.g. "this is not really a problem" is true if the problem persists.

## R03: Citizens United: PAC exemption
- Scheme: D (Deductive). Reason: Strict step: a PAC is a separate association, so the PAC exemption does not let corporations speak, so the ban is a ban on corporate speech.
- Rule `Ban` (D): pac_separate /\ pac_may_speak => ban_on_corporate_speech
  - answered: none
  - background: none
  - open: none

## R04: Smith: "uses a firearm"
- Scheme: D (Deductive). Reason: Application of ordinary meaning: trading a gun is normally called "using" it, so it falls under "uses a firearm"; no scheme in the library fits a definitional classification.
- Rule `TradeUse` (D): normal_to_say_used => trade_is_use
  - answered: none
  - background: none
  - open: none

## R05: Bostock: otherwise identical employee
- Scheme: S5 (Causal). Reason: Holding everything else fixed, sex makes the difference in the outcome (but-for comparison), so sex plays a role in the discharge.
- Rule `ButFor` (S5): fired_transgender /\ retains_identical /\ penalizes_for_tolerated => sex_plays_role
  - answered: altcause (The hypothetical stipulates the comparator is otherwise identical, which answers the alternative-factor question for the case as posed.)
  - background: none
  - open: weak, inapplicable, intervening

## R06: Heller: "bear Arms"
- Scheme: S7 (Generalizing). Reason: From usage cases (the idiomatic military sense appears unequivocally only with "against") to a conclusion about how the phrase is used in the Second Amendment.
- Rule `Usage` (S7): idiom_exists /\ unequivocal_only_against /\ no_against => not_idiomatic
  - answered: none
  - background: none
  - open: unacc, irrel, insuff, dialect
- Background `AmendmentText`: The Second Amendment text ("keep and bear Arms, shall not be infringed") contains no "against"; nearly every informed reader grants it.
- Note: no_against is a background fact (the text of the Second Amendment); background line added because the amendment text is public and not disputed.

## R07: Dobbs: liberty and history
- Scheme: S7 (Generalizing). Reason: The Court states findings about the Nation's history and tradition and generalizes to what "liberty" protects; the excerpt reports the finding without the cases.
- Rule `History` (S7): guided_by_history /\ history_shows_none => ~ protects_abortion
  - answered: none
  - background: none
  - open: unacc, irrel, insuff, dialect

## R08: Reinhart-Rogoff: 90 percent threshold
- Scheme: S4 (Sample). Reason: Cross-country observations of debt/GDP and growth are generalized into a relationship that holds above 90 percent.
- Rule `Threshold` (S4): weak_below_90 /\ median_falls /\ mean_falls => high_debt_lowers_growth
  - answered: none
  - background: none
  - open: signif, unrep, unstable, small, invalid, external

## R09: Hardin: tragedy of the commons
- Scheme: S5 (Causal). Reason: Each herdsman's individual incentive produces a collective outcome (ruin): a mechanism claim from X to Y.
- Rule `Tragedy` (S5): each_adds /\ commons_limited /\ no_limit_on_adding => freedom_brings_ruin
  - answered: none
  - background: none
  - open: altcause, weak, inapplicable, intervening

## R10: Vote Leave: £350 million
- Scheme: S6 (Policy). Reason: A plan (stop sending the money, spend it on the NHS) is proposed for a goal.
- Rule `Redirect` (S6): eu_takes_350 /\ plan_funds_nhs => should_do
  - answered: none
  - background: none
  - open: noproblem, badgoal, impractical, undefined, sidefx, alt
- Note: The excerpt states no problem premise separately; noproblem is left open.

## R11: Obama: keep your plan
- Scheme: S1 (Position to Know). Reason: A speaker asserts a factual prediction about the reform; the only reason given is the assertion.
- Rule `Assertion` (S1): obama_asserts => keep_plan
  - answered: asrt (The excerpt is a direct quotation of the assertion.)
  - background: none
  - open: pos, rel

## R12: Card-Krueger: no employment effect
- Scheme: S5 (Causal). Reason: A causal claim (a minimum wage rise reduces employment) is tested by comparing New Jersey and Pennsylvania restaurants; the finding is the absence of the effect.
- Rule `NoEffect` (S5): no_evidence_of_drop => ~ rise_reduced_employment
  - answered: none
  - background: none
  - open: altcause, weak, inapplicable, intervening

## R13: McAuliffe: 77 cents
- Scheme: S5 (Causal). Reason: The aggregate earnings gap is offered as evidence of a gap due to sex among people doing the same job.
- Rule `Gap` (S5): earn_77 => same_job_gap
  - answered: none
  - background: none
  - open: altcause, weak, inapplicable, intervening
- Note: The excerpt says "for working the same job" inside the claim; it is not given as a separate premise.

## R14: Ioannidis: most findings false
- Scheme: S2 (Expert Opinion). Reason: The excerpt supplies no evidence, only the author's assertion that it can be proven.
- Rule `Proof` (S2): ioannidis_asserts => most_false
  - answered: opinion (The excerpt states the assertion directly.)
  - background: none
  - open: expertise, field, trust, inconsistent, nobackup

## R15: Great Barrington: focused protection
- Scheme: S6 (Policy). Reason: A plan (let low-risk people live normally while protecting the high-risk) is proposed for a stated goal.
- Rule `FocusedProtection` (S6): goal_min_harm /\ plan_addresses => adopt_plan
  - answered: none
  - background: none
  - open: noproblem, badgoal, impractical, undefined, sidefx, alt

## R16: Gilovich: hot hand
- Scheme: S4 (Sample). Reason: Three data sets (76ers, Celtics, a controlled experiment) are generalized to shooters in general.
- Rule `NoCorrelation` (S4): sixers_none /\ celtics_none /\ cornell_none => no_hot_hand
  - answered: unstable (The same conclusion emerged from three different kinds of data (game records, free throws, a controlled experiment).)
  - background: none
  - open: signif, unrep, small, invalid, external

## R17: Bem: feeling the future
- Scheme: S8 (Probabilistic evidence). Reason: Significance levels and an effect size are reported as support for a hypothesis (retroactive influence).
- Rule `Psi` (S8): eight_of_nine_signif /\ mean_d => retro_influence
  - answered: none
  - background: none
  - open: transposed, baserate, altlik, indep, sigmisread

## R18: Meadow: 1 in 73 million
- Scheme: S8 (Probabilistic evidence). Reason: A probability is computed by multiplying two frequencies and presented as how rarely the event occurs by chance.
- Rule `Century` (S8): one_in_8543 /\ multiplied /\ about_700k_births => once_a_century
  - answered: none
  - background: none
  - open: transposed, baserate, altlik, indep, sigmisread

## R19: Snow: two water companies
- Scheme: S5 (Causal). Reason: A natural experiment: groups that differ only in water supply, used to attribute the difference in cholera to the water.
- Rule `NaturalExperiment` (S5): groups_mixed /\ both_classes /\ only_water_differs => water_causes
  - answered: altcause (The excerpt states the groups differ by no circumstance other than water supply.)
  - background: none
  - open: weak, inapplicable, intervening
- Note: The excerpt does not itself state the cholera association; no association premise was added.

## R20: Cornfield: confounding bound
- Scheme: D (Deductive). Reason: A mathematical bound: if a confounder fully explains an apparent risk ratio, its prevalence ratio must exceed that ratio.
- Rule `Bound` (D): smokers_9x /\ smoke_not_causal => x_ratio_at_least_9
  - answered: none
  - background: none
  - open: none
- Note: smoke_not_causal is the supposition of the conditional, not asserted; it is left unstated, so the assessment cannot reach the conclusion.

## R21: Marquis: deprivation
- Scheme: S5 (Causal). Reason: The wrongness of killing is explained by the loss it causes; an explanatory (cause-to-effect) claim.
- Rule `Deprivation` (S5): life_greatest_loss /\ deprives_future => killing_wrong_due_to_loss
  - answered: none
  - background: none
  - open: altcause, weak, inapplicable, intervening

## R22: Searle: Chinese room
- Scheme: D (Deductive). Reason: The conclusion follows strictly from the three premises.
- Rule `Argument` (D): programs_syntactic /\ minds_semantic /\ syntax_insufficient => programs_not_minds
  - answered: none
  - background: none
  - open: none

## R23: Nozick: justice-preserving transfer
- Scheme: S3 (Analogy). Reason: Explicit analogy: rules of inference preserve truth, so the principle of justice in transfer preserves justice.
- Rule `Analogy` (S3): inference_preserves_truth /\ transfer_like_inference => transfer_preserves_justice
  - answered: none
  - background: none
  - open: differ, wrongconc, othercase

## R24: Gettier: counterexample
- Scheme: D (Deductive). Reason: The case is a counterexample: all three conditions hold and knowledge fails, so the conditions are not sufficient.
- Rule `Counterexample` (D): e_true /\ smith_believes /\ smith_justified /\ ~ smith_knows => jtb_insufficient
  - answered: none
  - background: none
  - open: none

## R25: Singer: moral principle
- Scheme: D (Deductive). Reason: The excerpt states the principle itself with its definition; the step is its application. No scheme fits an ethical principle, so the application is written strictly. No instance premises are given in the excerpt, so none are added.
- Rule `Principle` (D): can_prevent_bad /\ no_sacrifice => ought_prevent
  - answered: none
  - background: none
  - open: none

## R26: Obama: you didn't build that
- Scheme: S7 (Generalizing). Reason: Several examples of help (teachers, roads and bridges, government research) are generalized to every successful person.
- Rule `Help` (S7): great_teacher /\ roads_bridges /\ internet_gov => success_owes_others
  - answered: none
  - background: none
  - open: unacc, irrel, insuff, dialect

## R27: Inhofe: snowball
- Scheme: S4 (Sample). Reason: One day's weather in one place is offered as evidence about the climate.
- Rule `Snowball` (S4): cold_outside => ~ warming
  - answered: none
  - background: unrep (One day of weather in one city versus the global climate is a basic distinction nearly every informed reader grants; the sample is not representative.)
  - open: signif, unstable, small, invalid, external

## R28: Nye: the bet
- Scheme: S7 (Generalizing) for the trend rule; S1 (Position to Know) for the refusal rule. Reason: Two independent reasons: the record years generalize to the decade; the opponents' refusal of the bet signals their own expectation.
- Rule `TrendRule` (S7): y2016_hottest => hottest_decade
  - answered: none
  - background: none
  - open: unacc, irrel, insuff, dialect
- Rule `Refusal` (S1): opponents_declined /\ refusal_signals => hottest_decade
  - answered: none
  - background: none
  - open: pos, rel, asrt

## R29: Larson: joint resolution
- Scheme: S5 (Causal). Reason: Republicans hold the power over the mandate and do not use it, which makes them responsible for it continuing.
- Rule `Responsibility` (S5): have_power /\ refuse => responsible
  - answered: none
  - background: none
  - open: altcause, weak, inapplicable, intervening
- Note: The excerpt elides the second point.

## R30: Portman: tax size
- Scheme: S6 (Policy). Reason: The tax (the plan) is measured against the debt (the problem) to say it is too small to matter.
- Rule `Small` (S6): under_5bn /\ point4_percent /\ week_interest => too_small
  - answered: none
  - background: none
  - open: noproblem, badgoal, impractical, undefined, sidefx, alt
- Note: Conclusion is implicit in the excerpt (it presents the figures as small); stated as too_small.

## Edit log
- No file was edited after its first `canon check` run (all 30 exited 0 first time).
