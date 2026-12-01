# The Categorical Imperative: Kant Scholarship for a Faithful Formalization

This report covers the Kant scholarship we need in order to formalize the categorical imperative (CI) in our language without smuggling in assumptions. It maps the argument of the *Groundwork of the Metaphysics of Morals* (1785; Akademie-Ausgabe vol. 4, hereafter `4:xxx`), with line-level Akademie anchors that were checked against the online Akademie text at korpora.org. It surveys the main interpretations of the universalizability test: logical, teleological, and practical contradiction (Korsgaard 1985); O'Neill; Kleingeld's volitional self-contradiction reading; Allison; Wood; Herman; and the decision-theoretic reconstruction by Braham and van Hees. It also catalogs the known false positives and false negatives, the debate over whether the formulas are equivalent, and the *Groundwork* III deduction (freedom, the reciprocity thesis, the circle, the two standpoints) together with the later "fact of reason" (`5:31`). The report ends in a draft **premise catalog** (P1–P50) and a **definition catalog** (D1–D16). Every premise is tagged with its textual anchor, the interpretation it belongs to, and the targets that need it: (a) FUL derivation, (b) contradiction tests, (c) equivalence of formulas, (d) GW III, (e) countermodels. Other agents cover argumentation frameworks and prior machine formalizations; I mention them here only where they bear on modelling choices.

## Key takeaways for this project

- **There is no single "Kant's argument" to formalize; there is a family.** Kant's text supports at least four incompatible readings of the contradiction in the FUL test: logical, teleological, practical, and volitional self-contradiction. Korsgaard notes that "language supporting all [three interpretations] can be found in Kant's texts, and it seems possible that he was not aware of the differences among them" (quoted in Crawford 2002). The language needs **named, swappable theory modules** (e.g. `interpretation logical`, `interpretation practical`) on top of a shared vocabulary. Each verdict on the four examples should be reported per module.
- **The maxim is the unit of evaluation, and it is a structured term, not a proposition.** The standard form is "I will A in C in order to E" (SEP §4; Allison's six features of a maxim, via Green 2023). Our core logic needs a first-class sort `Maxim` with projections `act`, `circumstance`, `end`, plus an agent. **The description of the maxim is an explicit, user-supplied premise.** Most counterexamples (tennis at 10 a.m., clockwork trains, maxims that name "this person on this date") come from how the maxim is described, so the kernel must never infer the description.
- **"Universalizing a maxim" is a counterfactual world-construction.** In the Formula of the Law of Nature (FLN) the agent imagines the maxim "were to become by your will a universal law of nature" (`4:421.18–19`). We need a modal operator `under-universal(m, φ)` (or a world-update `w ⊕ law(m)`) together with **explicit bridge laws about the social and natural world**, e.g. "if everyone false-promises when in need, nobody accepts promises in such circumstances". Kant leaves these as tacit empirical premises (O'Neill introduced empirical premises to generate the contradiction, per Kleingeld 2017). Every one of them must be a named axiom.
- **"Willing" needs its own attitude logic, separate from belief and obligation.** The contradiction-in-will test, the hypothetical imperative "whoever wills the end wills the means" (`4:417.08`), the "necessary end" of happiness (`4:415.32`), and "as a rational being he necessarily wills that his faculties be developed" (`4:423`) are all closure and consistency principles over a *willing* operator `W_a`. Plan a normal-ish modal operator for willing with **means–end closure as an axiom schema we can switch off**. This axiom carries most of the weight in Korsgaard's practical reading.
- **The FUL derivation at `4:420–421` is short but has a famous gap.** The step from "the imperative contains nothing but the necessity that the maxim conform to universal law as such" to "act only on maxims you can will as universal law" is where Hegel's emptiness objection and Hill's "gap" bite (SEP §10). The formal derivation should go through only with an explicit **bridging premise**, P11 "conformity to law as such = universalizability of one's maxim". That premise is our first candidate for a countermodel (target e).
- **Perfect and imperfect duties do not map onto plain O/P/F of standard deontic logic.** Contradiction-in-conception (CC) failures give strict duties that admit "no exception in favor of inclination" (`4:421n`). Contradiction-in-will (CW) failures give wide, "meritorious" duties: adopting an end, with latitude in how to pursue it (`4:424`). The deontic layer needs **maxim-level prohibitions** and **end-adoption obligations**, not just act-level O(p).
- **Equivalence of the formulas is Kant's assertion, not his proof.** At `4:436.08–10` Kant says the formulas are "at bottom only so many formulae of the very same law" and that each unites the other two. Commentators disagree on what equivalence means: sameness of meaning, interderivability, or (Allison 2011, per SEP §9) the same extension of duties. We should prove **extensional equivalence relative to a fixed maxim domain and explicit bridge premises**, and treat stronger claims as open. Expect the Formula of Humanity (FH) to need synthetic premises: Kant himself calls the end-in-itself claim a "postulate" (`4:429n`; SEP §9).
- **GW III is a dependency graph with a self-confessed cycle.** Kant admits "a sort of circle" (`4:450.18`). Freedom is assumed in order to ground the moral law, and the moral law is then used to ascribe freedom. He claims the circle is broken by the two standpoints (`4:452.25`) and by the spontaneity of reason (`4:452.18`). Our proof objects should expose this as an **acyclicity check on the premise-dependency graph**, which makes a good showcase for the system. Standpoints should be modelled as **indices or contexts** (sensible vs. intelligible), not as two ontologies; the "two-aspect" vs. "two-world" question stays open (SEP §1).
- **Model the "great reversal" as two alternative axiom bases.** In GW III, freedom leads to the moral law. In the second *Critique*, the "fact of reason" (`5:31.24`) leads from the moral law to freedom, and freedom and unconditional practical law "reciprocally refer to each other" (`5:29.24`). The two directions use different primitive axioms. The system should let us state both and **show which premises each needs**, a direct instance of target (e).
- **Known counterexamples are ready-made regression tests and countermodel seeds.** These include false negatives (tennis at 10 a.m. Sunday, the clockwork train), false positives (maxims made specific to a time and person; "natural" violence that needs no practice), mixed maxims (Parfit), and the result that agent-neutral consequentialist and egoist maxims pass FUL under a decision-theoretic reading (Braham and van Hees 2015). Each should become a test file that must give the *expected* verdict under each interpretation module.
- **Citations should be structured data.** Use `Ak vol:page.line` anchors (German original, korpora.org) and quote the public-domain **Abbott translation** (Project Gutenberg #5682). Abbott does not print Ak pagination, so we must maintain an `Abbott paragraph → Ak page` mapping ourselves.

## Findings

### 1. Texts, translations, and citation convention

- **Convention.** Kant scholarship cites the Akademie edition (*Kants gesammelte Schriften*, Königlich Preußische Akademie der Wissenschaften, Berlin 1900–) by volume and page. The *Groundwork* (GMS/G) is vol. 4, pp. 385–463. The *Critique of Practical Reason* (KpV) is vol. 5, the *Metaphysics of Morals* (MS/MM) vol. 6, and the *Critique of Pure Reason* is cited by A/B pagination. Most modern translations print Ak numbers in the margin (SEP bibliography). Kleingeld writes `GMS, AA 04: 421`; the SEP writes `G 4:421`. **Recommendation:** use `G 4:421` in prose and `Ak 4:421.07` (page.line) in machine metadata.
- **Line-level anchors.** korpora.org serves the Akademie text page by page with line numbers (`https://korpora.org/kant/aa04/421.html`). I used it to check every anchor in this report: e.g. FUL at `4:421.07`, FLN at `4:421.18–19`, the "so many formulae" passage at `4:436.08–09`, the circle at `4:450.18`, the fact of reason at `5:31.24`.
- **Public-domain English.** T. K. Abbott's translation, *Fundamental Principles of the Metaphysic of Morals*, is on Project Gutenberg as eBook #5682 (Gutenberg returned HTTP 503 during this session; I read a PDF mirror of the same text). Abbott died in 1913 and the translation dates from the 19th century [publication year 1873/1879/1895 not verified in this session]. It is public domain in the US and in life+70 jurisdictions. Abbott's *Critique of Practical Reason* is Gutenberg #5683. Abbott's English is archaic ("thou canst") and does not carry Ak pagination. Modern standard translations (Gregor, Cambridge 1996; Wood; Timmermann) are under copyright: we may cite them, but should not bulk-quote them into the repository.
- Abbott renderings of the key formulas, from the Gutenberg text:
  - FUL (`4:421.07`): "Act only on that maxim whereby thou canst at the same time will that it should become a universal law."
  - FLN (`4:421.18`): "Act as if the maxim of thy action were to become by thy will a universal law of nature."
  - FH (`4:429.10`): "So act as to treat humanity, whether in thine own person or in that of any other, in every case as an end withal, never as means only."
  - FA (`4:431.16–18`): "the idea of the will of every rational being as a universally legislating will."
  - FKE (`4:439.01–02`): "Act according to the maxims of a member of a merely possible kingdom of ends legislating in it universally."
  - Unity (`4:436.08–09`): "so many formulae of the very same law, and each of itself involves the other two."
  - Section I preview (`4:402.08–09`): "I am never to act otherwise than so that I could also will that my maxim should become a universal law."

### 2. The argument of the *Groundwork*, section by section

| Ak | Claim (paraphrase; Abbott quotation where given) | Role in our formalization |
|---|---|---|
| 4:387–392 (Preface) | Need for a *pure* moral philosophy free of anything empirical; the treatise is "nothing more than the investigation and establishment of the supreme principle of morality" (4:392, Abbott). | Methodological constraint: the FUL derivation (target a) must use only conceptual premises; empirical premises are allowed only in *applying* the test. |
| 4:393.06 | "Nothing can possibly be conceived … which can be called good without qualification, except a good will." | D-level: `GoodWithoutQualification(x) ↔ x = good will`. Starting datum of the analytic regress. |
| 4:394.25 | The good will would "shine like a jewel" even if powerless; its value does not depend on results. | Value is not consequentialist; excludes outcome-based premises. |
| 4:397–399 | Acting *in conformity with* duty vs. *from* duty (shopkeeper, sympathetic person, gout example); only the latter has moral worth. | Motive-level predicates; not needed for FUL validity, but needed if we formalize moral worth. |
| 4:399–400 | Second proposition: the moral worth of an action lies in the *maxim*, not in the purpose. | Evaluation targets maxims. |
| 4:400.18–19 | Third proposition: "Duty is the necessity of acting from respect for the law." | D: duty. |
| 4:400n | "A maxim is the subjective principle of volition"; the objective principle is the practical law. | D: maxim vs. law. |
| 4:402.08–09 | Preview of FUL: "I am never to act otherwise than so that I could also will that my maxim should become a universal law." | First statement of the principle; derived from "conformity to law as such". |
| 4:403.21 | False-promise example in Section I; "canst thou also will that thy maxim should be a universal law?" | First test case. |
| 4:412.27 | Only a rational being "has the faculty of acting according to the conception of laws, that is according to principles, i.e. have a will"; will = practical reason. | D: will. |
| 4:413–414 | Imperatives express "ought"; they hold for imperfectly rational wills; "no imperatives hold for the Divine will, or in general for a holy will". | Agent sorts: holy will vs. finite will; imperatives apply only to the latter. |
| 4:414.12 | "All imperatives command either hypothetically or categorically." | Core dichotomy (D). |
| 4:415 | Hypothetical imperatives are problematic (possible ends) or assertoric (actual end); happiness is an end all finite rational beings have "by a natural necessity" (4:415.32). | Premise: happiness as a necessary end (CW-test examples 3–4). |
| 4:416.10 | The categorical imperative "concerns not the matter of the action … but its form"; the imperative of morality. Rules of skill, counsels of prudence, commands of morality (4:416–417). | D: categorical imperative. |
| 4:417.08 | "Whoever wills the end, wills also (so far as reason decides his conduct) the means in his power" – analytic. | Axiom schema for willing; central to the practical interpretation. |
| 4:418–419 | Happiness is an indeterminate ideal of imagination, so prudence yields only counsels. | Limits the use of happiness premises. |
| 4:419–420 | The possibility of a categorical imperative cannot be shown by example and is a synthetic a priori practical proposition; postponed to Section III. | Marks the boundary between target (a) (analytic content) and target (d) (synthetic validity). |
| 4:420.19–4:421.07 | **Derivation of FUL.** For a hypothetical imperative we do not know its content until the condition is given; for a categorical one we know at once what it contains, since besides the law it contains only the necessity that the maxim conform to this law, and the law has no condition. So "nothing remains but the general statement that the maxim of the action should conform to a universal law". Hence FUL. | Target (a); see §3. |
| 4:421.18–19 | **FLN**, motivated because "universality of law" constitutes "nature" in the formal sense. | Introduces the counterfactual "world where the maxim is a law of nature". |
| 4:421.21–23 + n. | Duties divided into to-self/to-others and perfect/imperfect. The footnote reserves the division for a future *Metaphysics of Morals*; a perfect duty admits no exception in favor of inclination. | Four-cell typology of the examples. |
| 4:421–423 | **Four examples** (suicide, false promise, talents, beneficence); see §4. | Target (b). |
| 4:424.04–… | **CC vs. CW.** Some maxims "cannot without contradiction be even conceived as a universal law of nature"; for others "it is impossible to will" this, "since such a will would contradict itself". The former violate strict duty, the latter "laxer (meritorious)" duty. When we transgress, we do not actually will the maxim as universal law but make an exception for ourselves; "contradiction in our own will" (4:424.22). | Target (b): two tests, two duty types. |
| 4:425–427 | The principle must not come from human nature; subjective vs. objective ends; incentives (*Triebfeder*) vs. motives (*Bewegungsgrund*). | D: end, subjective/objective. |
| 4:428 | Something "whose existence has in itself an absolute worth" would be the ground of a categorical imperative; "man and generally any rational being exists as an end in himself" (4:428.08); persons vs. things. | Premise for FH. |
| 4:429.01–10 | "Rational nature exists as an end in itself"; each person necessarily represents their own existence this way (subjective principle), and every other rational being does so "on the same rational ground", hence an objective principle; **FH**; footnote: this is "a postulate" to be grounded in Section III. | Target (c): FH needs P-postulate. |
| 4:429–430 | Four examples re-run under FH; footnote rejecting the Golden Rule (*quod tibi non vis fieri*) as derivative (4:430n). | Target (c): test equivalence on same cases. |
| 4:430.29 | Humanity as end-in-itself is "the supreme limiting condition of every man's freedom of action". | FH as constraint ("negative end"). |
| 4:431.12–18 | Ground of all practical legislation lies objectively in the rule and form (first principle), subjectively in the end (second principle); "hence follows the third practical principle": **the idea of the will of every rational being as a universally legislating will** (FA). | Kant's own derivation order: FUL + FH ⟹ FA. |
| 4:432 | A will that gives universal law cannot depend on any interest; this marks the categorical imperative off from all others. | Interest-independence premise. |
| 4:433.10–11 | "Principle of the **Autonomy** of the will in contrast with every other which I accordingly reckon as **Heteronomy**." | D: autonomy, heteronomy. |
| 4:433.17 | Kingdom: "the union of different rational beings in a system by common laws" (*systematische Verbindung*), abstracting from personal differences and private ends; "only an ideal" (4:433.32). | D: kingdom of ends. |
| 4:434.31–32 | "In the kingdom of ends everything has either value [*Preis*] or dignity [*Würde*]"; what has a price can be replaced by an equivalent; what is above all price has dignity. | D: price/dignity. |
| 4:436.06–07 | "Autonomy then is the basis of the dignity of human and of every rational nature." | Bridge FA→FH. |
| 4:436.08–… | **Unity:** "so many formulae of the very same law", differing "rather subjectively than objectively practical", "to bring an idea of the reason nearer to intuition … and thereby nearer to feeling". Every maxim has (1) a form (universality), (2) a matter (an end), (3) a complete determination (the kingdom of ends), progressing through the categories of unity, plurality, totality (4:436.15–28). | Target (c). |
| 4:437.10 | Summary formula: "act always on such a maxim as thou canst at the same time will to be a universal law"; a will that "can never contradict itself". | Self-consistency of will as the master criterion. |
| 4:438–439 | Kingdom of ends by analogy with kingdom of nature; **FKE** (4:439.01–02); the paradox that respect for a mere idea is an inflexible precept. | Target (c). |
| 4:440.14–18 | "Autonomy of the will is that property of it by which it is a law to itself (independently of any property of the objects of volition)." It cannot be proved by mere analysis that this rule is an imperative, "since it is a synthetic proposition". | Pivot to GW III. |
| 4:441–444 | Heteronomy as the source of all spurious principles: empirical (happiness, moral sense) and rational (perfection, divine will); the imperative is then conditional (4:444.03). | Countermodel generator: heteronomous theories. |
| 4:444–445 | "Whoever then holds morality to be anything real, and not a chimerical idea without any truth, must likewise admit the principle of it that is here assigned. This section then, like the first, was merely analytical" (Abbott). Showing that morality is no *Hirngespinst* (4:445.08) requires a synthetic use of pure practical reason. | Target (a) yields only the conditional "if morality is real (there is a CI), its principle is autonomy/FUL". |
| 4:446.07–14 | Will as "a kind of causality"; negative freedom = efficacy independent of alien causes; a positive concept flows from it. | Target (d). |
| 4:446–447 | "What else then can freedom of the will be but autonomy?"; "a free will and a will subject to moral laws are one and the same" (4:447.07) — **the reciprocity thesis**. The principle that an absolutely good will is one whose maxim can contain itself as universal law is still synthetic (4:447.10) and needs a "third term". | Target (d). |
| 4:447–448 | Freedom must be ascribed to every rational being with a will; "every being that cannot act except under the idea of freedom is just for that reason in a practical point of view really free" (4:448.05); reason cannot consciously take direction from outside. | Target (d): the "idea of freedom" premise. |
| 4:449–450 | Of the interest attaching to the ideas of morality; "there is a sort of circle here" (4:450.18). | Target (d): cycle detection. |
| 4:450–453 | Two standpoints: a rational being regards itself as belonging to the world of sense (under laws of nature, heteronomy) and to the world of understanding (under laws grounded in reason) (4:452.25–28); reason's pure spontaneity in producing ideas (4:452.18); the "hidden circle" is thereby removed (4:453.04). | Target (d): standpoint indices. |
| 4:453–455 | "How is a categorical imperative possible?": because the idea of freedom makes me a member of an intelligible world; the categorical ought is a synthetic a priori proposition (4:454.11). | Target (d): conclusion. |
| 4:455–463 | "Of the Extreme Limits of all Practical Philosophy" (4:455.10): freedom vs. natural necessity is no contradiction; how pure reason can be practical cannot be explained; "we comprehend its incomprehensibility" (4:463.30). | Scope limit: some claims are explicitly *not* provable; the formalization must not claim more. |

### 3. The derivation of FUL (target a)

Kant gives the derivation twice: in Section I (`4:402`), from the concept of duty, and in Section II (`4:420.19–4:421.07`), from the bare concept of a categorical imperative. A reconstruction of the Section II version that makes every step explicit:

1. An imperative represents an action as practically necessary for a will that does not necessarily conform to the objective principle (`4:413–414`).
2. A hypothetical imperative's content depends on a condition (an end that is willed). A categorical imperative has no such condition (`4:414.12–23`, `4:416.10`).
3. Besides the law, an imperative contains only the necessity that the maxim conform to the law (`4:420.28`, with the footnote defining maxim).
4. A categorical imperative's law "contains no conditions restricting it". So "there remains nothing but the general statement that the maxim of the action should conform to a universal law" (Abbott, `4:420–421`).
5. That conformity is the only thing the imperative "properly represents as necessary".
6. ∴ "Act only on that maxim whereby thou canst at the same time will that it should become a universal law" (`4:421.07`).

**Hidden premises a kernel will force into the open:**

- **Exhaustiveness.** The content of an imperative = (law) + (necessity of maxim–law conformity). Nothing else, e.g. no matter or end, can enter.
- **Conditionality has a single source.** The only source of a condition on a practical law is a presupposed end (contrast Schroeder's wide/narrow-scope debate on hypothetical imperatives, SEP §4).
- **The "conformity → universalizability" bridge.** "The maxim conforms to universality of law as such" is read as "I can *will* my maxim *as* a universal law." This is the inferential step critics single out. Hill, as reported in SEP §10, notes it is unclear how a requirement to conform to universally valid law yields "the more substantial and controversial claim" that maxims must be tested by FLN. Hegel's emptiness charge (discussed by Kleingeld; see the Philosophia exchange in Sources) targets the same step. If maxims contain arbitrary content, then without substantive background premises nothing follows.
- **Existence is not established.** The derivation yields only the conditional "if there is a categorical imperative, it is FUL". Kant says so (`4:425`, `4:444–445`), and SEP §1 stresses that the analytic arguments of Sections I–II show only that the CI is the supreme principle "*if there is such a principle*".
- **FUL ⇒ FLN.** The move rests on the formal sense of "nature" as "the existence of things so far as it is determined by general laws" (Abbott, `4:421`). Kleingeld (2017) and others note that FLN adds the counterfactual reading ("as if … by thy will a law of nature"), which is where world-modelling enters.

### 4. The four examples (target b)

Kant states each maxim in the first person and diagnoses it. The Abbott wording below is quoted from the Gutenberg text.

| # | Duty type (`4:421n`) | Maxim (Abbott) | Kant's diagnosis | Test |
|---|---|---|---|---|
| 1 | Perfect, to self | "From self-love I adopt it as a principle to shorten my life when its longer duration is likely to bring more evil than satisfaction." (`4:422`) | "a system of nature of which it should be a law to destroy life by means of the very feeling whose special nature it is to impel to the improvement of life would contradict itself and, therefore, could not exist as a system of nature" | CC; the reasoning is overtly *teleological* (the natural function of self-love). |
| 2 | Perfect, to others | "When I think myself in want of money, I will borrow money and promise to repay it, although I know that I never can do so." (`4:422`) | universalized, "the promise itself would become impossible, as well as the end that one might have in view in it, since no one would consider that anything was promised to him" | CC; the paradigm case for logical and practical readings. |
| 3 | Imperfect, to self | Neglect of one's natural gifts to "devote their lives merely to idleness, amusement, and propagation of their species— in a word, to enjoyment" (`4:422–423`) | "a system of nature could indeed subsist with such a universal law … but he cannot possibly will that this should be a universal law of nature … For, as a rational being, he necessarily wills that his faculties be developed" | CW; needs a "necessary end" premise. |
| 4 | Imperfect, to others | "Let everyone be as happy as Heaven pleases … I will take nothing from him nor even envy him, only I do not wish to contribute anything to his welfare or to his assistance in distress!" (`4:423`) | Such a law could exist, but "a will which resolved this would contradict itself, inasmuch as many cases might occur in which one would have need of the love and sympathy of others" | CW; needs "agent will need help" and "agent necessarily wills own happiness". |

Under FH (`4:429–430`) the same four cases are re-run:

1. The suicide "uses a person merely as a mean"; "a man is not a thing".
2. The false promiser uses another "merely as a mean, without the latter containing at the same time the end in himself".
3. Neglecting talents fails to *harmonize with* humanity as an end in itself.
4. Non-beneficence harmonizes only negatively, not positively, with humanity as an end in itself.

These parallel verdicts are the natural test bed for extensional equivalence (target c).

### 5. Contradiction in conception vs. contradiction in will (`4:424`)

- **CC:** the maxim "cannot without contradiction be even conceived as a universal law of nature" (`4:424.04`). It corresponds to "strict or rigorous (inflexible) duty".
- **CW:** "this intrinsic impossibility is not found, but still it is impossible to will that their maxim should be raised to the universality of a law of nature, since such a will would contradict itself". It corresponds to "laxer (meritorious) duty".
- When we transgress, we "do not will that our maxim should be a universal law … but rather that the opposite should remain a universal law, only we assume the liberty of making an exception in our own favour". On reflection we would find "a contradiction in our own will" (`4:424.22`): a principle that is objectively necessary as universal law, yet subjectively allows exceptions.
- **Formal reading.** The CC test is a *satisfiability* question about the universalized world: "is there a model of background laws + the universalized maxim in which the agent's action under the maxim is possible?" The CW test is a *joint-consistency* question about volitions: "is {will(universalized maxim)} ∪ {necessary willings of a rational agent} ∪ {means–end closure} consistent?" Braham and van Hees (2015; 2012 slides) define CC as `D^w ∩ M^w = ∅` for some world w, i.e. the joint strategy profile instantiating the universal maxim is infeasible. CW holds when, for some w, every feasible universal instantiation yields an outcome outside the agent's intended outcome set: a "practical contradiction".
- **Pitfall.** The SEP (§5) follows Hill in reading the perfect/imperfect contrast as formal ("never φ in C" vs. "sometimes and to some extent φ in C"). Kleingeld (2019, *Phil. Quarterly*) argues against the textbook mapping "CW failure ⇒ imperfect duty": "Nowhere does Kant suggest that the duty not to act on the maxim of nonbeneficence is imperfect." The search-result snippet supports this, but I have not read the full paper. On her view what is forbidden is *acting on the maxim*, and that prohibition is strict even when the positive duty it implies is wide. **Our deontic layer must keep (i) "maxim M is impermissible" and (ii) "end E is obligatory with latitude" as separate judgment forms.**

### 6. Interpretations of the universalizability test

**6.1 Korsgaard's taxonomy ("Kant's Formula of Universal Law", *Pacific Philosophical Quarterly* 66, 1985; repr. *Creating the Kingdom of Ends*, 1996, ch. 3).** Korsgaard sorts the literature by the *kind* of contradiction the test detects. I could not retrieve the PDF itself (Harvard DASH rate-limited the download), so the details below come from Crawford's (2002) close summary with Korsgaard's page numbers, from the SEP, and from search snippets of the paper.

- **Logical Contradiction Interpretation (LCI).** The universalized maxim entails "something very like a logical or physical impossibility": in a world where the maxim is universal, the agent's action could not occur. The false promise fits well, because promising is a *conventional* action that depends on a practice. "A practice has a standard purpose, and if its rules are universally violated it ceases to be efficacious for this purpose, and so ceases to exist." *Failure mode:* **natural actions** (violence, killing) do not depend on any practice, so universalizing them makes nothing impossible. LCI then lets wrongful violence through the CC test and can at best condemn it through CW, which wrongly makes non-violence a merely "wide" duty. Kleingeld (2017) and the BJHP (2010) search snippet associate Wood's "Kant on False Promises" with a logical reading of the promising case.
- **Teleological Contradiction Interpretation (TCI).** Natural purposes are assigned to instincts and action types. A maxim fails if, universalized, it uses an instinct or practice against its natural purpose: self-love, whose function is "the furtherance of life", used to end life (`4:422`). Kant reasons this way in the suicide example, and in the *Metaphysics of Morals* on lying (communication) and sexual self-defilement (the snippet of Korsgaard's paper cites `MM 6:429`). *Failure mode (Korsgaard):* nothing commits the *agent* to willing nature's purpose. "Neither his own purpose nor anything else commits him to the purpose [of the preservation of life]." TCI also imports a contested natural teleology that Kant's critical philosophy treats as merely regulative.
- **Practical Contradiction Interpretation (PCI), Korsgaard's own view.** A maxim fails if the agent's purpose in the maxim would be frustrated in the world where the maxim is the "standard procedure" for achieving that purpose. The universalized maxim makes the hypothetical imperative the agent relies on false: "in the world of the universalized maxim, the hypothetical imperative from which the false promiser constructs his maxim is no longer true". The model is `4:417`: "in the volition of an object as my effect, my causality as acting cause, that is, the use of means, is already thought". Willing an end while willing conditions that defeat it is a practical contradiction, "no weaker than a theoretical contradiction". The test thus picks out free-riding on others' compliance. On PCI the CW test needs no separate machinery, only some purpose essential to any will, e.g. "general effectiveness in the pursuit of its ends". *Failure modes:*
  - natural actions whose purpose survives universalization (e.g. killing for convenience) still pass;
  - critics object that the CI becomes a hypothetical imperative of prudence (Crawford 2002).
- **Formal fingerprint.** These three readings differ in *which* set must be inconsistent:
  - LCI: {laws of nature + universal maxim + my acting on it}.
  - TCI: {natural purposes + universal maxim}.
  - PCI: {my willing E + universal maxim + means-facts}.

  They can share one world model and differ only in the "contradiction target". This is a clean design point for our modules.

**6.2 O'Neill (Onora Nell), *Acting on Principle* (1975; 2nd ed. Cambridge 2013).** This is the first systematic reconstruction of the universalizability test as consistency of *intentions*. Kleingeld (2017) describes O'Neill as asking whether one could consistently intend to act on the maxim when "everyone else" does too, and notes that she "introduced empirical premises to generate the contradiction" (O'Neill [Nell] 1975, 59–93). Kleingeld groups O'Neill with Korsgaard: on both accounts a CW failure is a contradiction between the universalized maxim and "something entirely different, namely, an essential purpose" of the agent. O'Neill also made the CI-as-decision-procedure reading standard (SEP §5 follows O'Neill and Rawls in its four-step procedure). She is quoted as conceding that FUL used alone "may give either unacceptable guidance or none at all" (quoted in Braham and van Hees 2012).

**6.3 Kleingeld's Volitional Self-Contradiction (VSC) reading ("Contradiction and Kant's Formula of Universal Law", *Kant-Studien* 108, 2017, 89–115, open access).** Kleingeld rejects "universalizability" and the CC/CW labels; neither term is Kant's own. She stresses the **simultaneity condition** in FUL: *zugleich*, "at the same time". FUL is "better read as requiring that one be able to will *two things* simultaneously without *self-contradiction*, namely, that a maxim be one's own and that it be a universal law". The contradiction lies inside the will, matching Kant's wording: the will would "contradict itself" (`4:424`), "conflict with itself" (`4:423`, `4:437`). She splits maxims into two sets that line up with Kant's pairs. In the first pair (suicide, false promise) the action itself would be impossible under the universal law. In the second pair (talents, beneficence) the law is possible, but willing it as universal contradicts willing the maxim as one's own. The reading has drawn replies: Philosophia 2023, "A Response to Kleingeld" and "A Defense and Development of the VSC Interpretation"; Timmermann, "Two conflicts", *Kant-Studien* 2019 (AAM on the St Andrews portal). *Formal consequence:* VSC is the most naturally **two-place** test, `Consistent(W_a(own(m)) ∧ W_a(law(m)))`. It suits an attitude logic directly and needs fewer world-model premises for the second pair.

**6.4 Allison (*Kant's Groundwork for the Metaphysics of Morals: A Commentary*, OUP 2011).** Per Green's (2023) summary of Allison's chapter on the examples:

- Allison groups the objections into **two kinds of false positive** (overly specific maxims, "this person on this date", 2011: 191–92; and the conventional/natural asymmetry, 193–95, where he finds none of three responses satisfactory) and **false negatives** (tennis at 10 a.m. Sunday; buying a clockwork train but never selling one, 197).
- He answers the false negatives by restricting what counts as a maxim. A maxim (2011: 198) is (1) a subjective practical principle; (2) presupposes the agent's ends and interests; (3) is a *general* policy, not a specific action; (4) is consciously adopted; (5) has the form "in S-type situations do A-type actions to attain E"; (6) is a normative criterion for subordinate rules applied by judgment.
- Overly specific "maxims" violate (3).
- SEP §9 credits Allison (2011) with the extensional reading of formula equivalence.

**6.5 Wood (*Kant's Ethical Thought*, CUP 1999).** Wood argues that the literature over-emphasizes FUL. His table of contents treats "The problems with FUL" (ch. 3 §7) and "Exceptional behavior and self-preference" (§8), and puts the moral weight on FH (ch. 4) and on FA/the realm of ends (ch. 5). Braham and van Hees (2012) quote him as calling FUL "radically defective" and "pretty worthless" as a stand-alone test. Wood uses the labels FUL, FLN, FH, FA (confirmed from the ToC) and FRE, "Formula of the Realm of Ends" [label recalled, not checked against the book].

**6.6 Herman (*The Practice of Moral Judgment*, Harvard 1993).** Herman moves the CI from mechanical decision procedure to a background of "rules of moral salience" that structure deliberation. She is quoted (Braham and van Hees 2012) on "a sad history of attempts … no one has been able to make it work". Herman and Korsgaard both supplement FUL with "essential ends" of agency.

**6.7 Paton (*The Categorical Imperative*, 1947).** Paton introduced the standard five-formula numbering: I (FUL), Ia (FLN), II (FH), III (FA), IIIa (FKE). The numbering is confirmed indirectly via a secondary source that cites "Paton's division" into five formulas. That Paton gives a teleological reading of the "law of nature" (purposive harmony) is [unverified] in this session.

**6.8 Timmermann (*Kant's Groundwork of the Metaphysics of Morals: A Commentary*, CUP 2007; translator of the Cambridge bilingual edition).** He features here as a respondent to Kleingeld ("Two conflicts", 2019). Hiller (2016) reports that Timmermann (2010) denies that GW III attempts a deduction of the moral law from non-practical premises, yet admits a "great reversal" in the second *Critique*.

**6.9 Decision-theoretic formalization: Braham and van Hees ("The Formula of Universal Law: A Reconstruction", *Erkenntnis* 80(2), 2015, 243–260; 2012 slides).**

- **Model:** game frames over worlds. A maxim maps each world to an *outcome-intention* `A_i^w` and an *action-intention* `T_i^w`; a similarity relation `∼` between maxims of different agents defines what "the same maxim" is for everyone.
- **CC:** fails iff `D^w ∩ M^w = ∅` for some w.
- **CW:** fails iff for some w, every feasible universal instantiation produces an outcome outside `A_i^w`.
- **Results:**
  - (i) a completely enforceable, CC-consistent maxim never fails CW (example: Sidgwick's "strong man", the "stoic retreat");
  - (ii) any agent-neutral, purely consequentialist maxim satisfies FUL (example: utilitarianism);
  - (iii) given a solution concept, any "sophisticated consequentialist" maxim satisfies FUL (example: ethical egoism).
- **Lesson for us:** a minimal, honest formal CW test is *too weak* to deliver Kant's verdicts. Something substantive must be added: essential ends, the maxim-similarity relation, or a richer notion of willing. This is exactly the "minimal assumption set" question of target (e).

**6.10 How the readings fare on the four examples** (synthesis; ✓ = yields Kant's verdict without extra ad hoc premises; ~ = only with substantive added premises; ✗ = fails or contested)

| Example | LCI | TCI | PCI (Korsgaard) | VSC (Kleingeld) |
|---|---|---|---|---|
| 1 Suicide (CC) | ✗ (no impossibility in a world of such suicides) | ✓ (Kant's own wording) | ~ (the agent's end, relief from evil, is still attainable) | ~ (Kleingeld places it in the first set; needs a premise that the universal law makes the act impossible or self-defeating) |
| 2 False promise (CC) | ✓ (practice collapses) | ✓ (trust/communication purpose defeated) | ✓ (paradigm free-riding) | ✓ |
| 3 Talents (CW) | n/a (CC passes) | ~ (natural purpose of faculties, "given him for all sorts of possible purposes") | ~ (needs "a rational agent necessarily wills the development of [some] capacities"; SEP §5 notes only *some* talents are plausibly required) | ~ (needs the same necessary-end premise) |
| 4 Beneficence (CW) | n/a | ~ | ~ (needs "the agent will need help" + happiness as necessary end + means–end closure) | ~ (same) |

The table is my synthesis from the sources above, not any one author's verdict.

### 7. Catalog of known counterexamples (seed regression tests)

| ID | Maxim | Problem | Typical rescue | Source |
|---|---|---|---|---|
| X1 | "I will play tennis at 10 a.m. Sunday because the courts are empty then" | False negative: universalization crowds the courts, defeating the purpose (fails PCI/CC) | Not a genuine *general* maxim (Allison condition 3); describe the end as "play when uncrowded" | Allison 2011: 197 via Green 2023 |
| X2 | "I will buy a clockwork train but never sell one" | False negative: universal buying without selling is impossible | Same; or maxims of action vs. maxims of ends (Kahn) | Allison 2011: 197; Kahn |
| X3 | "I will make a false promise to *this person on this date*" | False positive: so specific that universalization is harmless | Real maxims are general; agent cannot sincerely hold such a maxim | Allison 2011: 191–92 |
| X4 | "I will kill/assault whoever annoys me" (natural action) | False positive under LCI/PCI: universal violence does not make violence impossible | FH; Kleingeld's VSC; accept CW-only verdict (wrongly wide) | Korsgaard 1985 via Crawford; Kleingeld 2019 |
| X5 | Mixed maxims (Parfit) | FUL/FH "condemn some acts that are clearly permissible or morally required" | Reformulate the test (Parfit) or restrict maxim form | *J. Value Inquiry* 2021 (Parfit's Mixed Maxim Objection Reconsidered) |
| X6 | Agent-neutral consequentialist / egoist maxims | Pass a formal FUL (Braham and van Hees) though Kant rejects heteronomy (`4:441–444`) | Add constraints beyond CC/CW (autonomy condition; maxim similarity) | Braham and van Hees 2015 |
| X7 | Theft (Hegel) | Contradiction arises only if property is presupposed; emptiness/formalism charge | Supply property institutions as explicit premises; VSC | Philosophia 2023 reply to Kleingeld; Hegel |
| X8 | "Never be the first through a door", "give but never receive", and other coordination maxims | False negatives [standard in the literature; not retrieved this session] | Generality restriction | [unverified] |

### 8. Humanity, Autonomy, Kingdom of Ends, and the equivalence debate (target c)

**Kant's own order of derivation:**

- **FUL.** Derived from the concept of a CI (`4:420–421`).
- **FH.** Introduced from the demand for an end "whose existence has in itself an absolute worth" (`4:428`). Rational nature is such an end: each of us "necessarily conceives his own existence" so, and every other rational being does too "on the same rational principle that holds for me", so it is "at the same time an objective principle" (`4:429`). Kant flags this as "a postulate", with grounds to come in Section III (`4:429n`).
- **FA.** Follows from FUL (form) plus FH (matter/end): "hence follows the third practical principle" (`4:431.14`).
- **FKE.** The concept of FA "leads to another which depends on it and is very fruitful, namely that of a kingdom of ends" (`4:433`).
- **The three components** (`4:436`): form (universality), matter (end), complete determination (kingdom of ends), mapped to unity, plurality, totality.

**Rival senses of "equivalence"** (SEP §9):

1. **Sameness of meaning or analytic interderivability.** Kant's "each of itself involves the other two" suggests it. O'Neill (1975/1990), Engstrom (2009) and Sensen (2011) argue that FH entails acting only on maxims consistent as universal laws. Wood (1999, 2007) and Cureton (2013) doubt this captures FH's full content.
2. **Logical interderivability given substantive premises.** SEP §9 notes that deriving FUL from FH would need the *synthetic* claim that humanity has absolute value. That conflicts with Kant's statement that Section II is analytic.
3. **Extensional (deontic) equivalence.** The formulas generate "all and only the same duties" (Allison 2011). This fits Kant's statement that the differences are "rather subjectively than objectively practical" (`4:436`).

There is also a lively literature on how the formulas are related (e.g. *Kantian Review* 20(3), "How Are the Different Formulas of the Categorical Imperative Related?"; Timmons 2017, cited in SEP).

**Bridges we will need for FUL ↔ FH:**

- **Possible consent.** Treating someone merely as a means = acting on a maxim they "cannot possibly assent to" (Abbott, `4:429–430`: the false-promise victim "cannot possibly assent to my mode of acting towards him"). This is the O'Neill/Korsgaard "possible consent" or "share the end" reading.
- **Humanity = capacity to set ends.** SEP §6 lists the features: the capacity for self-directed rational behavior and for adopting and pursuing one's own ends. "Treating humanity as an end" then splits into a **negative** (limiting) component that grounds perfect duties ("supreme limiting condition", `4:430`) and a **positive** (promote/harmonize) component that grounds imperfect duties (`4:430`: "harmonize negatively not positively").
- **Autonomy as the ground of dignity** (`4:436.06`). This links FA → FH.
- **Interest-independence** (`4:432`). A will that is a supreme lawgiver cannot depend on any interest. This links FA → categoricity.

**Formalization consequence.** Prove extensional equivalence over a fixed domain of structured maxims, relative to the bridge premises above. Then show by countermodel that dropping "possible consent" (or replacing it by actual consent) breaks FH → FUL. Braham and van Hees's consequentialist maxims, which pass FUL yet treat persons as mere means, are a candidate countermodel for FUL → FH.

### 9. *Groundwork* III: freedom, reciprocity, the circle, standpoints (target d)

**Reconstruction.** A simplified version is (1) a rational will is a free will; (2) a free will stands under the moral law; ∴ (3) a rational will stands under the moral law ("Some hope for Kant's Groundwork III", *Inquiry* 2021/2024, abstract). The finer steps:

- **G1 (`4:446.07–10`).** Will is "a kind of causality belonging to living beings in so far as they are rational". Freedom (negative) is the property of this causality "that it can be efficient, independently of foreign causes determining it".
- **G2 (`4:446`).** Causality implies law: "the conception of causality involves that of laws". Freedom "is not for that reason lawless … otherwise a free will would be an absurdity" (Abbott).
- **G3 (`4:446–447`).** The law of a free will cannot be a law of nature (that would be heteronomy). So it is self-given: "What else then can freedom of the will be but autonomy, that is, the property of the will to be a law to itself?"
- **G4 (`4:447`).** The principle "the will is in every action a law to itself" "only expresses the principle: 'To act on no other maxim than that which can also have as an object itself as a universal law.' Now this is precisely the formula of the categorical imperative … so that a free will and a will subject to moral laws are one and the same" (`4:447.07`). **This is the reciprocity thesis.** Allison (*Kant's Theory of Freedom*, CUP 1990, ch. 11 "The Reciprocity Thesis") made the label standard.
- **G5 (`4:447.10`).** But "an absolutely good will is that whose maxim can always include itself regarded as a universal law" is still synthetic. It needs a third cognition, a "third term" in commentators' shorthand, to connect the two concepts, and the positive concept of freedom supplies it.
- **G6 (`4:447–448`).** Freedom must be presupposed as a property of every rational being with a will. "Every being that cannot act except under the idea of freedom is just for that reason in a practical point of view really free" (`4:448.05`). Reason "must regard itself as the author of its principles independent of foreign influences" and cannot "consciously receiv[e] a bias from any other quarter with respect to its judgements".
- **G7 (`4:449–450`) — the circle.** "There is a sort of circle here from which it seems impossible to escape. In the order of efficient causes we assume ourselves free, in order that in the order of ends we may conceive ourselves as subject to moral laws: and we afterwards conceive ourselves as subject to these laws, because we have attributed to ourselves freedom of will … one must not be used to explain the other" (`4:450.18–`).
- **G8 (`4:450–452`) — the two standpoints.** A rational being "has two points of view from which he can regard himself": as belonging to the world of sense, under laws of nature (heteronomy), and to the intelligible world, under laws grounded "in reason alone" (`4:452.25–28`). The independent ground for taking the second standpoint is reason's "pure spontaneity" in producing ideas (`4:452.18`). That is the activity of a capacity not determined by sense.
- **G9 (`4:453.04`).** The "hidden circle" is removed. When we think ourselves free, we transfer ourselves into the intelligible world and recognize autonomy, and with it morality.
- **G10 (`4:453–454`).** "The world of understanding contains the foundation of the world of sense, and consequently of its laws also" (Abbott). So its law binds me even as a sensible being, and that is the categorical "ought": a synthetic a priori proposition (`4:454.11`).
- **G11 (`4:455–463`) — limits.** No contradiction between freedom and natural necessity. *How* freedom is possible, and how pure reason can be practical, cannot be explained; "we comprehend its incomprehensibility" (`4:463.30`).

**Interpretive debates:**

- **Two-worlds vs. two-aspects/standpoints.** Korsgaard (1996), Allison (1990) and Hill read the worlds as two *standpoints* on one world. Guyer, Langton, Kohl, Wood and Hogan are cited on the other side or as variants (SEP §1). Hudson (1994) gives a compatibilist dual-description reading.
- **Does the deduction succeed?** SEP §10 calls it a "dubious argument". It also notes a further gap, even granting autonomy: why the law of an autonomous will is FUL/FLN, and why a negatively free will couldn't be governed by instrumental principles alone.
- **Hiller (2016)** argues that GW III contains a *double* deduction: of freedom/morality-as-autonomy, and separately of the CI. He locates the fatal step in the inference from "speculative spontaneity of reason" to "noumenal existence of the subject as a free will". Kant himself rejected that step in the B-edition of the first *Critique*, which explains the later reversal. Hiller holds, against Paton (1965) and Allison (1990), that there are two deductions. He relies on Henrich's (1989) juridical sense of "deduction".
- **Allison.** He holds that the GW III deduction failed and that Kant came to see this. An NDPR reviewer of Allison's *Kant's Conception of Freedom* (2020) puts him in the "fairly sizable club" with this view, and says the reviewer is not a member.

### 10. The "fact of reason" and the "great reversal" (second *Critique*)

- **KpV `5:29.24`.** "Freedom and unconditional practical law reciprocally refer to each other" (*weisen also wechselweise auf einander zurück*). This is the KpV form of the reciprocity thesis (SEP "Kant's Account of Reason").
- **KpV `5:30.38`.** The fundamental law of pure practical reason: "So act that the maxim of your will could always hold at the same time as a principle in a giving of universal law" [Gregor-style rendering; the German line is verified].
- **KpV `5:31.24`.** "Consciousness of this fundamental law may be called a fact of reason [*Factum der Vernunft*], because one cannot reason it out from antecedent data of reason" (SEP "Kant's Account of Reason").
- **KpV `5:4n`.** Freedom is the *ratio essendi* of the moral law; the moral law is the *ratio cognoscendi* of freedom. The footnote location is verified; I paraphrase its content from memory.
- **The reversal.** Ameriks coined "great reversal" (1982, per Hiller). The phrase names the shift from deriving the moral law from freedom (GW III) to deriving freedom from our consciousness of the moral law (KpV), with the claim that the moral law "neither needs nor admits of" a deduction (Sussman 2008, abstract). Reconciliationist readings deny there is a reversal (Hiller; *Canadian J. Phil.* "Kant's deductions of morality and freedom"; Ware, "Rethinking Kant's Fact of Reason"; Kleingeld, "Moral consciousness and the 'fact of reason'"). Allison (1990, ch. 13) treats the fact of reason sympathetically against a "general consensus" that it is unsatisfactory.
- **Formalization consequence.** We should encode two **alternative axiom bases**:
  - (GW III base) rational agency + idea of freedom + spontaneity of reason + standpoint-transfer axioms ⟹ the moral law binds;
  - (KpV base) the moral law binds (taken as an axiom, the "fact") + reciprocity ⟹ freedom.

  Then show: (i) reciprocity alone proves neither conclusion; (ii) the GW III base needs the spontaneity-to-noumenal-membership axiom (Hiller's weak step), and a countermodel exists without it; (iii) the KpV base trades that axiom for the "fact".

### 11. Draft premise catalog

Interpretation tags:

- **ALL**: shared by every reading.
- **LCI / TCI / PCI**: the three readings in Korsgaard's taxonomy.
- **VSC**: Kleingeld's volitional self-contradiction reading.
- **ONL**: O'Neill.
- **ALL11**: Allison 2011.
- **B&vH**: Braham and van Hees.
- **EMP**: an empirical bridge premise, which Kant leaves tacit.

Target tags:

- (a) FUL derivation
- (b) contradiction tests
- (c) equivalence of formulas
- (d) GW III
- (e) countermodel candidate: premises worth trying to drop

**A. Agency and willing (core vocabulary)**

| ID | Ak | Statement (plain English) | Interp. | Targets |
|---|---|---|---|---|
| P1 | 4:412.27 | Only rational beings can act on the representation of laws (principles); that capacity is the will, and the will is practical reason. | ALL | a, b, d |
| P2 | 4:400n; 4:420–421n | Every volition of a finite rational agent proceeds from some maxim, a subjective principle; the practical law is the corresponding objective principle. | ALL | a, b, c |
| P3 | SEP §4; Allison 2011: 198 | A maxim has the form "in C, do A, in order to E", and is a *general* policy, not a dated particular. | ALL11, PCI | b, e |
| P4 | 4:413–414 | A finite rational will does not necessarily conform to objective principles (hence "ought"); a holy will does, so no imperative holds for it. | ALL | a, d |
| P5 | 4:414.12 | Every imperative commands either hypothetically or categorically (exhaustive, exclusive). | ALL | a |
| P6 | 4:417.08 | Whoever wills an end wills (insofar as rational) the indispensable means in his power; this is analytic. | PCI, VSC, ONL | b (CW), e |
| P7 | 4:415.32 | Every finite rational being wills its own happiness by natural necessity. | ALL (CW cases) | b, e |
| P8 | 4:423 | A rational being necessarily wills that his faculties be developed. Weaker variant P8′: necessarily wills that *some* capacities, in self and others, be developed (SEP §5). | TCI/PCI/VSC | b, e |
| P9 | 4:423 (EMP) | For any agent, cases may arise in which they need the love and help of others. | ALL (ex. 4) | b |

**B. Deriving FUL**

| ID | Ak | Statement | Interp. | Targets |
|---|---|---|---|---|
| P10 | 4:420.28–4:421.03 | An imperative contains only (i) a law and (ii) the necessity that the maxim conform to it (exhaustiveness). | ALL | a, e |
| P11 | 4:416.10; 4:420 | The law in a categorical imperative contains no condition (no presupposed end). | ALL | a |
| P12 | 4:421.03–07 | **Bridge:** "the maxim conforms to universal law as such" ≡ "I can at the same time will my maxim as a universal law". | ALL (contested: Hegel, Hill) | a, e |
| P13 | 4:421.18 | "Nature" in the formal sense is existence under universal laws, so FUL can be expressed as FLN. | ALL | a, b |
| P14 | 4:421 | "There is therefore but one categorical imperative" (uniqueness). | ALL | a, c |
| P15 | 4:425; 4:444–445 | Existence: morality is real, not a chimera, i.e. there is a categorical imperative. Needed only to detach the conditional. | ALL | a, d, e |
| P16 | 4:399–402 | Section I route: moral worth lies in the maxim; duty is necessity of action from respect for law; respect for law as such leaves only conformity to universal law. | ALL | a |

**C. Universalization and the contradiction tests**

| ID | Ak | Statement | Interp. | Targets |
|---|---|---|---|---|
| P17 | 4:421.18; SEP §5 | Universalization operator: the "universalized world" U(m) is one where, as a law of nature, everyone in C does A for E, and this is commonly known. | ALL | b |
| P18 | 4:424.04 | CC (logical): m fails iff U(m) together with background laws makes acting on m impossible. | LCI | b |
| P19 | 4:422 | Natural purposes: instincts and practices have natural functions (self-love → furtherance of life). | TCI | b, e |
| P20 | 4:422 | CC (teleological): m fails iff U(m) makes a capacity operate against its natural purpose. | TCI | b |
| P21 | 4:417; Korsgaard 1985 | CC/CW (practical): m fails iff in U(m), doing A in C is no longer an effective means to E (the agent's own purpose is frustrated). | PCI | b |
| P22 | 4:421 *zugleich*; 4:424 | VSC: m fails iff willing m as one's own and willing U(m) at the same time is inconsistent. | VSC | b |
| P23 | 4:422 (EMP) | In U(false-promising-when-in-need), nobody accepts such promises ("would ridicule all such statements as vain pretences"). | LCI/PCI/VSC | b, e |
| P24 | 4:422 (EMP) | A loan on a promise succeeds only if the lender accepts the promise. | LCI/PCI/VSC | b |
| P25 | 4:424 | CW: m fails iff willing U(m) is inconsistent with what the agent necessarily wills (P7, P8) under means–end closure (P6). | PCI, ONL, VSC | b |
| P26 | 4:421n; 4:424 | Duty mapping: failing CC → strict duty with no exception for inclination; failing CW → wide (meritorious) duty. | standard; contested by Kleingeld 2019 | b, e |
| P27 | 4:424.22 | Transgression = willing that the opposite remain universal law while exempting oneself, a contradiction in one's own will. | VSC, ALL | b |
| P28 | Allison 2011: 197–99 | Generality constraint: maxims may not name particular times, persons or places; this blocks X1–X3. | ALL11 | b, e |
| P29 | Braham and van Hees 2015 | A maxim-similarity relation fixes what counts as "everyone acting on the same maxim". | B&vH | b, e |

**D. Ends, Humanity, Autonomy, Kingdom (equivalence)**

| ID | Ak | Statement | Interp. | Targets |
|---|---|---|---|---|
| P30 | 4:427 | Every volition has an end; ends are subjective (relative, from inclination) or objective (valid for every rational being). | ALL | c |
| P31 | 4:428 | A categorical imperative is possible only if something exists whose existence has absolute worth (an end in itself). | ALL | c, e |
| P32 | 4:428.08 | Rational beings are persons (ends in themselves); non-rational beings are things with only relative worth. | ALL | c |
| P33 | 4:429 | Each rational being necessarily represents its own existence as an end in itself (subjective principle). | ALL | c |
| P34 | 4:429; 4:429n | "Same rational ground": what holds for me on rational grounds holds for every rational being, so P33 becomes an objective principle. Kant calls it a *postulate*. | ALL | c, d, e |
| P35 | 4:429–430 | Mere-means criterion: I use another merely as a means iff they "cannot possibly assent to my mode of acting" (possible consent / share the end). | ONL, Korsgaard | c, e |
| P36 | 4:430 | Humanity as end is (i) a limiting condition (grounds perfect duties) and (ii) an end to be harmonized with and promoted (grounds imperfect duties). | ALL | c |
| P37 | 4:431.12–18 | FA follows from FUL (form/rule) + FH (end/subject of ends). | ALL | c |
| P38 | 4:432 | A will that is a supreme lawgiver cannot depend on any interest. | ALL | c, d |
| P39 | 4:433–434 | Kingdom of ends = systematic union of rational beings under common laws, abstracting from private ends; whatever has a price has an equivalent; dignity has none. | ALL | c |
| P40 | 4:436.06 | Autonomy is the ground of the dignity of rational nature. | ALL | c |
| P41 | 4:436.08 | (Thesis to prove, or axiom for countermodels.) The formulas yield the same verdicts on all maxims. | Allison (extensional) | c, e |

**E. Groundwork III and KpV**

| ID | Ak | Statement | Interp. | Targets |
|---|---|---|---|---|
| P42 | 4:446.07–10 | Will is causality of rational beings; negative freedom = efficacy independent of alien determining causes. | ALL | d |
| P43 | 4:446 | Causality involves laws, so a free will is not lawless. | ALL | d |
| P44 | 4:446–447 | A causal law is either a law of nature (heteronomy) or self-given (autonomy); a negatively free will's law cannot be the former. | ALL | d, e |
| P45 | 4:447.07 | Reciprocity: the principle of autonomy *is* the CI; a free will and a will under moral laws are the same. | Allison | d |
| P46 | 4:448.05 | Every rational being with a will can act only under the idea of freedom, and such a being is practically free (laws bound up with freedom hold for it). | ALL | d |
| P47 | 4:452.18–28 | Reason's pure spontaneity entitles a rational being to regard itself from the intelligible standpoint. | two-standpoint; Hiller flags as the weak step | d, e |
| P48 | 4:453–454 | The intelligible world contains the ground of the sensible world and its laws, so its law binds the sensible self as an "ought". | ALL | d, e |
| P49 | KpV 5:31.24 | Fact of reason: consciousness of the moral law is given and cannot be derived from prior data of reason. | KpV | d, e |
| P50 | KpV 5:29.24 | Freedom and unconditional practical law reciprocally imply each other. | KpV | d |

**Definitions needed (D-catalog)**

- **D1 Maxim.** Subjective principle of volition (`4:400n`, `4:420–421n`), structured as ⟨agent, circumstance C, act A, end E⟩. Allison adds generality and conscious adoption. Kant also calls maxims "rules imposed on oneself" (`4:438`, per Green 2023).
- **D2 Practical law.** Objective principle valid for every rational being (`4:400n`, `4:420n`).
- **D3 Will.** The capacity to act on the representation of laws; identical to practical reason (`4:412`).
- **D4 Rational agent (finite vs. holy).** A finite agent's will is affected by inclination, so laws appear as imperatives; a holy will needs no "ought" (`4:414`).
- **D5 Imperative.** Hypothetical (problematic: possible end; assertoric: actual end, i.e. happiness) vs. categorical (unconditioned) (`4:414–416`).
- **D6 Universal law / law of nature.** A law holding for all agents in C, read either normatively (FUL) or as a counterfactual regularity (FLN) (`4:421`).
- **D7 End.** The object or purpose of a volition; subjective/relative vs. objective. Also an end to be *produced* vs. a *self-standing* end that limits action (SEP §6; `4:437`) (`4:427–428`).
- **D8 Humanity / rational nature.** The capacity to set ends and act on principles (SEP §6); "rational nature exists as an end in itself" (`4:429`).
- **D9 Person vs. thing.** Ends in themselves vs. means with conditional worth (`4:428`).
- **D10 Treating merely as a means.** Candidate definitions: possible consent; sharing the end; respecting agency. These are contested (see SEP "Treating Persons as Means").
- **D11 Dignity vs. price.** Incomparable worth vs. worth that has an equivalent (`4:434–435`).
- **D12 Autonomy / heteronomy.** "That property of [the will] by which it is a law to itself (independently of any property of the objects of volition)" (`4:440`); heteronomy = the will's law given by an object (`4:441`).
- **D13 Freedom (negative/positive).** Independence from alien determining causes / autonomy (`4:446–447`).
- **D14 Duty; perfect/imperfect; to self/others.** "Necessity of acting from respect for the law" (`4:400`); perfect = "admits no exception in favour of inclination" (`4:421n`).
- **D15 Kingdom (realm) of ends.** "The union of different rational beings in a system by common laws" (`4:433`).
- **D16 Good will.** That which is "good without qualification" (`4:393`). Not needed for FUL validity, but it anchors Section I.

## Recommendations

1. **Build a shared vocabulary module first, with no interpretation baked in** (highest priority). Sorts: `Agent`, `Maxim`, `Act`, `Circumstance`, `End`, `World`. Operators: `wills(a, φ)`, `universal(m)` (counterfactual world-update), `ought`, `permissible(m)`. Definitions: D1–D16. Premises P1–P5 and P30–P33 go here. *Tradeoff:* sorting `Maxim` separately from propositions adds kernel complexity, but without it the maxim-description problem (X1–X3) can neither be stated nor controlled.
2. **Formalize target (a) as a conditional theorem.** "If there is a categorical imperative (P15), then it is FUL." Use P10–P14 and the *explicit* bridge P12. Then build a countermodel in which P12 fails: an imperative whose content is "conform to some universal law" but which licenses non-universalizable maxims. This shows the bridge is load-bearing. *Tradeoff:* this exposes the weakest step in Kant's text immediately. That is the point.
3. **Implement the four contradiction readings as separate modules over one world model.** LCI (P18), TCI (P19–P20), PCI (P21), VSC (P22). Each imports the same EMP bridges (P23–P24, P9) and the same willing axioms (P6–P8). Report a verdict matrix (§6.10) per module. *Tradeoff:* four modules cost more than picking one, but the user's target (e) is about minimal assumption sets, and the interpretation choice *is* an assumption.
4. **Keep empirical bridges as named, user-visible axioms in the controlled natural language.** For example: `Assume (empirical): if everyone makes false promises when in need, then nobody accepts promises made in need.` The language should mark the provenance of each premise (textual / interpretive / empirical) so the proof report can list them separately.
5. **Separate the deontic judgment forms.** "Maxim m is impermissible" (strict) vs. "end E is obligatory, with latitude" (wide). Do not collapse them into SDL `O`/`F` on acts. Keep P26 (the CC→perfect, CW→imperfect mapping) as a *premise*, so Kleingeld-style countermodels can drop it.
6. **Encode the counterexamples X1–X7 as regression tests** with the expected verdict per module. Check that the generality constraint P28 and the similarity relation P29 are what rescue X1–X3. Reproduce Braham and van Hees's result (consequentialist/egoist maxims pass) as a countermodel against "FUL alone suffices for Kant's verdicts".
7. **For target (c), aim first for extensional equivalence (FUL ⟺ FH) over a finite, enumerated maxim domain** (the four examples + X-cases), relative to P35 (possible consent) and P36. Treat analytic equivalence as out of scope until the extensional version is checked. Expect to need P34 (the "postulate"), and flag it as synthetic.
8. **For target (d), formalize GW III with standpoint indices** (`@sensible`, `@intelligible`) and an explicit *premise-dependency graph*. Ship a cycle detector that flags `4:450`'s circle when P46/P48 are used without P47. Provide the two alternative bases (GW III: P42–P48; KpV: P49–P50) and prove the "which premises each needs" table. *Tradeoff:* standpoint indices are a modelling choice that favors the two-aspect reading. Keep the two-world reading as a variant in which the indices denote distinct domains.
9. **Citation infrastructure.** Every premise carries `source: Ak 4:421.07` plus optional `quote: abbott#…`. Build an `Abbott paragraph → Ak page.line` table once, using korpora.org as ground truth. Quote only Abbott (public domain) in the repo. Cite Gregor/Wood/Timmermann only by Ak number.
10. **Defer** moral worth (Section I motive analysis, `4:397–401`), the duty taxonomy of the *Metaphysics of Morals*, and the highest good. None is needed for targets (a)–(e).

## Open questions

- **Which contradiction reading is canonical for the "headline" result?** The literature is not settled. Korsgaard defends PCI and Kleingeld VSC, with published replies to both. I recommend reporting all four, but the project must pick a default for the user-facing narrative.
- **Maxim individuation.** Allison's generality condition rescues X1–X3, but whether real agents hold maxims that general is disputed (Green 2023 flags it as open). Is maxim description a user input (our recommendation), or should the language provide a canonicalization discipline, e.g. "describe the end at the level the agent actually cares about"?
- **What does "can will" mean modally?** Logical consistency of willings? Consistency with *necessary* ends only (P7/P8), or with the agent's actual ends? Different choices change verdicts on examples 3–4. P8 vs. P8′ (all talents vs. some) is a live instance.
- **Is P26 (CW → imperfect duty) Kant's view?** Kleingeld (2019) denies it, as I can tell from the abstract and snippet only. The answer changes the deontic layer.
- **Equivalence sense.** Extensional equivalence is achievable but weak. Meaning equivalence may be unformalizable in a purely extensional kernel. Should the project claim only extensional equivalence?
- **Status of P34 ("postulate").** If FH depends on a synthetic premise that Kant grounds only in GW III, then (c) and (d) are not independent targets. The dependency graph should make this visible.
- **GW III success.** The scholarship is split: deduction fails (Allison; SEP; Hiller's "great reversal") vs. reconciliationist readings (Ware; *Canadian J. Phil.*). Our formalization can show *what each reading needs*, but cannot settle whether P47 is true.
- **Two worlds vs. two standpoints.** Indices vs. distinct domains; the choice affects whether P48 is even statable consistently with determinism in the sensible world.
- **Translation choice for quotations.** Abbott is free but archaic ("thou canst", "a mean"). A modern CC-BY translation would be preferable if one exists; I did not find one this session.

## Sources

Primary texts:

- Kant, *Grundlegung zur Metaphysik der Sitten*, Akademie-Ausgabe vol. 4, page-by-page with line numbers, korpora.org: https://korpora.org/kant/aa04/421.html (pages 393–463 consulted, e.g. https://korpora.org/kant/aa04/436.html, https://korpora.org/kant/aa04/450.html)
- Kant, *Kritik der praktischen Vernunft*, Akademie-Ausgabe vol. 5, korpora.org: https://korpora.org/kant/aa05/031.html (also /029.html, /030.html, /004.html)
- Kant, *Fundamental Principles of the Metaphysic of Morals*, trans. T. K. Abbott, Project Gutenberg eBook #5682: https://www.gutenberg.org/ebooks/5682 (HTML: https://www.gutenberg.org/files/5682/5682-h/5682-h.htm). Gutenberg returned HTTP 503 during this session; the text was read from the mirror http://public-library.uk/ebooks/77/92.pdf
- Project Gutenberg Kant collection (lists Abbott's *Critique of Practical Reason*, #5683): https://www.gutenberg.org/files/59023/59023-h/59023-h.htm

Secondary literature, retrieved or partly retrieved:

- Johnson, R. [co-author Cureton, A. unverified], "Kant's Moral Philosophy", *Stanford Encyclopedia of Philosophy* (rev. Oct 2025): https://plato.stanford.edu/entries/kant-moral/
- "Kant's Account of Reason", *Stanford Encyclopedia of Philosophy* (5:29, 5:31 quotations): https://plato.stanford.edu/entries/kant-reason/
- "Treating Persons as Means", *Stanford Encyclopedia of Philosophy*: https://plato.stanford.edu/entries/persons-means
- Korsgaard, C. M., "Kant's Formula of Universal Law", *Pacific Philosophical Quarterly* 66 (1985): 24–47; Harvard DASH record: https://dash.harvard.edu/bitstreams/7312037c-63cd-6bd4-e053-0100007fdf3b/download (download rate-limited; content via Crawford and snippets). Reprinted as ch. 3 of *Creating the Kingdom of Ends*: https://www.cambridge.org/core/books/abs/creating-the-kingdom-of-ends/kants-formula-of-universal-law/049A36819D4FFF993CC8A992FF94DA59
- Crawford, L., "What If Everybody Did That? Kant's Test of the Universalized Maxim", *Sophia* (UVic) 2002: https://www.uvic.ca/humanities/philosophy/assets/docs/sophia/sophia2002/crawford.htm
- Kleingeld, P., "Contradiction and Kant's Formula of Universal Law", *Kant-Studien* 108(1) (2017): 89–115, open access: https://pure.rug.nl/ws/files/40662340/_Kant_Studien_Contradiction_and_Kants_Formula_of_Universal_Law.pdf ; DOI page: https://www.degruyterbrill.com/document/doi/10.1515/kant-2017-0006/html
- Kleingeld, P., "A Contradiction of the Right Kind: Convenience Killing and Kant's Formula of Universal Law", *Philosophical Quarterly* 69(274) (2019): https://academic.oup.com/pq/article/69/274/64/5098492 (abstract/snippet only)
- "The Volitional Self-Contradiction Interpretation of Kant's Formula of Universal Law: A Response to Kleingeld", *Philosophia* (2023): https://link.springer.com/article/10.1007/s11406-023-00621-4 (snippet only)
- "A Defense and Development of the Volitional Self-Contradiction Interpretation", *Philosophia* (2023): https://link.springer.com/article/10.1007/s11406-023-00641-0 (snippet only)
- Timmermann, J., "Two conflicts" (Kant-Studien 2019, AAM): https://research-portal.st-andrews.ac.uk/files/253226300/Timmerman_2019_Two_conflicts_Kant_Stud_AAM.pdf (existence and topic confirmed via search; not read)
- Braham, M. and van Hees, M., "The Formula of Universal Law: A Reconstruction", *Erkenntnis* 80(2) (2015): 243–260: https://philpapers.org/rec/BRATFO-10 ; slides "Constructing the Formula of Universal Law" (Amsterdam 2012): https://staff.fnwi.uva.nl/u.endriss/vidi/workshop/slides/vanhees.pdf
- Green, M. J., "Discussion of Kant's Cases" (course notes summarizing Allison 2011, ch. on examples), Pomona College 2023: https://carneades.sites.pomona.edu/2023-186e/18.Allison.html
- Allison, H. E., *Kant's Groundwork for the Metaphysics of Morals: A Commentary*, OUP 2011 (via Green and SEP; NDPR review: https://ndpr.nd.edu/reviews/kant-s-groundwork-for-the-metaphysics-of-morals-a-commentary)
- Allison, H. E., *Kant's Theory of Freedom*, CUP 1990, ch. 11 "The Reciprocity Thesis": https://www.cambridge.org/core/books/kants-theory-of-freedom/reciprocity-thesis/E84C4D11F688013A07E49BD4E2C6BFC5 ; ch. 13 "The fact of reason and the deduction of freedom": https://www.cambridge.org/core/books/kants-theory-of-freedom/fact-of-reason-and-the-deduction-of-freedom/61F7BD93385BC914BED1A877157F06F4
- NDPR review of Allison, *Kant's Conception of Freedom* (2020): https://ndpr.nd.edu/reviews/kants-conception-of-freedom-a-developmental-and-critical-analysis
- Rudy Hiller, F., "The Deductions of Freedom/Morality-as-Autonomy and the Categorical Imperative in Groundwork III and Their Problems", *Tópicos* 50 (2016): 61–94: http://www.scielo.org.mx/pdf/trf/n50/n50a4.pdf
- "Some hope for Kant's Groundwork III", *Inquiry* 67(9): https://www.tandfonline.com/doi/abs/10.1080/0020174X.2021.1997798 ; repository copy: https://durham-repository.worktribe.com/OutputFile/1233917 (abstract only)
- Sussman, D., "From Deduction to Deed: Kant's Grounding of the Moral Law", *Kantian Review* (2008): https://philosophy.indiana.edu/research/research-areas/sussman-deduction-to-deed-2008.pdf (abstract only)
- Ware, O., "Rethinking Kant's Fact of Reason": https://philpapers.org/archive/WARRKF.pdf (snippet only)
- Kleingeld, P., "Moral consciousness and the 'fact of reason'": https://philarchive.org/archive/KLEMCA-2 (snippet only)
- "Kant's deductions of morality and freedom", *Canadian Journal of Philosophy*: https://www.cambridge.org/core/journals/canadian-journal-of-philosophy/article/abs/kants-deductions-of-morality-and-freedom/8BA2B2EFFB75EBB347FDCC2BBD9D4838 (abstract only)
- Wood, A. W., *Kant's Ethical Thought*, CUP 1999, front matter/ToC sample: https://catdir.loc.gov/catdir/samples/cam032/98032168.pdf
- O'Neill, O., *Acting on Principle*, 2nd ed., CUP 2013: https://www.cambridge.org/core/books/acting-on-principle/2F825D86C2B35F9CC63B24D98F0E81FB (not read; characterized via Kleingeld 2017 and SEP)
- Herman, B., *The Practice of Moral Judgment*, Harvard 1993: https://books.google.com/books/about/The_Practice_of_Moral_Judgment.html?id=RzdYu_6TzZ8C (not read; quoted via Braham and van Hees slides)
- Paton, H. J., *The Categorical Imperative* (1947): https://philpapers.org/rec/PATTCI (existence confirmed; five-formula numbering confirmed via secondary source; content otherwise from memory)
- "Parfit's Mixed Maxim Objection against the Formula of Universal Law Reconsidered", *Journal of Value Inquiry* (2021): https://link.springer.com/article/10.1007/s10790-021-09866-2 (snippet only)
- Kahn, S., "Defending the Traditional Interpretations of Kant's Formula of a Law of Nature", *Theoria* 66(158) (2019): https://www.berghahnjournals.com/view/journals/theoria/66/158/th6615804.xml (snippet only); Kahn, maxims of action vs. ends ("clockwork trains"): https://philarchive.org/archive/KAHNAO (snippet only)
- "How Are the Different Formulas of the Categorical Imperative Related?", *Kantian Review* 20(3): https://www.cambridge.org/core/journals/kantian-review/article/abs/how-are-the-different-formulas-of-the-categorical-imperative-related/5A66277C0544672346FF478AAA2E5F23 (title only)

From memory, not confirmed this session: [unverified] the exact year of Abbott's translation edition on Gutenberg; [unverified] Paton's teleological reading of FLN; [unverified] Wood's label "FRE"; [unverified] the KpV 5:4n *ratio essendi / ratio cognoscendi* wording (the footnote's location is verified); [unverified] counterexample X8.
