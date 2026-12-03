# X12 argument set: real arguments with published critiques

Date: 2026-12-03

This file is the input corpus for experiment X12. It holds 30 real arguments, each paired with a published critique by a different author that names where the argument goes wrong, or finds that it does not. The diagnoses are the critics' own words; none of them was written or chosen to fit any tool, and no formalization is attempted here.

## Method

1. Candidate arguments were picked from well-known public disputes (court opinions and dissents, policy and economics papers, scientific controversies, philosophy papers, fact-checked public statements), then located and read with `web_search` and direct page fetches.
2. Every URL below was fetched during preparation (HTML or PDF, text extracted). Each excerpt and each quoted diagnosis was then checked programmatically as a verbatim substring of the fetched text, ignoring case, punctuation, quote style and line-break hyphenation. Ellipses `[…]` mark omitted text between segments of one passage; every excerpt is at most 120 words (longest: 119).
3. A candidate was dropped if either the source or the critique could not be opened or the critique did not address the argument itself. Dropped for access: Justia (bot protection), the Lancet site, IMF documents, Hardin’s original Science page, the Churchlands’ *Scientific American* article, the Politico and Telegraph pieces. Dropped for fit: Pelosi’s “find out what is in it” (the fact-check disputes context, not reasoning), the tax-cuts-pay-for-themselves claims (primary statements not opened), the Thomson violinist (no suitable open critique found).
4. Category labels were assigned by me from what the critique says, with these definitions:
   - **hidden-premise**: an unstated assumption carries the conclusion.
   - **ambiguity**: a word, scope, referent or conditional can be read two ways and the argument needs one.
   - **equivocation**: a term shifts meaning between premise and conclusion.
   - **invalid-form**: the critic says the inference pattern itself does not preserve truth (e.g. affirming the consequent, transposed conditional).
   - **false-premise**: a stated premise is disputed (on the facts, or, in R23, on moral grounds) and the critic does not attack the inference.
   - **sound**: the critique finds no logical gap and disputes nothing, or confirms the premises and the conclusion drawn from them. Five controls.

Each entry gives Domain, Source, Excerpt, Critique, Diagnosis and Category. A short “Reading” line paraphrases the diagnosis in the critic’s terms.

## Selection notes

- Seven court opinions (R01–R07) come from the US Supreme Court because both sides are public and quotable. Four are majority-versus-dissent pairs on one page, so source and critique share a URL (R01, R02, R05, R07); R13, R29 and R30 are fact-check pages that also quote the statement they review.
- Where the original statement could not be opened but a fact-checker or court quotes it verbatim, the entry says so (R10, R13, R22, R27, R29, R30).
- The Great Barrington critique is taken from the PubMed Central copy of the Lancet letter (R15).
- R22’s critique is a reference-work summary of the Churchlands’ reply, not the reply itself.

## Known biases

- English-language, US/UK-heavy, and weighted toward famous disputes; famous arguments may be in the model’s training data.
- The set favours arguments whose critics are quotable and open-access, which favours law and science over everyday talk.
- Critics are not neutral. Several diagnoses are themselves contested (R01, R05, R07, R28); the corpus records what the critic said, not who is right.
- Categories are my reading of the critic’s words. Several entries could take a second label (R03 also reads as ambiguity; R17 and R18 also name an invalid form or a hidden premise; R23 is a moral rather than factual dispute). The single label is the critic’s main charge.
- Excerpts are short and can omit context the critics rely on.
- The sound controls are weaker than the rest: two are fact-checks rated True (R29, R30), two are scientific classics praised by later authors (R19, R20), and one is a standard epistemology case (R24).
- R08, R12, R14 and R16 are empirical or statistical arguments whose excerpt states a finding; the inference to a practical or general conclusion is implicit.

## R01. Plessy v. Ferguson: does segregation "stamp a badge of inferiority"?

- **Domain:** law
- **Source:** Plessy v. Ferguson, 163 U.S. 537 (1896), opinion of the Court (Brown, J.). <https://www.law.cornell.edu/supremecourt/text/163/537>
- **Excerpt:**
  > We consider the underlying fallacy of the plaintiff's argument to consist in the assumption that the enforced separation of the two races stamps the colored race with a badge of inferiority. If this be so, it is not by reason of anything found in the act, but solely because the colored race chooses to put that construction upon it. The argument necessarily assumes that if, as has been more than once the case, and is not unlikely to be so again, the colored race should become the dominant power in the state legislature, and should enact a law in precisely similar terms, it would thereby relegate the white race to an inferior position.
- **Critique:** Plessy v. Ferguson, dissent of Harlan, J. (same page as the source). <https://www.law.cornell.edu/supremecourt/text/163/537>
- **Diagnosis:**
  > Every one knows that the statute in question had its origin in the purpose, not so much to exclude white persons from railroad cars occupied by blacks, as to exclude colored people from coaches occupied by or assigned to white persons. […] No one would be so wanting in candor as to assert the contrary.
- **Reading:** Harlan rejects the majority's premise that the act carries no stigma of its own: the statute's evident purpose was to compel Black passengers to keep apart, so the "equal" treatment of both races is only apparent.
- **Category:** false-premise

## R02. Shelby County v. Holder: conditions have improved, so the coverage formula is no longer justified

- **Domain:** law
- **Source:** Shelby County v. Holder, 570 U.S. 529 (2013), opinion of the Court (Roberts, C.J.). <https://www.law.cornell.edu/supremecourt/text/12-96>
- **Excerpt:**
  > Nearly 50 years later, things have changed dramatically. Shelby County contends that the preclearance requirement, even without regard to its disparate coverage, is now unconstitutional. Its arguments have a good deal of force. In the covered jurisdictions, “[v]oter turnout and registration rates now approach parity. Blatantly discriminatory evasions of federal decrees are rare. And minority candidates hold office at unprecedented levels.” Northwest Austin , 557 U. S., at 202. The tests and devices that blocked access to the ballot have been forbidden nationwide for over 40 years.
- **Critique:** Shelby County v. Holder, dissent of Ginsburg, J. (same page as the source). <https://www.law.cornell.edu/supremecourt/text/12-96>
- **Diagnosis:**
  > It discounts, however, that one such condition was the preclearance remedy in place in the covered jurisdictions, a remedy Congress designed both to catch discrimination before it causes harm, and to guard against return to old ways. […] Throwing out preclearance when it has worked and is continuing to work to stop discriminatory changes is like throwing away your umbrella in a rainstorm because you are not getting wet.
- **Reading:** The majority treats present improvement as evidence that the remedy is no longer needed; Ginsburg says this leaves out that the improvement is itself an effect of the remedy, which must be assumed to be independent of it.
- **Category:** hidden-premise

## R03. Citizens United: is section 441b a "ban" on corporate speech?

- **Domain:** law
- **Source:** Citizens United v. FEC, 558 U.S. 310 (2010), opinion of the Court (Kennedy, J.). <https://www.law.cornell.edu/supct/html/08-205.ZO.html>
- **Excerpt:**
  > Section 441b is a ban on corporate speech notwithstanding the fact that a PAC created by a corporation can still speak. […] A PAC is a separate association from the corporation. So the PAC exemption from §441b’s expenditure ban, §441b(b)(2), does not allow corporations to speak.
- **Critique:** Citizens United v. FEC, opinion of Stevens, J., concurring in part and dissenting in part. <https://www.law.cornell.edu/supct/html/08-205.ZX.html>
- **Diagnosis:**
  > Pervading the Court’s analysis is the ominous image of a “categorical ba[n]” on corporate speech. […] This characterization is highly misleading, and needs to be corrected. In fact it already has been. Our cases have repeatedly pointed out that, “[c]ontrary to the [majority’s] critical assumptions,” the statutes upheld in Austin and McConnell do “not impose an absolute ban on all forms of corporate political spending.”
- **Reading:** "Ban" slides between an absolute prohibition on corporate political speech and a restriction on spending from general treasury funds that leaves a PAC channel open; the dissent says the statutes are the latter.
- **Category:** equivocation

## R04. Smith v. United States: does trading a gun for drugs "use" a firearm?

- **Domain:** law
- **Source:** Smith v. United States, 508 U.S. 223 (1993), opinion of the Court (O’Connor, J.). <https://www.law.cornell.edu/supct/html/91-8674.ZO.html>
- **Excerpt:**
  > That one example of "use" is the first to come to mind when the phrase "uses . . . a firearm" is uttered does not preclude us from recognizing that there are other "uses" that qualify as well. In this case, it is both reasonable and normal to say that petitioner "used" his MAC-10 in his drug trafficking offense by trading it for cocaine; the dissent does not contend otherwise.
- **Critique:** Smith v. United States, dissent of Scalia, J.. <https://www.law.cornell.edu/supct/html/91-8674.ZD.html>
- **Diagnosis:**
  > To use an instrumentality ordinarily means to use it for its intended purpose. […] The Court does not appear to grasp the distinction between how a word can be used and how it ordinarily is used.
- **Reading:** The statute's "uses a firearm" is read by the Court in the sense in which the verb can be applied to any employment of the object, while the dissent holds the statutory phrase carries its ordinary, intended-purpose sense.
- **Category:** equivocation

## R05. Bostock v. Clayton County: is firing for sexual orientation or gender identity discrimination "because of sex"?

- **Domain:** law
- **Source:** Bostock v. Clayton County, 590 U.S. ___ (2020), opinion of the Court (Gorsuch, J.). <https://www.law.cornell.edu/supremecourt/text/17-1618>
- **Excerpt:**
  > Or take an employer who fires a transgender person who was identified as a male at birth but who now identifies as a female. If the employer retains an otherwise identical employee who was identified as female at birth, the employer intentionally penalizes a person identified as male at birth for traits or actions that it tolerates in an employee identified as female at birth. Again, the individual employee’s sex plays an unmistakable and impermissible role in the discharge decision.
- **Critique:** Bostock v. Clayton County, dissent of Alito, J. (same page as the source). <https://www.law.cornell.edu/supremecourt/text/17-1618>
- **Diagnosis:**
  > Even as understood today, the concept of discrimination because of “sex” is different from discrimination because of “sexual orientation” or “gender identity.” And in any event, our duty is to interpret statutory terms to “mean what they conveyed to reasonable people at the time they were written.”
- **Reading:** "Because of sex" is read by the majority as any but-for causal role of sex; the dissent reads it as the ordinary category of sex discrimination as it was understood in 1964.
- **Category:** ambiguity

## R06. District of Columbia v. Heller: what does "bear Arms" mean?

- **Domain:** law
- **Source:** District of Columbia v. Heller, 554 U.S. 570 (2008), opinion of the Court (Scalia, J.). <https://www.law.cornell.edu/supct/html/07-290.ZO.html>
- **Excerpt:**
  > The phrase “bear Arms” also had at the time of the founding an idiomatic meaning that was significantly different from its natural meaning: “to serve as a soldier, do military service, fight” or “to wage war.” […] But it unequivocally bore that idiomatic meaning only when followed by the preposition “against,” which was in turn followed by the target of the hostilities.
- **Critique:** District of Columbia v. Heller, dissent of Stevens, J.. <https://www.law.cornell.edu/supct/html/07-290.ZD.html>
- **Diagnosis:**
  > The term “bear arms” is a familiar idiom; when used unadorned by any additional words, its meaning is “to serve as a soldier, do military service, fight.” […] The Amendment’s use of the term “keep” in no way contradicts the military meaning conveyed by the phrase “bear arms” and the Amendment’s preamble.
- **Reading:** Whether "bear arms" in the Second Amendment carries the military idiom or the plain sense "carry" is the contested reading; Stevens takes the unadorned phrase to be the idiom.
- **Category:** ambiguity

## R07. Dobbs v. Jackson Women’s Health: history and tradition decide what "liberty" protects

- **Domain:** law
- **Source:** Dobbs v. Jackson Women’s Health Organization, 597 U.S. ___ (2022), opinion of the Court (Alito, J.). <https://www.law.cornell.edu/supremecourt/text/19-1392>
- **Excerpt:**
  > Guided by the history and tradition that map the essential components of our Nation’s concept of ordered liberty, we must ask what the Fourteenth Amendment means by the term “liberty.” When we engage in that inquiry in the present case, the clear answer is that the Fourteenth Amendment does not protect the right to an abortion.
- **Critique:** Dobbs, joint dissent of Breyer, Sotomayor and Kagan, JJ. (same page as the source). <https://www.law.cornell.edu/supremecourt/text/19-1392>
- **Diagnosis:**
  > The Framers (both in 1788 and 1868) understood that the world changes. So they did not define rights by reference to the specific practices existing at the time. Instead, the Framers defined rights in general terms, to permit future evolution in their scope and meaning.
- **Reading:** The majority's inference needs the unstated premise that the scope of "liberty" is fixed by the specific practices of 1868; the dissent denies that the Framers meant rights to be so fixed.
- **Category:** hidden-premise

## R08. Reinhart and Rogoff: public debt above 90% of GDP and growth

- **Domain:** policy/economics
- **Source:** C. Reinhart and K. Rogoff, "Growth in a Time of Debt," NBER Working Paper 15639 (2010). <https://www.nber.org/system/files/working_papers/w15639/w15639.pdf>
- **Excerpt:**
  > First, the relationship between government debt and real GDP growth is weak for debt/GDP ratios below a threshold of 90 percent of GDP. Above 90 percent, median growth rates fall by one percent, and average growth falls considerably more.
- **Critique:** T. Herndon, M. Ash and R. Pollin, "Does High Public Debt Consistently Stifle Economic Growth? A Critique of Reinhart and Rogoff" (PERI Working Paper 322, 2013), abstract page. <https://www.peri.umass.edu/publication/item/526-does-high-public-debt-consistently-stifle-economic-growth-a-critique-of-reinhart-and-rogoff>
- **Diagnosis:**
  > find that coding errors, selective exclusion of available data, and unconventional weighting of summary statistics lead to serious errors that inaccurately represent the relationship between public debt and GDP growth among 20 advanced economies in the post-war period. […] contrary to RR, average GDP growth at public debt/GDP ratios over 90 percent is not dramatically different than when debt/GDP ratios are lower.
- **Reading:** The empirical premise (the 90% threshold effect) is wrong once the spreadsheet and weighting errors are corrected; the inference from premise to the stated finding is not what is disputed.
- **Category:** false-premise
- **Note:** The excerpt is a finding stated as a premise for a policy conclusion rather than a worded syllogism.

## R09. Hardin: the tragedy of the commons

- **Domain:** policy/economics
- **Source:** G. Hardin, "The Tragedy of the Commons," Science 162 (1968) (copy hosted by the Garrett Hardin Society). <https://www.garretthardinsociety.org/articles/art_tragedy_of_the_commons.html>
- **Excerpt:**
  > Adding together the component partial utilities, the rational herdsman concludes that the only sensible course for him to pursue is to add another animal to his herd. And another; and another.... But this is the conclusion reached by each and every rational herdsman sharing a commons. Therein is the tragedy. Each man is locked into a system that compels him to increase his herd without limit--in a world that is limited. Ruin is the destination toward which all men rush, each pursuing his own best interest in a society that believes in the freedom of the commons. Freedom in a commons brings ruin to all.
- **Critique:** E. Ostrom, Nobel Prize lecture "Beyond Markets and States: Polycentric Governance of Complex Economic Systems" (2009). <https://www.nobelprize.org/uploads/2018/06/ostrom_lecture.pdf>
- **Diagnosis:**
  > Garrett Hardin’s (1968) portrayal of the users of a common-pool resource – a pasture open to all – being trapped in an inexorable tragedy of overuse and destruction has been widely accepted since it was consistent with the prediction of no cooperation in a Prisoner’s Dilemma or other social dilemma games. […] Many presumed that all common-pool resources were owned by no one.
- **Reading:** The argument depends on unstated assumptions that users cannot communicate or make rules and that the resource is open to all; where those fail, the conclusion does not follow.
- **Category:** hidden-premise

## R10. Vote Leave: "the £350 million the EU takes every week"

- **Domain:** policy/economics
- **Source:** Vote Leave campaign poster and website text, as quoted in the UK Statistics Authority letter (original voteleavetakecontrol.org pages not opened). <https://osr.statisticsauthority.gov.uk/wp-content/uploads/sites/3/2016/04/Letter-from-Sir-Andrew-Dilnot-to-Norman-Lamb-MP-210416.pdf>
- **Excerpt:**
  > “Let’s give our NHS the £350 million the EU takes every week” […] “stop sending £350 million every week to Brussels and instead spend it on our priorities”
- **Critique:** Sir Andrew Dilnot (Chair, UK Statistics Authority), letter to Norman Lamb MP, 21 April 2016; summarised by Full Fact. <https://osr.statisticsauthority.gov.uk/wp-content/uploads/sites/3/2016/04/Letter-from-Sir-Andrew-Dilnot-to-Norman-Lamb-MP-210416.pdf> and <https://fullfact.org/blog/2016/apr/uk-statistics-authority-350-million-eu-membership-fee-potentially-misleading/>
- **Diagnosis:**
  > The £350 million figure that has been used by the Vote Leave campaign appears to relate to the UK's gross contributions to the EU, before the application of the UK's rebate. […] Without further explanation I consider these statements to be potentially misleading.
- **Reading:** The premise that £350m a week is sent to the EU uses a gross figure that ignores the rebate and flows back to the UK, so the spending conclusion rests on a misstated quantity.
- **Category:** false-premise

## R11. Obama: "If you like your health care plan, you’ll be able to keep your health care plan"

- **Domain:** policy/economics
- **Source:** President Obama, remarks to the American Medical Association annual conference, 15 June 2009 (White House archive transcript). <https://obamawhitehouse.archives.gov/the-press-office/remarks-president-annual-conference-american-medical-association>
- **Excerpt:**
  > If you like your doctor, you will be able to keep your doctor, period. […] If you like your health care plan, you'll be able to keep your health care plan, period. […] No one will take it away, no matter what.
- **Critique:** A. Holan, "Lie of the Year: ‘If you like your health care plan, you can keep it’," PolitiFact, 12 Dec 2013. <https://www.politifact.com/article/2013/dec/12/lie-year-if-you-like-your-health-care-plan-keep-it/>
- **Diagnosis:**
  > The Affordable Care Act tried to allow existing health plans to continue under a complicated process called “grandfathering,” which basically said insurance companies could keep selling plans if they followed certain rules. […] In practice, that meant insurers canceled plans that didn’t meet new standards.
- **Reading:** The guarantee ("no one will take it away") is false as stated, since the law itself caused insurers to cancel non-compliant plans; PolitiFact calls the promise impossible to keep.
- **Category:** false-premise

## R12. Card and Krueger: no employment effect of New Jersey’s minimum wage rise

- **Domain:** policy/economics
- **Source:** D. Card and A. Krueger, "Minimum Wages and Employment: A Case Study of the Fast Food Industry in New Jersey and Pennsylvania," NBER Working Paper 4509 (1993). <https://www.nber.org/system/files/working_papers/w4509/w4509.pdf>
- **Excerpt:**
  > Contrary to the central prediction of a text book model of the minimum wage, but consistent with a growing number of studies based on cross-sectional-time series comparisons of affected and unaffected markets or employers, we find no evidence that the rise in New Jersey's minimum wage reduced employment at fast-food restaurants in the state.
- **Critique:** D. Neumark and W. Wascher, "The Effect of New Jersey’s Minimum Wage Increase on Fast-Food Employment: A Re-Evaluation Using Payroll Records," NBER Working Paper 5224 (1995), abstract page. <https://www.nber.org/papers/w5224>
- **Diagnosis:**
  > We re-evaluate the evidence from Card and Krueger's (1994) New Jersey-Pennsylvania minimum wage experiment, using new data based on actual payroll records from 230 Burger King, KFC, Wendy's, and Roy Rogers restaurants in New Jersey and Pennsylvania. […] estimates of the employment effect of the New Jersey minimum wage increase from the payroll data lead to the opposite conclusion from that reached by CK.
- **Reading:** The inference from the survey comparison to "no employment effect" is not faulted; the objection is that the survey data are less reliable than payroll records, which show an employment decline.
- **Category:** false-premise

## R13. McAuliffe: the 77-cent wage gap "for working the same job"

- **Domain:** policy/economics
- **Source:** Terry McAuliffe campaign video (18 June 2013), as quoted by PolitiFact (the video itself was not opened). <https://politifact.com/factchecks/2013/jul/15/terry-mcauliffe/mcauliffe-says-women-earn-77-percent-mens-pay-same/>
- **Excerpt:**
  > “The gender wage gap is real, and women still earn about 77 cents for every dollar a man earns for working the same job,”
- **Critique:** S. Gorman, "McAuliffe says women earn 77 percent of men’s pay for same jobs," PolitiFact Virginia, 15 July 2013 (same page as the source). <https://politifact.com/factchecks/2013/jul/15/terry-mcauliffe/mcauliffe-says-women-earn-77-percent-mens-pay-same/>
- **Diagnosis:**
  > McAuliffe is wrong to say that the 77-cent figure describes the actual pay difference between men and women “working the same job.” The 77-cent figure compares the median pay of all full time, year-round male and female workers, regardless of occupation.
- **Reading:** A statistic about all full-time workers is reported as a statement about workers in the same job; the two comparison classes are different.
- **Category:** equivocation

## R14. Ioannidis: most published research findings are false

- **Domain:** science/medicine
- **Source:** J. Ioannidis, "Why Most Published Research Findings Are False," PLoS Medicine 2(8): e124 (2005). <https://journals.plos.org/plosmedicine/article?id=10.1371/journal.pmed.0020124>
- **Excerpt:**
  > There is increasing concern that in modern research, false findings may be the majority or even the vast majority of published research claims […] However, this should not be surprising. It can be proven that most claimed research findings are false.
- **Critique:** S. Goodman and S. Greenland, "Why Most Published Research Findings Are False: Problems in the Analysis," PLoS Medicine 4(4): e168 (2007). <https://journals.plos.org/plosmedicine/article?id=10.1371/journal.pmed.0040168>
- **Diagnosis:**
  > the mathematical argument in the PLoS Medicine paper underlying the “proof” of the title's claim has a degree of circularity. […] This is why, in the offered “proof,” the only study types that achieve a posterior probability of 50% or more (large RCTs [randomized controlled trials] and meta-analysis of RCTs) are those to which a prior probability of 50% or more are assigned.
- **Reading:** The "proof" builds in the conclusion through its assumed prior probabilities and evidential-weight model; with those assumptions the result is largely guaranteed.
- **Category:** hidden-premise

## R15. Great Barrington Declaration: focused protection and natural herd immunity

- **Domain:** science/medicine
- **Source:** Great Barrington Declaration (4 Oct 2020), gbdeclaration.org. <https://gbdeclaration.org/>
- **Excerpt:**
  > Our goal should therefore be to minimize mortality and social harm until we reach herd immunity. The most compassionate approach that balances the risks and benefits of reaching herd immunity, is to allow those who are at minimal risk of death to live their lives normally to build up immunity to the virus through natural infection, while better protecting those who are at highest risk.
- **Critique:** Alwan et al., "Scientific consensus on the COVID-19 pandemic: we need to act now" (John Snow Memorandum), The Lancet, 14 Oct 2020 (PMC copy opened; the Lancet page was blocked). <https://pmc.ncbi.nlm.nih.gov/articles/PMC7557300/>
- **Diagnosis:**
  > This is a dangerous fallacy unsupported by scientific evidence. […] Any pandemic management strategy relying upon immunity from natural infections for COVID-19 is flawed. […] Furthermore, there is no evidence for lasting protective immunity to SARS-CoV-2 following natural infection
- **Reading:** The strategy rests on the premise that infection-acquired immunity is lasting and will protect the vulnerable; the memorandum says that premise has no supporting evidence.
- **Category:** false-premise

## R16. Gilovich, Vallone and Tversky: no evidence of a hot hand

- **Domain:** science/medicine
- **Source:** T. Gilovich, R. Vallone and A. Tversky, "The Hot Hand in Basketball: On the Misperception of Random Sequences," Cognitive Psychology 17 (1985), abstract. <http://wexler.free.fr/library/files/gilovich%20(1985)%20the%20hot%20hand%20in%20basketball.%20on%20the%20misperception%20of%20random%20sequences.pdf>
- **Excerpt:**
  > Basketball players and fans alike tend to believe that a player’s chance of hitting a shot are greater following a hit than following a miss on the previous shot. However, detailed analyses of the shooting records of the Philadelphia 76ers provided no evidence for a positive correlation between the outcomes of successive shots. The same conclusions emerged from free-throw records of the Boston Celtics, and from a controlled shooting experiment with the men and women of Cornell’s varsity teams.
- **Critique:** J. Miller and A. Sanjurjo, "Surprised by the Gambler’s and Hot Hand Fallacies? A Truth in the Law of Small Numbers," Econometrica 86 (2018) (arXiv version). <https://arxiv.org/pdf/1902.01265>
- **Diagnosis:**
  > have mistakenly employed a biased selection procedure that is analogous to Jack’s […] Upon conducting a de-biased analysis we find that the long-standing conclusions of the canonical study are reversed.
- **Reading:** The test assumes that, for a fair coin-like shooter, the expected hit rate after a hit equals the base rate; selecting shots after streaks within finite sequences makes that expectation biased, so “no difference” was in fact evidence of a streak.
- **Category:** hidden-premise

## R17. Bem: nine experiments on precognition

- **Domain:** science/medicine
- **Source:** D. Bem, "Feeling the Future: Experimental Evidence for Anomalous Retroactive Influences on Cognition and Affect," J. Personality and Social Psychology 100 (2011), abstract. <https://scienceplusplus.org/metascience/assets/Bem2011.pdf>
- **Excerpt:**
  > This article reports 9 experiments, involving more than 1,000 participants, that test for retroactive influence by “time-reversing” well-established psychological effects so that the individual’s responses are obtained before the putatively causal stimulus events occur. […] The mean effect size (d) in psi performance across all 9 experiments was 0.22, and all but one of the experiments yielded statistically significant results.
- **Critique:** E.-J. Wagenmakers, R. Wetzels, D. Borsboom and H. van der Maas, "Why Psychologists Must Change the Way They Analyze Their Data: The Case of Psi," J. Personality and Social Psychology 100 (2011). <https://ejwagenmakers.com/2011/WagenmakersEtAl2011_JPSP.pdf>
- **Diagnosis:**
  > insufficient attention to the fact that the probability of the data given the hypothesis does not equal the probability of the hypothesis given the data (i.e., the fallacy of the transposed conditional) […] such as the probability of someone being dead given that he was lynched, a probability that is close to 1) is confused with the probability of the hypothesis given the data
- **Reading:** Significant results (improbable under the null) are treated as support for the psi hypothesis, which reverses the direction of the conditional probability.
- **Category:** invalid-form
- **Note:** Bem's abstract states the data; the move from significance to evidence for psi is the implicit inference that the critics attack.

## R18. Sally Clark: "1 in 73 million"

- **Domain:** science/medicine
- **Source:** Expert testimony of Professor Sir Roy Meadow, as quoted in R v Clark [2003] EWCA Crim 1020 (Court of Appeal judgment; transcription on netk.net.au). <http://www.netk.net.au/UK/SallyClark2.asp>
- **Excerpt:**
  > Yes, you have to multiply 1 in 8,543 times 1 in 8,543 and I think it gives that in the penultimate paragraph. It points out that its approximately a chance of 1 in 73 million. […] in England, Wales and Scotland there are about say 700,000 live births a year, so it is saying by chance that happening will occur about once every hundred years.
- **Critique:** "Convicted on Statistics?", Understanding Uncertainty (Winton Programme, University of Cambridge). <http://understandinguncertainty.org/node/545.html>
- **Diagnosis:**
  > The first mistake that emerges directly from the paragraph quoted above is the assumption of independence. […] He assumed that the death of Christopher Clark was independent of the death of Harry Clark. However, assuming that the figure of 8,543 was correct for one death, it clearly does not follow that 73 million is correct for two deaths.
- **Reading:** Squaring the single-death probability needs the unstated assumption that the two deaths in one family are independent. (The same article names a second mistake: the "Prosecutor’s Fallacy" of treating the probability of the innocent explanation as the probability of innocence.)
- **Category:** hidden-premise

## R19. John Snow: the Southwark and Vauxhall / Lambeth water natural experiment

- **Domain:** science/medicine
- **Source:** J. Snow, "Cholera and the water supply in the south districts of London in 1854," J. Public Health and Sanitary Review (1856) (text hosted by Michigan State University). <https://johnsnow.matrix.msu.edu/work.php/id=15-78-56/>
- **Excerpt:**
  > After commencing the inquiry I found that the circumstances were calculated for affording even more conclusive evidence than I had anticipated. The pipes of the two water companies not only passed down all the streets, but into nearly all the courts and alleys. A single house often had a different supply from that on either side. Each water company supplied alike both rich and poor, and thus there was a population of 300,000 persons, of various conditions and occupations, intimately mixed together, and divided into two groups by no other circumstance than the difference of water supply.
- **Critique:** D. Freedman, "Statistical Models and Shoe Leather," Sociological Methodology 21 (1991). <https://www.hse.ru/data/2012/11/21/1248365402/1%20Freedman%20(1991)%20Statistical%20Models%20and%20Shoe%20Leather.pdf>
- **Diagnosis:**
  > The story it tells is very persuasive. The force of the argument results from the clarity of the prior reasoning, the bringing together of many different lines of evidence, and the amount of shoe leather Snow was willing to use to get the data.
- **Reading:** Freedman presents Snow's reasoning as a model of sound inference from observational data and raises no gap in it.
- **Category:** sound
- **Note:** Snow is a standard example in epidemiology teaching, though not in logic textbooks.

## R20. Cornfield et al.: a spurious smoking association needs a confounder at least as strong

- **Domain:** science/medicine
- **Source:** J. Cornfield et al., "Smoking and Lung Cancer: Recent Evidence and a Discussion of Some Questions," J. National Cancer Institute 22 (1959) (IJE 2009 reprint). <http://www2.stat-athens.aueb.gr/~jpan/Cornfield.pdf>
- **Excerpt:**
  > If an agent, A, with no causal effect upon the risk of a disease, nevertheless, because of a positive correlation with some other causal agent, B, shows an apparent risk, r, for those exposed to A, relative to those not so exposed, then the prevalence of B, among those exposed to A, relative to the prevalence among those not so exposed, must be greater than r. Thus, if cigarette smokers have 9 times the risk of nonsmokers for developing lung cancer, and this is not because cigarette smoke in a causal agent, but only because cigarette smokers produce hormone X, then the proportion of hormone-X-producers among cigarette smokers must be at least 9 times greater than that of nonsmokers.
- **Critique:** M. Schield, "Cornfield’s Use of Causal Grammar" (2022). <https://www.statlit.org/pdf/2022-Schield-Cornfield.pdf>
- **Diagnosis:**
  > This argument is arguably the most important usage of an observational association as evidence for causation in the history of statistics. […] In the appendix, they showed that the association between confounder and outcome and between predictor and confounder had to be bigger than that between predictor and outcome in order to nullify or reverse the association.
- **Reading:** Schield accepts the derivation as correct and treats it as the standard for how such arguments are made.
- **Category:** sound

## R21. Marquis: why abortion is immoral

- **Domain:** ethics/philosophy
- **Source:** D. Marquis, "Why Abortion Is Immoral," Journal of Philosophy 86 (1989). <https://pdf.stafforini.com/marquis-1989-why-abortion-immoral.pdf>
- **Excerpt:**
  > The loss of one's life is one of the greatest losses one can suffer. The loss of one's life deprives one of all the experiences, activities, projects, and enjoyments that would otherwise have constituted one's future. Therefore, killing someone is wrong, primarily because the killing inflicts (one of) the greatest possible losses on the victim.
- **Critique:** A. Norcross, "Killing, Abortion, and Contraception: A Reply to Marquis," Journal of Philosophy 87 (1990). <https://spot.colorado.edu/~norcross/ReplyMarquis.pdf>
- **Diagnosis:**
  > Marquis admits that, if his account of the wrongness of killing and of abortion entails that contraception is also seriously immoral, “then there would appear to be a difficulty with the analysis of [the] essay” […] I shall claim not only that his answer is inadequate, but that an adequate answer is not available to him, and thus that his account fails to support the claim that the overwhelming majority of abortions are seriously immoral.
- **Reading:** The argument needs an unstated premise that contraception does not deprive a subject of a future like ours; Norcross argues Marquis cannot supply it.
- **Category:** hidden-premise

## R22. Searle: programs are not sufficient for minds

- **Domain:** ethics/philosophy
- **Source:** J. Searle, "Is the Brain’s Mind a Computer Program?" Scientific American (Jan 1990), as reproduced in MIT 24.09x course reading. <https://openlearninglibrary.mit.edu/assets/courseware/v1/3e5f68afe24add5d2057014be49384a4/asset-v1:MITx+24.09x+3T2019+type@asset+block/1_searle_mind_s_brain_a_computer_program__.pdf>
- **Excerpt:**
  > Computer programs are formal (syntactic). […] Human minds have mental contents (semantics). […] Syntax by itself is neither constitutive of nor sufficient for semantics. […] Programs are neither constitutive of nor sufficient for minds.
- **Critique:** Internet Encyclopedia of Philosophy, "The Chinese Room Argument" (commentary on the Churchlands’ reply; Churchland and Churchland’s own article was paywalled and not opened). <https://iep.utm.edu/chinese-room-argument/>
- **Diagnosis:**
  > The Churchlands criticize the crucial third “axiom” of Searle’s “derivation” by attacking his would-be supporting thought experimental result. […] This putative result, they contend, gets much if not all of its plausibility from the lack of neurophysiological verisimilitude in the thought-experimental setup.
- **Reading:** The derivation is valid; the critics locate the weak point in the third premise, whose support is said to depend on an unrepresentative serial set-up.
- **Category:** hidden-premise
- **Note:** The critique is reported second-hand (IEP summarising the Churchlands); the premises themselves are Searle's numbered axioms (the "Conclusion 1" line follows them in the same text).

## R23. Nozick: "whatever arises from a just situation by just steps is itself just"

- **Domain:** ethics/philosophy
- **Source:** R. Nozick, Anarchy, State, and Utopia (1974), "Distributive Justice" excerpt. <https://philosophyandlaw.org/Philosophers/Nozick/NozickExcerptFromAnarchyStateAndUtopia_preferred.pdf>
- **Excerpt:**
  > whatever arises from a just situation by just steps is itself just. The means of change specified by the principle of justice in transfer preserve justice. As correct rules of inference are truth-preserving, and any conclusion deduced via repeated application of such rules from only true premises is itself true, so the means of transition from one situation to another specified by the principle of justice in transfer are justice-preserving, and any situation actually arising from repeated transitions in accordance with the principle from a just situation is itself just.
- **Critique:** G. A. Cohen, Self-Ownership, Freedom, and Equality (1995), Introduction and ch. 1 (“Robert Nozick and Wilt Chamberlain: How Patterns Preserve Liberty”). <https://pdf.stafforini.com/cohen-1995-self-ownership-freedom-equality.pdf>
- **Diagnosis:**
  > I take a close look at the Nozickian formula that ‘whatever arises from a just situation by just steps is itself just’, and I show that its apparent self-evidence, on which Nozick trades, is illusory. […] But is (2) true? Does liberty always preserve justice?
- **Reading:** Cohen disputes the stated principle that justice-preserving steps must preserve justice; the premise is normative, so the dispute is not factual.
- **Category:** false-premise
- **Note:** The disputed premise is moral rather than empirical; classed as false-premise because a stated premise is denied while the inference is not attacked.

## R24. Gettier: justified true belief is not sufficient for knowledge

- **Domain:** ethics/philosophy
- **Source:** E. Gettier, "Is Justified True Belief Knowledge?" Analysis 23 (1963) (hypertext transcription). <https://www.ditext.com/gettier/gettier.html>
- **Excerpt:**
  > In this case, Smith is clearly justified in believing that (e) is true. But imagine, further, that unknown to Smith, he himself, not Jones, will get the job. And, also, unknown to Smith, he himself has ten coins in his pocket. Proposition (e) is then true, though proposition (d), from which Smith inferred (e), is false. In our example, then, all of the following are true: ( i ) (e) is true, ( ii ) Smith believes that (e) is true, and ( iii ) Smith is justified in believing that (e) is true. But it is equally clear that Smith does not know that (e) is true
- **Critique:** Stanford Encyclopedia of Philosophy, "The Analysis of Knowledge," §3. <https://plato.stanford.edu/entries/knowledge-analysis/>
- **Diagnosis:**
  > It is nearly universally accepted amongst contemporary epistemologists that there are counterexamples to the analysis of knowledge as justified true belief. […] it is widely accepted that they are not themselves sufficient.
- **Reading:** The encyclopedia entry reports near-universal acceptance of the counterexample argument and finds no gap in it.
- **Category:** sound
- **Note:** Canonical in epistemology; included as a control.

## R25. Singer: the principle of sacrifice

- **Domain:** ethics/philosophy
- **Source:** P. Singer, "Famine, Affluence, and Morality," Philosophy and Public Affairs 1 (1972). <https://spot.colorado.edu/~norcross/Wh1.pdf>
- **Excerpt:**
  > if it is in our power to prevent something bad from happening, without thereby sacrificing anything of comparable moral importance, we ought, morally, to do it. By "without sacrificing anything of comparable moral importance" I mean without causing anything else comparably bad to happen, or doing something that is wrong in itself, or failing to promote some moral good, comparable in significance to the bad thing that we can prevent.
- **Critique:** R. Miller, "Beneficence, Duty and Distance," Philosophy & Public Affairs 32 (2004). <https://pdf.stafforini.com/miller-2004-beneficence-duty-and.pdf>
- **Diagnosis:**
  > the crucial difference between the principles is what gets scrutinized: the impact, on particular occasions, of particular choices, or the impact of an underlying attitude on a life as a whole. […] No purchase prohibited by Singer’s principle is morally significant, but the loss imposed by enduring commitment to the principle is, i.e., it is the sort of loss that can make it all right to embrace a less demanding commitment, which would otherwise be morally inadequate.
- **Reading:** Whether "sacrificing anything of comparable moral importance" is assessed per occasion or for a lifelong policy is left open, and the answer changes whether the principle demands what Singer says.
- **Category:** ambiguity

## R26. Obama: "If you’ve got a business — you didn’t build that"

- **Domain:** everyday/public discourse
- **Source:** President Obama, campaign remarks in Roanoke, Virginia, 13 July 2012 (White House archive transcript). <https://obamawhitehouse.archives.gov/the-press-office/2012/07/13/remarks-president-campaign-event-roanoke-virginia>
- **Excerpt:**
  > If you were successful, somebody along the line gave you some help. There was a great teacher somewhere in your life. Somebody helped to create this unbelievable American system that we have that allowed you to thrive. Somebody invested in roads and bridges. If you’ve got a business -- you didn’t build that. Somebody else made that happen. The Internet didn’t get invented on its own. Government research created the Internet so that all the companies could make money off the Internet.
- **Critique:** E. Kiely, "‘You Didn’t Build That,’ Uncut and Unedited," FactCheck.org, 23 July 2012. <https://www.factcheck.org/2012/07/you-didnt-build-that/>
- **Diagnosis:**
  > There’s no question Obama inartfully phrased those two sentences, but it’s clear from the context what the president was talking about. He spoke of government — including government-funded education, infrastructure and research — assisting businesses to make what he called “this unbelievable American system that we have.”
- **Reading:** The referent of "that" (the business versus the roads, bridges and research just mentioned) is fixed only by context; read as the business, the sentence says something different from what was meant.
- **Category:** ambiguity

## R27. Inhofe’s snowball on the Senate floor

- **Domain:** everyday/public discourse
- **Source:** Sen. James Inhofe, Senate floor remarks, 26 Feb 2015, as quoted by CNN (also in Congressional Record S1138, whose column-interleaved text was opened but not used for the quotation). <https://www.cnn.com/2015/02/26/politics/james-inhofe-snowball-climate-change>
- **Excerpt:**
  > In case we have forgotten because we keep hearing that 2014 has been the warmest year on record, […] I asked the chair, do you know what this is? It’s a snowball just from outside here. So it’s very, very cold out. Very unseasonable.
- **Critique:** The Weather Guys (University of Wisconsin-Madison SSEC), "Do snowballs in Washington, D.C., count as evidence against global warming?", 9 March 2015. <https://wxguys.ssec.wisc.edu/2015/03/09/do-snowballs-in-washington-d-c-count-as-evidence-against-global-warming/>
- **Diagnosis:**
  > this set of circumstances makes the point that local weather and global scale climate change are not always in step with one another at a specific location. […] this past winter (December/January/February) registered the smallest average areal extent of lower tropospheric cold air since records began in 1948.
- **Reading:** A local, short-term cold observation is offered against a global, long-term warming claim; the critics say the two are not tied together as the argument assumes.
- **Category:** hidden-premise

## R28. Bill Nye’s bet with Tucker Carlson

- **Domain:** everyday/public discourse
- **Source:** Bill Nye, video response to Tucker Carlson (Mar 2017), transcript on Big Think. <https://bigthink.com/hard-science/bill-nye-on-tucker-carlson/>
- **Excerpt:**
  > you know what else Mr. Carlson, I’ll bet you $10,000 that 2010-2020 will be the hottest decade on record. […] 2016 was the hottest year on record. And your guys, the people that Fox News heretofore supports in this would not take either bet - $40,000. Wouldn’t take the bet.
- **Critique:** Washington Examiner commentary, "Apparently, Bill Nye never took basic logic in college". <https://www.washingtonexaminer.com/red-alert-politics/579846/apparently-bill-nye-never-took-basic-logic-in-college/>
- **Diagnosis:**
  > in challenging someone to this bet he commits a logical fallacy. Specifically, it is the logical fallacy of affirming the consequent. […] The problem is that nobody is questioning that the consequent is there. They are questioning what is the cause.
- **Reading:** The critic reads the bet as "if man-made warming is real, this year is hotter; this year is hotter; so it is real."
- **Category:** invalid-form
- **Note:** The argument is implicit in a challenge rather than asserted, and the critic's reading of its form is itself contestable; recorded as the published diagnosis.

## R29. Larson: Republicans "have the power to overturn the order and refuse to do it"

- **Domain:** everyday/public discourse
- **Source:** Sen. Chris Larson (D-WI), tweet of 23 Sept 2020, as quoted by PolitiFact (the tweet itself was not opened). <https://politifact.com/factchecks/2020/sep/25/chris-larson/yes-republicans-could-end-evers-state-emergency-an/>
- **Excerpt:**
  > Whenever you see a WI Republican bemoan the Governor’s mask mandate, remember these 2 things […] 1) They have the power to overturn the order by joint resolution and they refuse to do it.
- **Critique:** E. Litke, "Yes, Republicans could end Evers’ state of emergency anytime," PolitiFact Wisconsin, 25 Sept 2020 (same page as the source). <https://politifact.com/factchecks/2020/sep/25/chris-larson/yes-republicans-could-end-evers-state-emergency-an/>
- **Diagnosis:**
  > Larson is exactly right. Republicans could end Evers’ order any time, if they got a majority vote in the chambers they control. […] We rate this claim True.
- **Reading:** The fact-check confirms the premises (the statute allows it; Republicans hold both chambers) and the conclusion drawn from them.
- **Category:** sound

## R30. Portman: the Buffett Rule raises "enough to pay one week’s interest on the national debt"

- **Domain:** policy/economics
- **Source:** Sen. Rob Portman, Politico column, 16 Apr 2012, as quoted by PolitiFact (the column itself was not opened). <https://politifact.com/factchecks/2012/apr/23/rob-portman/rob-portman-says-buffett-rule-would-raise-just-eno/>
- **Excerpt:**
  > the new tax will bring in less than $5 billion per year. That represents 0.4 percent of annual individual income taxes paid — or enough to pay one week’s interest on the national debt.
- **Critique:** T. Feran, "Rob Portman says Buffett Rule would raise just enough to cover 1 week’s interest on national debt," PolitiFact Ohio, 23 Apr 2012 (same page as the source). <https://politifact.com/factchecks/2012/apr/23/rob-portman/rob-portman-says-buffett-rule-would-raise-just-eno/>
- **Diagnosis:**
  > We followed the steps, checked the sources and confirmed the accuracy of Portman’s figures. […] Portman’s statement on the amount the Buffett Rule would raise and how that compares to interest on the national debt is accurate. On the Truth-O-Meter, his claim rates True.
- **Reading:** The arithmetic and sources check out. The fact-check adds context (current-law versus current-policy baselines; deficit versus debt) but does not fault the reasoning.
- **Category:** sound

## Summary

### Entries by category

| Category | Count | Entries |
|---|---|---|
| hidden-premise | 9 | R02, R07, R09, R14, R16, R18, R21, R22, R27 |
| ambiguity | 4 | R05, R06, R25, R26 |
| equivocation | 3 | R03, R04, R13 |
| invalid-form | 2 | R17, R28 |
| false-premise | 7 | R01, R08, R10, R11, R12, R15, R23 |
| sound | 5 | R19, R20, R24, R29, R30 |
| **Total** | 30 | |

### Entries by domain

| Domain | Count | Entries |
|---|---|---|
| law | 7 | R01, R02, R03, R04, R05, R06, R07 |
| policy/economics | 7 | R08, R09, R10, R11, R12, R13, R30 |
| science/medicine | 7 | R14, R15, R16, R17, R18, R19, R20 |
| ethics/philosophy | 5 | R21, R22, R23, R24, R25 |
| everyday/public discourse | 4 | R26, R27, R28, R29 |
| **Total** | 30 | |

### Domain by category

| Domain | hidden-premise | ambiguity | equivocation | invalid-form | false-premise | sound |
|---|---|---|---|---|---|---|
| law | 2 | 2 | 2 | 0 | 1 | 0 |
| policy/economics | 1 | 0 | 1 | 0 | 4 | 1 |
| science/medicine | 3 | 0 | 0 | 1 | 1 | 2 |
| ethics/philosophy | 2 | 1 | 0 | 0 | 1 | 1 |
| everyday/public discourse | 1 | 1 | 0 | 1 | 0 | 1 |
