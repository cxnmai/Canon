# Argumentation Theory and Computational Argument Representation for a Defeasible Layer

Scope: formal argumentation theory (Dung AFs, ASPIC+, ABA, Carneades, DeLP, value-based and bipolar AFs, Walton schemes, AIF), the tools and solvers that exist, what has (and has not) been machine-checked, how a defeasible layer should sit on a small LCF-style Rust kernel, how objections and replies can be written in a controlled natural language (CNL), what argument-mapping tools teach us, and a recommended design and build order. The defeasible layer is meant for the objection/reply dimension of the Kant project: the deductive core proves what *follows*; this layer says what is *accepted, given the objections still standing*.

Reading conventions: claims drawn from a retrieved source carry a bracketed source number from `## Sources`. Anything marked `[unverified]` comes from memory and was not confirmed in this session. `[INFERENCE]` marks my own design reasoning, not a published result.

## Key takeaways for this project

1. **Use ASPIC+ as the structured layer, Dung AFs as its semantic target.** ASPIC+'s two rule kinds map exactly onto our architecture: *strict rules = kernel-checked theorems*, *defeasible rules, ordinary premises and the preference relation = data*. ASPIC+ explicitly says arguments cannot be attacked on strict inferences or on conclusions of strict inferences [1]; that is the kernel/data boundary we want anyway.
2. **Attacks are computed, never stipulated.** In ASPIC+ the attack relation is derived from conclusions and a contrariness function (undermine / rebut / undercut) [1]. Our language should let users write arguments and objections, and the engine derives the attack edges. Raw "A attacks B" edges belong only to an expert-level abstract-AF escape hatch.
3. **Strict rules must be certified by the kernel, and the kernel's consequence relation must satisfy contraposition.** ASPIC+'s rationality postulates (sub-argument closure, strict closure, direct/indirect consistency) are guaranteed only if axioms are consistent, strict rules are closed under transposition (or `⊢` closed under contraposition), and the preference ordering is "reasonable" [1]. Classical-logic-based `⊢` gives contraposition for free; a deontic or modal kernel must be checked for it. Make "contrariness declarations" kernel-checked lemmas too (`⊢ ¬(a ∧ b)`) [INFERENCE].
4. **Default to grounded semantics and last-link preference.** Grounded acceptance is P-complete for plain AFs [2] and polynomial for ASPIC+ under last-link with elitist or democratic lifting; under weakest-link, grounded acceptance is NP-hard [3]. Normative rules (Kant's maxims, duties) are the case the ASPIC+ authors say last-link suits [1]. Report a three-valued status (accepted / rejected / undecided) rather than hiding "undecided".
5. **Do not enumerate arguments.** The number of ASPIC+ arguments can be exponential in theory size; Lehtonen et al. avoid it by reasoning over *assumptions* `(P, D)` = (ordinary premises, defeasible rules), with grounded computed as a polynomial least fixpoint [3]. Our engine should be built on that representation from day one.
6. **Make grounded results certifiable.** A grounded labelling has a linear-time-checkable certificate (ranked in/out levels; or a proponent winning strategy tree in the grounded argument game [4]). This gives an optional small checker that can sit next to the kernel without becoming a second kernel [INFERENCE]. Credulous stable/preferred have NP witnesses (the extension itself); skeptical preferred is Π₂ᴾ-complete [2], so do not promise certificates there.
7. **ABA is the natural bridge to "minimal assumption sets".** In ABA an argument *is* a set of assumptions plus rules deriving a claim, and attack is "derives the contrary of one of your assumptions" [5]. Our Kant goal (e), explicit/minimal premise sets, is the same object: the premise set Γ in a kernel theorem `Γ ⊢ FUL` is an ABA assumption set, and objections attack members of Γ [INFERENCE]. Keep ABA export/import (the ICCMA ABA track format is flat ABA [5]) as a first-class target.
8. **Critical questions become exceptions/undercutters, with an explicit burden-of-production tag.** Walton-style schemes plus critical questions are formalised in ASPIC+ as a defeasible rule plus underminers/undercutters [1] and in Carneades as ordinary premises, *assumptions* and *exceptions* depending on who bears the burden of production [6]. Our scheme library (including Kantian schemes) should use the same three premise kinds.
9. **CNL for objections should have a handful of attack-shaped connectives**: "assuming", "unless", "presumably … because", "but … rebuts", and "reply" as *just an argument that attacks an objection* (no special relation). Keep strict ("therefore", kernel-checked) visibly distinct from defeasible ("presumably").
10. **Static argument-map tools (Argdown, Rationale, Kialo) show what to copy and what to fix.** Copy Argdown's `(1) premise … ---- (2) conclusion` reconstruction and statement-equivalence classes; fix its core weakness, that equivalence of statements is merely asserted (Argdown "can not and will not check" it [7]) — our kernel can check it.
11. **Differential testing, not formal proof, protects the evaluator.** Mechanised abstract argumentation exists in Isabelle/HOL [8], but I found no mechanised ASPIC+ or any substantial Lean/Coq development. Cross-check our semantics against ICCMA solvers and ASPARTIX [9][10], and treat existing solvers as having bugs too (a recent Rust ASPIC+ engine was validated partly with test cases built from known bugs in other solvers [11]).
12. **Keep the defeasible engine outside the trusted kernel and say so in the output.** The kernel certifies strict steps; "accepted under grounded semantics" is a computed property of declared data, and every report must name the semantics, the preference principle and the declared theory it was computed against.

## Findings

### 1. Dung abstract argumentation frameworks

**Definition.** An AF is a pair (A, ⇝) of arguments and an attack relation. A set S is *conflict-free* if it contains no attack; an argument X is *acceptable* w.r.t. S if every attacker of X is attacked by a member of S. S is *admissible* if conflict-free and every member is acceptable w.r.t. S; *complete* if additionally it contains everything acceptable w.r.t. it; *grounded* = the ⊆-minimal complete extension (the least fixpoint of the characteristic function F(S) = {args defended by S}); *preferred* = ⊆-maximal complete (equivalently admissible) set; *stable* = conflict-free and attacks every argument outside it [1][12]. The ICCMA 2023 problem statement adds semi-stable, stage and ideal [13].

**Labellings.** The equivalent labelling view assigns each argument In / Out / Undec; extension and labelling semantics are in one-to-one correspondence for these semantics [8]. For reports to users, the labelling is the right output: *In* = accepted, *Out* = defeated by an accepted argument, *Undec* = unresolved.

**Acceptance modes.** Credulous (in some extension) vs. skeptical (in all extensions). Properties that matter here: grounded is unique and skeptical; stable extensions may not exist (e.g. an odd attack cycle), which is a trap for a user-facing tool that returns "no extension"; admissible-based semantics always have at least the empty extension.

**Complexity** (Dvořák & Dunne, Handbook of Formal Argumentation, general AFs) [2]:

| Semantics | Credulous acceptance | Skeptical acceptance | Extension verification |
|---|---|---|---|
| grounded | P-complete | P-complete | P-complete |
| stable | NP-complete | coNP-complete | in L |
| admissible | NP-complete | trivial (∅ is admissible) | in L |
| complete | NP-complete | P-complete (= grounded) | in L |
| preferred | NP-complete | **Π₂ᴾ-complete** | coNP-complete |
| semi-stable / stage | Σ₂ᴾ-complete | Π₂ᴾ-complete | coNP-complete |
| ideal | Θ₂ᴾ-complete | Θ₂ᴾ-complete | Θ₂ᴾ-complete |

(The ideal row's verification cell is read from a flattened table extraction; treat the exact cell mapping for ideal/semi-stable as medium-confidence. Grounded/stable/preferred/complete cells are consistent with the standard results and with the narrative in the same chapter [2].) Credulous acceptance under admissible equals credulous under preferred; skeptical complete = grounded membership [2]. Tractable fragments exist (acyclic, bipartite, bounded treewidth-like parameters) [2], but our frameworks will be small, so asymptotics matter less than *predictability*: grounded is cheap and unique, so it should be the default.

**Solvers.** ICCMA 2023 (organised by Järvisalo, Lehtonen, Niskanen) has four tracks: Main (sequential, open-source), No-Limits (parallel/portfolio), Approximate, Dynamic (via the IPAFAIR incremental API), plus an ABA track [13]. Main-track tasks are DC-σ, DS-σ, SE-σ over complete, preferred, stable, semi-stable, stage and ideal; ranking is PAR-2 with a 1200 s CPU limit [13]. The ABA track uses flat ABA with complete/preferred/stable [13]. Input uses "a simplified index-based format" new in 2023 [14]. Representative reasoners: µ-toksia (SAT-based) [15]; ASPARTIX (answer-set-programming encodings; covers Dung AFs, preference-based AFs, value-based AFs, bipolar AFs, Modgil's extended AFs with attacks on attacks, AFs with recursive attacks, SETAFs with collective attacks, claim-augmented AFs) [10]. A catalogue of tools is maintained at "Fantastic Argumentation Tools" [16] and the ICCMA resource page [9]. TOAST is a web tool for ASPIC+ from ARG-tech [17]. I did not retrieve documentation for Tweety beyond its appearance in search results `[unverified]`.

**Machine-checked formalisations.** Steen & Fuenmayor encode AFs in Isabelle/HOL: extension- and labelling-based semantics for conflict-free, admissible, complete, grounded, preferred, stable, semi-stable, ideal and stage, with verified correspondences between the two views, and use Sledgehammer and Nitpick for exploration/counterexamples [8]. This is a *reference semantics* rather than a verified solver. I found no mechanised ASPIC+ in Isabelle, Coq or Lean, and the only Lean item surfaced was a planning issue in a course repository, not a development `[unverified; weak evidence]`. Practical consequence: if we want machine-checked metatheory (e.g. the Fundamental Lemma, grounded = least fixpoint), we either prove it ourselves in a richer system than our FOL/modal kernel, or cross-check against Steen-Fuenmayor's Isabelle theories.

### 2. ASPIC+ in detail

**Ingredients** (Modgil & Prakken tutorial) [1]:

- An *argumentation system* AS = (L, R, n): a language L closed under negation, rules R = Rₛ ∪ R_d (strict `φ₁,…,φₙ → φ`; defeasible `φ₁,…,φₙ ⇒ φ`), and a partial *naming* function n: R_d → L, so that "rule r applies" is a formula one can attack.
- A *knowledge base* K = Kₙ ∪ Kₚ: axioms (cannot be attacked) and ordinary premises (can be undermined).
- *Arguments* are finite inference trees built from K by chaining rules; each carries Prem, Conc, Sub, DefRules, TopRule. An argument is *strict* if DefRules = ∅, *firm* if Prem ⊆ Kₙ.
- *Attack* is of three kinds: **undercut** (A's conclusion is −n(r) for a defeasible top rule r used in B), **rebut** (A's conclusion is −φ for a sub-argument of B whose top rule is defeasible and concludes φ), **undermine** (A's conclusion is −φ for an ordinary premise φ of B). No attack on strict inferences or their conclusions.
- *Defeat*: undercutting always succeeds; rebutting and undermining succeed only if the attacker is not strictly weaker than the attacked sub-argument (A ⊀ B′), per an argument ordering. A structured framework ⟨A, C, ⪯⟩ then induces a Dung AF on the defeat relation and one applies grounded/preferred/stable semantics [1]. A formula is skeptically/credulously justified if it is the conclusion of a skeptically/credulously justified argument [1].
- The newer literature generalises negation to a *contrariness* function, distinguishing *contrary* (asymmetric) from *contradictory* (symmetric) conflict; contrary-based attacks never depend on preferences [3].

**Why the "strict attacks are forbidden" rule matters.** If conclusions of strict inferences could be attacked, extensions can violate strict closure and indirect consistency even with transposition-closed rules; the tutorial gives a worked "Married/Bachelor" counterexample [1]. This is the formal reason that, in our language, *a kernel theorem is never objected to directly; one objects to the premises it depends on*.

**Rationality postulates** (Caminada & Amgoud 2007) [1]: for each complete extension E: (i) sub-argument closure, (ii) closure under strict rules, (iii) direct consistency, (iv) indirect consistency. Modgil & Prakken's theorem: they all hold if the theory is *well-defined* (axioms indirectly consistent; closed under transposition or contraposition) and the argument ordering is *reasonable* (strict-and-firm arguments strictly preferred; strength depends only on defeasible rules/ordinary premises; acyclic; and B ≺ A implies B′ ≺ A for some maximal fallible sub-argument B′); weakest-link and last-link orderings are reasonable [1]. With no strict rules or axioms, even the reasonableness condition drops [1]. Transposition: for each strict `φ₁…φₙ → ψ` also include `φ₁,…,−ψ,…,φₙ → −φᵢ`. A cheap route: derive strict rules from a Tarskian consequence operator (`S → p` iff `p ∈ Cn(S)`), which gives contraposition automatically under natural assumptions on negation [1].

**Two ways to build classical logic into ASPIC+** [1]: (a) "crude": put every classically valid inference into Rₛ (steps collapse to one; automatically transposition-closed); (b) "sophisticated": put a classical axiom system (axioms in Kₙ, modus ponens in Rₛ), which gives long strict sub-arguments and does *not* automatically give transposition — one then relies on `⊢` contraposing. **For us, (a) is the kernel interface**: a strict step is "the kernel has a theorem Γ ⊢ ψ, cite it". The kernel's proof object is the justification of the strict step; the defeasible layer only needs the sequent.

**Preference principles** [1]: priorities are given on defeasible rules (≤) and ordinary premises (≤′), lifted to sets by *elitist* (compare minima) or *democratic* (compare maxima) ordering, and to arguments by *last-link* (compare the last defeasible rules; premises only if both are strict) or *weakest-link* (compare all fallible elements). Last-link suits legal/normative rules, weakest-link suits epistemic reasoning — the library-access example (Snores ⇒ Misbehaves ⇒ AccessDenied vs Professor ⇒ ¬AccessDenied) flips outcome between the two, and the Scottish-whisky example flips the other way [1]. Kant's normative reasoning is the former case [INFERENCE from [1]'s own guidance].

**Complexity and algorithms for the structured level.** Argument construction can blow up (Strass–Wyner–Diller show the number of arguments is not polynomially bounded; cited in [3]). Lehtonen–Odekerken–Wallner–Järvisalo (KR 2024) show that for last-link with either lifting, credulous acceptance under admissible/complete/preferred/stable is NP-complete, skeptical acceptance is polynomial for admissible/complete, coNP-complete for stable and Π₂ᴾ-complete for preferred, grounded is polynomial — the same as plain AFs, i.e. *preferences do not add complexity under last-link*; under weakest-link grounded is NP-hard [3]. Their method: rephrase semantics over assumptions `(P, D)` with P ⊆ Kₚ, D ⊆ R_d, closure Th(P, D) computed by forward chaining, "defeat" and "defence" defined on assumptions, and grounded = least fixpoint of a characteristic function on `(P, D)` in at most |Kₚ|+|R_d| iterations [3]. They give ASP encodings that scale much better than translating to AFs [3]. A pure-Rust ASPIC+ system ("pickaxe") exists, restricted to the Bernays–Schönfinkel fragment so Herbrand grounding terminates, with eight Dung semantics, SAT backend and SCC decomposition, last/weakest-link with elitist/democratic liftings, and accrual semantics [11]. It is a candidate for reading or reuse (licence not checked).

**ASPIC+ is a family, not one system.** The DeLP comparison notes that ASPIC+ "is not a single framework but a family of frameworks varying on several elements" [18]; we must pick and document one instance.

### 3. Assumption-based argumentation (ABA)

A flat ABA framework is (L, R, A, ‾): literals, rules `h ← b₁,…,bₙ`, a set of assumptions A ⊆ L (never rule heads, hence "flat"), and a contrary map ‾ from assumptions to literals [13]. X ⊢ a if a is derivable from assumptions X via R. A set A₁ attacks A₂ if the contrary of some a ∈ A₂ is derivable from A₁; defence, conflict-freeness, admissible/complete/preferred/stable follow Dung [13]. ICCMA 2023's ABA track poses DC/DS/SE over complete/preferred/stable [13]. ABA arose from Bondarenko–Dung–Kowalski–Toni's argumentation-theoretic account of default reasoning [13]. Non-flat ABA can be captured as bipolar argumentation (title of a 2024 paper) [19]; I did not read it.

Relevance: (a) ABA is as expressive as needed for propositional defeasible rules and is the formalism with the cleanest solver ecosystem after plain AFs; (b) its "arguments are sets of assumptions" view gives the minimal-support structure we need for goal (e); (c) ASPIC+ without preferences and ABA are known to be inter-translatable in the literature `[unverified: recalled from the tutorial's section 5 summary, not read here]`.

### 4. Value-based and bipolar frameworks

**Value-based AFs (Bench-Capon).** A VAF extends a Dung AF with a function mapping each argument to a *value* it promotes; an *audience* is a (partial or total) ranking of values; an attack succeeds only if the attacked argument's value is not ranked above the attacker's for that audience (so each audience yields a plain AF) [20]. The motivating claim in the abstract: this "show[s] how rational decision is possible in cases where arguments derive their force from the social values their acceptance would promote" [20]. Follow-up work covers *audiences in argumentation frameworks* (AIJ 2007) and the complexity of value-based systems [21][22]. From memory `[unverified]`: *objectively acceptable* = acceptable for every audience, *subjectively acceptable* = for some audience; with a value-ranking acyclicity condition the preferred extension per audience is unique and polynomial to compute, while objective/subjective acceptance in general is coNP/NP-complete. Preference-based AFs (PAFs) that simply delete weaker attacks are known to violate the rationality postulates and are the reason ASPIC+ applies preferences differently [1].

**Why this matters for Kant (design analogy, not a published result).** The categorical imperative claims validity for *all* rational agents regardless of inclination. A VAF "audience" is the formal home of agent-relative priorities (inclinations, ends, value rankings). The test "does the conclusion hold for every audience?" is a computational reading of *universal validity*, and failing it for some audience flags which value ranking the argument smuggles in [INFERENCE]. Keep audiences as an analysis tool on the Dung layer, not as part of the kernel.

**Bipolar AFs (BAFs)** add a *support* relation; ASPARTIX supports them [10], and several admissibility variants (d-, s-, c-admissible) exist there [10]. Probably unnecessary: ASPIC+ already represents support as inference.

### 5. Carneades

Carneades is a formal model of argument structure and evaluation that "applies proof standards to determine the acceptability of statements on an issue-by-issue basis", with three premise types (ordinary premises, assumptions, exceptions) and the dialectical status of statements (stated, questioned, accepted, rejected) used to allocate the burden of proof [6]. It separates burden of production from burden of persuasion; proof standards include "scintilla of evidence" (SE) and "best argument" (BA); the murder/self-defence example shows how changing the proof standard after the defence meets its burden of production models criminal-law allocation [6]. Critical questions of Walton schemes are modelled as assumptions or exceptions depending on who should bear the burden of production; for expert-opinion arguments, the expertise and backup-evidence questions are assumptions, while others are exceptions [6]. A reconstruction of Carneades in ASPIC+ exists (title located: "Relating Carneades with abstract argumentation via the ASPIC+ framework") [23]. Prakken showed burden of persuasion cannot be expressed in mainstream AI argumentation formalisms [6]; Carneades is the part of the field where "who has to prove it" is first-class.

For us: the premise *kinds* are worth copying immediately (they are exactly "assumed unless attacked" vs "must be supported" vs "exception"). Proof standards and dialogical status can wait; moral argument, unlike litigation, has no judge assigning burdens, so a fixed "default = grounded" burden (the proponent must defend against every standing objection) is a defensible starting policy [INFERENCE].

### 6. DeLP

Defeasible Logic Programming (García & Simari 2004) is rule-based with strict and defeasible rules, specificity as default preference, and *dialectical trees* for warrant (an argument is warranted if it wins its tree) [18]. The García–Prakken–Simari comparison finds DeLP's definitions "intuitively appealing" but possibly violating strict closure and indirect consistency; DeLP's warrant can yield sets of warranted arguments that are not admissible; and, with DeLP's warranting changed to grounded semantics, DeLP warrant and ASPIC+ justification coincide under minimality/consistency assumptions [18]. Takeaway: don't adopt DeLP's bespoke semantics; borrow *generalised specificity* as an optional default priority principle `[unverified: specificity details not read here]`, and borrow the dialectical-tree *presentation*, which is just the grounded argument game (below).

### 7. Argument games and explanations

The grounded argument game: proponent (P) and opponent (O) alternate; P must move *strictly* defeating arguments, O may move any defeater; P may not repeat arguments; a player who cannot move loses; A is provably justified iff P has a winning strategy starting from A. This is sound and complete for grounded semantics (Prakken 1999; Modgil & Caminada 2009) [18]. A P-strategy is a tree branching only at O's choices, listing *all* defeaters of each P move [18]. This tree *is* the user-facing explanation: "accepted because every objection has an accepted reply". It is also (with an exhaustiveness check) a certificate.

### 8. Walton schemes and critical questions

Argumentation schemes are "stereotypical non-deductive patterns of reasoning, consisting of a set of premises and a conclusion that is presumed to follow", evaluated through scheme-specific critical questions [1]. Example (position to know) [1]: premises "A is in the position to know whether P", "A asserts P"; conclusion P; critical questions (1) Is A in position to know? (2) Did A assert P? (3) Is A honest/reliable? Formalised in ASPIC+ as `d_w(x,φ): PositionToKnow(x,φ), Says(x,φ) ⇒ φ`, with CQs 1 and 2 as *underminers* of the premises and CQ 3 as an *undercutter* `¬Credible(x) ⇒ ¬d_w(x,φ)` [1]. Pollock's perception and memory rules (`Sees(x,φ) ⇒ φ`, `Recalls(x,φ) ⇒ φ`) with undercutters are the same idea [1]; rules are schemas over ground instances and so are their names, letting you attack one instance without affecting others [1]. The full compendium is Walton, Reed & Macagno, *Argumentation Schemes* (CUP 2008; front matter retrieved) [24]; the AIF represents schemes as Forms with presumptions and exceptions [25]. I did not verify the number of schemes in the compendium.

### 9. AIF and the Argument Web

The Argument Interchange Format (Chesñevar et al. 2006) models arguments as networks of *information nodes* (I-nodes: claims, premises) and *scheme nodes*: rule-application (RA), conflict-application (CA) and preference-application (PA); I-nodes connect only through scheme nodes (no direct I-to-I links, so no edge typing is needed); scheme nodes may connect directly to scheme nodes, which is how undercutting (a CA attacking an RA) is represented [25]. Three layers: abstract ontology; scheme definitions (Walton schemes with premise/conclusion/presumption/exception descriptors, per Rahwan et al. 2007); and instances that "fulfil" scheme descriptors [25]. Dialogue extensions add locution nodes and transition-application nodes (Inference Anchoring Theory) [25]. Equivalences with Carneades, ASPIC+, Rationale and evidence-based AFs have been shown with simplifying assumptions [25]. AIFdb at early 2017 held about 11,000 arguments with 60,000 claims, in 70+ corpora [25]; AIF is serialisable to RDF/OWL, JSON, Prolog, DOT [25]. A logical specification of AIF exists (Bex, Modgil, Prakken, Reed) [26].

Lesson: a *graph interchange format with typed scheme nodes* is what lets different tools share arguments. Our internal representation should be isomorphic to AIF's RA/CA/PA distinction so that an AIF export is a straightforward serialisation, even though our semantics is ASPIC+ not AIF's [INFERENCE].

### 10. Argument mapping tools and what they teach

**Argdown** (Markdown-like): statements are non-repeatable *occurrences*; identity is expressed by giving statements the same title `[Title]: text` (an *equivalence class*), explicitly because string identity is both too strong ("He is the best player") and too weak ("Messi is the best player" vs "The best player is Messi") [7]. Arguments are reconstructed as numbered premise/conclusion steps separated by `----`, with `{uses: [...]}` metadata naming the premises used in each inference; relations between statements/arguments are indentation-based (`+`/`-` style symbols) [7][27]. Argdown "can not and will not check if the members of an equivalence class really are logically and semantically equivalent" [7]. There is a VS Code extension, Pandoc and Obsidian integration [28].

**Rationale** and **Kialo** are pro/con tree tools (I located documentation and a Springer paper on "benefits and limitations of modern argument map representation" [29] but did not read them in depth; tree structure and lack of semantic equivalence are the usual critiques `[unverified]`). The Argument Web paper notes that static graph navigation becomes unmanageable beyond ~100 components, with a 45-minute debate analysis giving ~500 nodes [25]; this is not a concern for Kant's four examples but is for later corpora.

Lessons: (i) users want prose-first, line-oriented source; (ii) statement identity must be semantic, not textual; (iii) show inference steps explicitly; (iv) maps are for presentation, the logic must be elsewhere.

### 11. Computational formalisations of philosophical arguments / Kant

Existing Kant formalisations I located: Lindner & Bentzen on the Formula of Humanity (arXiv 1801.03160) [30]; Singh's "Automated Kantian Ethics: A Faithful Implementation" (KI 2022, arXiv 2207.10152) [31]; Olson's "Formula of the Universal Law Logic (FULL)", a multi-sorted quantified modal logic tested on three Kantian cases (arXiv 2604.14254, abstract read) [32]; and the Isabelle/HOL LogiKEy workbench for ethical/legal reasoning [33]. From titles and abstracts only, none of these is built around an objection/reply layer `[INFERENCE]`; that is where our defeasible layer adds value. The Argument Web paper includes an example in the philosophy of mathematics showing the pieces working together [25] (I did not read it).

### 12. How a defeasible layer sits on a deductive kernel

Proposed layering [INFERENCE, grounded in the ASPIC+ definitions above]:

- **Kernel (trusted).** Produces `Thm { hyps: Set<Formula>, concl: Formula }` for the deductive logic (FOL → modal → deontic). Nothing about argumentation lives here.
- **Theory module (untrusted data, kernel-validated where possible).** A `Theory` holds: language L with a `contrary(φ) -> {ψ}` map; strict rules, each a reference to a `Thm` (so `Rₛ` = "citable kernel theorems"); defeasible rules with names (`n`); axioms Kₙ and ordinary premises Kₚ; priorities on rules and premises. *Validity checks the loader should perform:* each strict rule cites a theorem; each declared contrariness is backed by a theorem `⊢ ¬(a ∧ b)` (contradictory: also `⊢ a ∨ b`); axiom set indirectly consistent (undecidable in general, so record as an explicit flagged assumption or check with the kernel's finite-model facility); strict rules closed under transposition (generate automatically from the theorem if the kernel contraposes).
- **Engine (untrusted, deterministic).** Computes assumptions-based defeat, grounded labelling (and later stable/preferred via SAT), and a proponent strategy tree for any queried claim.
- **Certificate checker (small, optional, trusted-adjacent).** Re-verifies a grounded labelling/strategy tree against the theory: each strict step cites a valid theorem, each listed defeat is a defeat per ASPIC+, labelling is a fixpoint. Linear/polynomial. This lets "accepted under grounded semantics" be machine-checked without enlarging the kernel [INFERENCE]. Note the hard part: certifying that the opponent's list is *exhaustive* (all defeaters considered) needs the checker to recompute defeaters, which in the `(P, D)` representation is polynomial under last-link [3].
- **Report.** Always print: semantics (grounded), preference principle (last-link, elitist), the theory fingerprint, the claim's status (In/Out/Undec), the supporting argument, each standing objection with its status and the reply that defeats it; and a note "strict steps kernel-checked as theorem #…; defeasible steps and priorities are declared data".

**Interface to the Kant milestones.**
- (a) FUL derivation from Groundwork II premises: a pure kernel theorem. The defeasible layer wraps it: Γ (the explicit premise set) become ordinary premises; objections to Γ members are undermining attacks. 
- (b) Contradiction-in-conception/will tests on the four examples: the *test* (derive a contradiction from the universalised maxim plus a system-of-nature theory) is kernel work; the *inference to impermissibility* and the maxim's description are defeasible. Likely objection classes (proposal): mis-described maxim (undercutter of "this is the agent's maxim"), disputed teleological/natural-law premise (undermine), tailored-maxim/false-positive objection (undercutter of the scheme "fails universalisation ⇒ impermissible").
- (c) Equivalence of formulas: kernel. Bridging assumptions become named premises; "equivalent only if bridging premise B is accepted" is then a statement about B's status.
- (d) Groundwork III argument from freedom: kernel derivation plus a record of which premises are contested. A circular justification cannot be an ASPIC+ argument (arguments are finite well-founded trees [1]); the circularity must be exhibited by the deductive layer's dependency analysis `[INFERENCE]`.
- (e) Countermodels/minimal sets: kernel countermodels show a premise is necessary; the ABA-style assumption-set view gives *minimal* supporting sets; the labelling gives *which objection removals flip a conclusion* [INFERENCE].

### 13. Natural-language-like syntax for objections and replies

Principles [INFERENCE, informed by the ASPIC+ attack taxonomy [1], Carneades premise types [6], Argdown [7]]:

1. Statements are kernel formulas with CNL renderings; identity is semantic (via kernel normalisation/equivalence theorems), unlike Argdown.
2. One verb per attack kind, so users choose the attack *target*, not an edge type:
   - **"But X."** after a claim → rebuts the claim (the claim must itself be a defeasible conclusion).
   - **"Not so: assuming P is unjustified because X."** → undermines ordinary premise P.
   - **"The step from … to … fails when X."** / **"unless X"** → undercuts the named rule.
   - **"Reply:"** introduces an argument whose conclusion contradicts an objection's conclusion, or undercuts/undermines it; *no special reply relation*, replies are arguments.
3. Distinguish certainty levels in the verbs: `strictly` / `therefore (by theorem T)` for kernel steps; `presumably … because …` for defeasible steps; `assume P` for an ordinary premise; `take P as given` for an axiom (a flagged, auditable act).
4. Exceptions attached to rules: `Presumably H because B, unless E.` compiles to one defeasible rule named r and declares E (or its contrary) as an undercutter content; `unless` with *burden tag* `(objector must show)` vs `(proponent must show)` maps to Carneades's exception vs assumption [6].
5. Priorities in prose: `Rule R1 outranks R2.` / `Premise P outranks Q.`; always local and named.
6. Output in the same style: `Claim C is accepted (grounded). Objection O1 is rejected because Reply R1 is accepted and R1 is not weaker than O1.`

Illustrative sketch (syntax not final):

```
Claim C1: Making a lying promise to get a loan is impermissible.

Argument A1 for C1:
  Assume P1: The maxim "I will make a promise I do not intend to keep, in order to get money" is the agent's maxim.
  Presumably, by scheme "universal law test" (rule R1), if a maxim cannot be willed as a universal law, it is impermissible.
  Strictly, if the maxim were universal, promising would be impossible (theorem T7).
  Therefore C1.

Objection O1 to A1, undermining P1: The agent's maxim also includes "when I am in dire need". 
Reply to O1: Dire need is not a condition the agent's willing refers to, because ... 
Objection O2 to A1, undercutting R1: The test misfires when the maxim is re-described to be self-defeating by construction.
```

The key surface rule: nothing can be attacked "at" `Strictly …` lines, and the parser says so, pointing at premises that line depends on.

### 14. Pitfalls and known problems to design around

- **Rationality postulates fail silently** if strict rules are not transposition-closed, if axioms are inconsistent, or if the preference ordering is unreasonable [1]. Add loader checks or prominent warnings.
- **Preference-based AFs (naive "drop weaker attacks")** violate the postulates; use ASPIC+ defeat [1].
- **Argument-count explosion** [3] and **weakest-link NP-hardness for grounded** [3].
- **Stable semantics may have no extension**; skeptical preferred is Π₂ᴾ-complete [2]. Avoid making these defaults.
- **Cycles and circular support.** AF semantics handles attack cycles; support cycles cannot occur in finite argument trees [1]. Relevant to Groundwork III (see §12).
- **Solver bugs** exist; one ASPIC+ implementation's evaluation was designed partly from "known bugs in existing solvers" [11].
- **Contrariness is a modelling decision.** In a deontic setting `O(φ)` vs `P(¬φ)` is contradictory, `O(φ)` vs `O(¬φ)` (dilemma) is contrary or contradictory depending on the logic; it must be kernel-derived or the model is unsound [INFERENCE].
- **Naming of rules** matters: undercutting requires a name `n(r)` in the language; schema rules need schema names [1].

## Recommendations

Ordered by priority; each with tradeoff.

1. **Fix the architecture contract first** (cheap, prevents rework): strict rule = citation of a kernel `Thm`; defeasible rules, premises, priorities, contrariness = declared data; attacks computed. *Tradeoff:* less flexible than allowing raw attack edges; add an expert "abstract AF" mode separately.
2. **Implement the abstract AF core in Rust** (`arg-core`): graph, characteristic function, grounded labelling (least fixpoint), complete/preferred/stable via a simple backtracking/SAT (frameworks here are small), In/Out/Undec labellings, Dung's Fundamental Lemma as property tests. ICCMA 2023 AF I/O so we can run µ-toksia/ASPARTIX as oracles in differential tests [9][10][13][15]. *Tradeoff:* a mini SAT layer is extra work; defer to a later phase and start with exact enumeration.
3. **Implement ASPIC+ in the assumptions representation** (last-link, elitist and democratic liftings, contrary/contradictory, undercut/rebut/undermine), grounded as least fixpoint over `(P, D)` [3], with argument *reconstruction on demand* only for explanations. Do not materialise all arguments. Tests: the tutorial's running examples (Examples 3.7, 3.13, 3.18, 3.22, 3.25, 3.26, 4.1) with the published outcomes [1]; and the KR 2024 running example [3] (16 arguments; under democratic lifting the unique complete/stable/preferred extension is given there). *Tradeoff:* weakest-link only via the slow, argument-based route (NP-hard grounded) — offer it only as an expert option.
4. **Wire the kernel in**: `Theory::add_strict(thm)`, contrariness backed by theorems, transposition auto-generation or kernel-checked contraposition. Provide `check_well_defined()` returning explicit failures (axiom consistency, transposition, reasonable ordering). *Tradeoff:* indirect axiom-consistency checking is incomplete; treat as an explicit, user-visible assumption.
5. **Explanations via the grounded argument game** [18]: produce the proponent strategy tree; render in CNL. Add the optional certificate checker once the report format stabilises. *Tradeoff:* checker doubles maintenance; build only if "machine-checked acceptability" is a stated deliverable (the user brief suggests it is for strict steps, less so for defeasible ones).
6. **CNL front-end for claims, arguments, objections, replies, exceptions, priorities** (§13), compiling to the theory data; produce parse errors that guide users from "attack on a theorem" to "attack the premise". Coordinate with the CNL research report on the grammar mechanism. *Tradeoff:* tight fixed connective set vs. natural phrasing; start rigid.
7. **Scheme library with critical questions** (Walton-style) as first-class declarations: premises (ordinary/assumption/exception per Carneades), conclusion, CQ list compiled to underminers/undercutters/exceptions [1][6]. Seed with Kantian schemes (universal-law test, humanity test, autonomy/kingdom tests) and a few general ones (expert opinion, position to know). *Tradeoff:* scheme design is philosophical work and bakes in interpretation; version-stamp schemes.
8. **Sensitivity/audience analysis**: (a) which objections' removal flips a conclusion (a minimal-assumption-set computation); (b) a VAF-style audience parameter for "accepted for every priority ranking" vs "some" [20]. These connect to Kant goal (e) and to universality. *Tradeoff:* mixes two notions of "preference"; keep audience-level analysis separate from rule-priority in the data model.
9. **Interop last**: ICCMA AF/ABA export; AIF (RA/CA/PA) export [25]; ASPARTIX/ASP encodings as an alternative backend [3][10]. *Tradeoff:* none structural; do after the model is stable.
10. **Defer**: bipolar frameworks, Carneades proof standards/dialogue status, DeLP specificity, accrual, probabilistic argumentation, dialogue-game protocols (DGDL/Arvina [25]).

**Build order summary:** (0) contract + data model → (1) `arg-core` AF library → (2) ASPIC+ engine on `(P, D)` → (3) kernel wiring and well-definedness checks → (4) explanation tree + report format → (5) CNL front-end → (6) schemes/CQs and Kantian schemes → (7) sensitivity/audiences → (8) certificate checker and export formats.

## Open questions

- **Which contrariness for deontic modalities?** `O(φ)` vs `¬O(φ)`, `O(φ)` vs `O(¬φ)` (permissible dilemmas), `F(φ)` vs `P(φ)`; ASPIC+ results depend on contraposition of the base logic, so the deontic kernel's choices constrain the defeasible layer. Coordinate with the deontic report.
- **What counts as a "reasonable" priority ordering for Kant?** Kant arguably denies genuine conflicts of duties, so rule priority may be nearly unused; the real defeasibility is in premises (maxim description, teleological facts). Unknown whether Kant scholars want any ranking at all (the contrast between perfect/imperfect duties is not a priority relation in ASPIC+'s sense) `[unverified; Kantian scholarship not in scope here]`.
- **Axiom consistency (Kₙ)** is a postulate precondition and undecidable in general; do we check by finite-model search, by kernel proof, or by explicit flagged assumption?
- **Grounded (skeptical, unique) vs. stable/preferred as the *philosophically* right acceptance notion** for moral argument. Grounded may leave genuine dilemmas "undecided", which may be the correct answer or may under-report.
- **Burdens of proof.** Is a standing-objection default (proponent must answer everything) right for moral argument, or should Carneades-like per-premise burdens be exposed? 
- **Certificate completeness.** Can the checker certify exhaustiveness of the opponent's move list cheaply and in a way that lives outside the kernel but is still convincing?
- **Rule schemas with variables.** ASPIC+ names are schemas over ground instances [1]; our FOL layer will have quantifiers. Do we restrict to finite domains/grounding (as pickaxe's Bernays–Schönfinkel restriction does [11]) or admit full first-order defeasible rules?
- **Formalising argumentation meta-theory.** Proving Dung's Fundamental Lemma etc. needs sets/second-order reasoning outside the planned FOL/modal kernel; do it in Isabelle/another system as a cross-check, or defer?
- **Maxim individuation.** Attacks on "this is the agent's maxim" are central to Kant's critics; whether to model them as undermining a premise or undercutting a scheme (both are possible) is a modelling choice that affects results.

## Sources

[1] Modgil, S. & Prakken, H. (2014). "The ASPIC+ framework for structured argumentation: a tutorial." *Argument & Computation* 5(1). https://webspace.science.uu.nl/~prakk101/pubs/ASPICtutorial.pdf (also https://www.tandfonline.com/doi/full/10.1080/19462166.2013.869766) — read pp. 1–19 and part of 20–21 (definitions, examples, postulates, scheme formalisation).
[2] Dvořák, W. & Dunne, P. "Computational Problems in Formal Argumentation and their Complexity" (Handbook of Formal Argumentation). https://www.dbai.tuwien.ac.at/staff/dvorak/files/HOFA-complexity-authorsversion.pdf — via keyword extraction of tables/narrative.
[3] Lehtonen, T., Odekerken, D., Wallner, J. P., Järvisalo, M. (2024). "Complexity Results and Algorithms for Preferential Argumentative Reasoning in ASPIC+." KR 2024. https://proceedings.kr.org/2024/49/kr2024-0049-lehtonen-et-al.pdf — read sections 1–5.
[4] Prakken (1999) and Modgil & Caminada (2009) argument games, as described in [18] (secondary; the primary papers were not retrieved).
[5] Toni, F. (2014). "A tutorial on assumption-based argumentation." *Argument & Computation*. https://content.iospress.com/articles/argument-and-computation/869878 (page blocked; existence confirmed by search). The flat-ABA definition used above is from the ICCMA 2023 track description [13].
[6] Gordon, T. F., Prakken, H., Walton, D. (2007). "The Carneades model of argument and burden of proof." *Artificial Intelligence* 171. https://webspace.science.uu.nl/~prakk101/pubs/GordonPrakkenWalton2007a.pdf (keyword extraction); https://doi.org/10.1016/j.artint.2007.04.010
[7] Argdown, "The Syntax." https://argdown.org/syntax/
[8] Steen, A. & Fuenmayor, D. "A Formalisation of Abstract Argumentation in Higher-Order Logic." https://arxiv.org/html/2110.09174v1 — read intro and §2.
[9] ICCMA resources page / solvers lists. https://resources.argumentationcompetition.org/ (found via search; page failed to load a TLS handshake when fetched). Also https://argumentationcompetition.org/2025/solvers.html (search result only).
[10] ASPARTIX. https://www.dbai.tuwien.ac.at/research/argumentation/aspartix/
[11] Jackson, A. "A Modular ASPIC+ Argumentation System (pickaxe)." https://alexjackson.uk/projects/pickaxe/ (abstract-level page; GitHub: https://github.com/alexjackson1/pickaxe linked from it).
[12] Dung, P. M. (1995). "On the acceptability of arguments and its fundamental role in nonmonotonic reasoning, logic programming and n-person games." *AIJ* 77(2). https://dai.fmph.uniba.sk/~sefranek/kri/dung.pdf (located; definitions taken from [1] and [13]).
[13] ICCMA 2023 tracks page. https://iccma2023.github.io/tracks.html; main page https://iccma2023.github.io/
[14] ICCMA 2023 news (index-based format, IPAFAIR). https://iccma2023.github.io/ ; rules: https://iccma2023.github.io/rules.html (link only).
[15] Niskanen, A. & Järvisalo, M. "µ-toksia: An Efficient Abstract Argumentation Reasoner." KR 2020. https://proceedings.kr.org/2020/82/kr2020-0082-niskanen-et-al.pdf (search result only).
[16] "Fantastic Argumentation Tools." https://people.cs.umu.se/~tkampik/argtools/page/index.html ; "Fantastic Argumentation Tools And Where To Find Them," https://ceur-ws.org/Vol-3757/paper4.pdf (search results only).
[17] TOAST (ARG-tech). http://toast.arg-tech.org/ (search result only).
[18] García, A. J., Prakken, H., Simari, G. R. "A Comparative Study of Some Central Notions of ASPIC+ and DeLP." TPLP. https://arxiv.org/html/1909.02810v2 — read abstract, history, §3.1.
[19] "Non-flat ABA Is an Instance of Bipolar Argumentation." https://orca.cardiff.ac.uk/id/eprint/168928/1/28944-Article%20Text-32998-1-2-20240324.pdf (title only).
[20] Bench-Capon, T. (2002/2003). "Value Based Argumentation Frameworks." https://arxiv.org/abs/cs/0207059 (abstract read); "Persuasion in Practical Argument Using Value-based Argumentation Frameworks," J. Logic Comput. 13(3). https://doi.org/10.1093/logcom/13.3.429
[21] "Audiences in argumentation frameworks." *AIJ* (2007). https://techreports.csc.liv.ac.uk/tr2005/ulcs-05-002.pdf (search result; not read).
[22] "Complexity in Value-Based Argument Systems." https://www.csc.liv.ac.uk/~tbc/publications/complexity.pdf (search result; not read).
[23] "Relating Carneades with abstract argumentation via the ASPIC+ framework for structured argumentation." https://content.iospress.com/articles/argument-and-computation/661766 (title only).
[24] Walton, D., Reed, C., Macagno, F. (2008). *Argumentation Schemes.* CUP. Front matter: https://assets.cambridge.org/97805217/23749/frontmatter/9780521723749_frontmatter.pdf (search result).
[25] Reed, C. et al. (2017). "The Argument Web: an Online Ecosystem of Tools, Systems and Services for Argumentation." *Philosophy & Technology* 30. https://pmc.ncbi.nlm.nih.gov/articles/PMC6979725/ — read first half.
[26] Bex, Modgil, Prakken, Reed. "On logical specifications of the Argument Interchange Format." https://pure.rug.nl/ws/portalfiles/portal/1571671914/exs033.pdf (search result only).
[27] Argdown, "Creating oldschool argument maps and inference trees." https://argdown.org/guide/creating-oldschool-argument-maps-and-inference-trees.html
[28] Argdown VS Code / Pandoc / Obsidian: https://argdown.org/guide/publishing-argdown-markdown-with-pandoc.html ; https://marketplace.visualstudio.com/items?itemName=christianvoigt.argdown-vscode (search results).
[29] "Some Benefits and Limitations of Modern Argument Map Representation." *Argumentation* (2023). https://link.springer.com/article/10.1007/s10503-023-09626-5 ; Rationale: https://docs.rationaleonline.com/guide/reasoning (search results only).
[30] Lindner, F. & Bentzen, M. "A Formalization of Kant's Second Formulation of the Categorical Imperative." https://arxiv.org/abs/1801.03160 (search result).
[31] Singh, L. "Automated Kantian Ethics: A Faithful Implementation." https://arxiv.org/abs/2207.10152 ; https://github.com/lsingh123/automatedkantianethics (search results).
[32] Olson, T. "Formalizing Kantian Ethics: Formula of the Universal Law Logic (FULL)." https://arxiv.org/abs/2604.14254 (abstract read).
[33] LogiKEy workbench. https://pmc.ncbi.nlm.nih.gov/articles/PMC7586073/ (search result).

Unverified items from memory, collected: Tweety capabilities; VAF objective/subjective acceptance and its complexity; ABA–ASPIC+ translatability; Kialo/Rationale critiques; DeLP specificity details; Kant on non-collision of duties and the circle in Groundwork III (not cited above to avoid false precision; see KantResearch report).
