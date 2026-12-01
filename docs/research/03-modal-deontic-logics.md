# Modal, Deontic, and Agency Logics for a Higher-Order Kernel: Embeddings, Model Finding, and a Logic Stack for the Kantian Milestone

**Scope.** This report surveys the logics needed to formalize normative and practical reasoning (normal modal logics, Standard Deontic Logic and its paradoxes, dyadic deontic logics, input/output logic, STIT agency logics, ability/“ought implies can”, first-order modal issues); how they are embedded *shallowly* in higher-order logic (Benzmüller's SSE approach, the LogiKEy workbench) and how faithfulness and countermodels work there; which finite-model-finding technologies exist and which are reachable from Rust; how maxims, actions, ends, agents and universalization can be represented; and finally a concrete, ordered logic stack for the Kant milestone (FUL derivation, contradiction-in-conception/will tests, equivalence of formulas, Groundwork III, minimal assumption sets). Items from memory that I could not retrieve are marked `[unverified]`; inferences of mine are marked `[INFERENCE]`.

## Key takeaways for this project

1. **Make every logic a library of definitions over the HOL kernel, never kernel axioms.** In a shallow semantic embedding, `□φ := λw. ∀v. R w v → φ v` is an ordinary definition; K, KD, T, S4, S5 differ only in *hypotheses about `R`*. The kernel stays small and conservative, and each Kant theorem carries its frame/bridge assumptions as explicit hypotheses — exactly the “explicit assumptions” goal. Frame conditions (`serial R`, `reflexive R`, …) must be bundled as named *theory parameters* (locale/structure style), not global axioms.
2. **Semantics-first embedding makes “derivable ⇒ valid” and “finite countermodel ⇒ invalid” nearly free.** Because the embedded connectives *are* the Kripke clauses, a kernel proof of the embedded formula is a proof of validity over all frames of the chosen class, and a finite HOL countermodel is literally a Kripke countermodel `[INFERENCE]`. The hard direction of faithfulness (relation to Hilbert axioms; completeness w.r.t. Henkin models) is a pen-and-paper metatheorem in the literature and is **not on the critical path** for the Kant milestone.
3. **Build a kernel-independent, untrusted finite model finder, but make its output *checkable* by the kernel.** Nitpick/Kodkod and Nunchaku show the design: enumerate domain cardinalities, translate to SAT, return a model. Our model finder should emit a finite structure that a small trusted *evaluator* re-checks (“M ⊨ premises, M ⊭ conclusion”), so the solver is outside the trusted base. UNSAT answers are only bounded evidence unless accompanied by a DRAT/LRAT proof and still never replace kernel proofs.
4. **Use SAT assumption literals for minimal-assumption-set search (goal e).** Tag each Kant premise with a selector literal; “premise P is necessary for C” = satisfiable(premises∖{P} ∧ ¬C) over a bounded domain; minimal sufficient subsets = MUS/core extraction. This needs an **incremental** solver: `cadical` crate (CaDiCaL 1.9.5, IPASIR-style API) fits; `splr` dropped incremental mode in 0.18.0; `varisat` is incremental and has proof/LRAT support but needs a maintenance check.
5. **Choose possibilist (constant-domain) quantification by default, add an explicit `exists_at w` predicate when actualist reasoning is required.** This is LogiKEy's default; it keeps Barcan and converse Barcan formulas valid (so they stop being a hazard) and agent/maxim quantification simple. Kant's universalization quantifies over *all rational beings*, which is naturally constant-domain; only “existing at a world” predicates (promisees, lenders) need care.
6. **Do not commit to one deontic logic.** SDL (KD) is the right *first* instrument for the Kant milestone because the FUL derivation and the four tests need consistency of the willable (D), not contrary-to-duty reasoning. But SDL's known failures (Ross, Good Samaritan, Chisholm, free-choice permission) mean the library should from day one structure deontic logics as swappable modules sharing an interface (`ought`, `permitted`, `forbidden`), with Åqvist E / Carmo–Jones DDL and input/output logic added later.
7. **Model Kant's hypothetical imperatives as conditional norms with wide-scope/I-O semantics, not material `O(E→M)` or detachment.** Groundwork II's analytic principle “whoever wills the end wills the means” is a premise of the FUL derivation; formalize it as an explicit bridge principle between a volition operator and a deontic operator. Input/output logic (rules SI, WO, AND, OR, CT) is the natural reusable-library home for it.
8. **Separate four distinct modalities in the Kant encoding, each its own KD/S5-style operator:** (i) *conceivability/natural possibility* in a “system of nature” (contradiction in conception), (ii) *rational willing* `W_a` (contradiction in will), (iii) *ability/choice* `[a]` (STIT-style, for ought-implies-can and freedom), (iv) *practical ought* `O`. Conflating them is the most likely source of an unsound-looking but “provable” FUL.
9. **Maxims should be first-class data (a record: agent-kind, circumstance, act-type, end), with `universalize : Maxim → Prop` a defined function.** Universalization is then a HOL term, the four duty tests are definitions over it, and maxims can be quantified over (needed for “for every maxim M, FUL(M) ⟺ FH(M)” bridges). Lindner & Bentzen's Kantian causal agency models are a published precedent for the Humanity formula.
10. **Expect and design for the “background theory of nature” to carry most of the load.** The contradiction-in-conception test is only decidable relative to an explicit theory of what a world governed by a universal law of nature is like (e.g., an institution of promising presupposes trust). The assumption inventory for goal (e) will mostly live there; give the language a first-class `assumption` declaration and make dependency tracking a kernel-visible feature.
11. **Defer in-kernel completeness proofs; keep the decidable-fragment option.** Propositional K/T/S4/S5/KD have the finite model property, so a certified decision procedure (or bounded model check) can close propositional goals; first-order and HO goals use kernel proof plus bounded countermodels `[INFERENCE]`.

## Findings

### 1. Normal modal logics and Kripke semantics

**Systems and frame conditions** (verified against the SEP Modal Logic entry). **K** = propositional logic + Necessitation (if ⊢A then ⊢□A) + Distribution `□(A→B)→(□A→□B)`. Extensions by axioms correspond to conditions on the accessibility relation `R`:

| Axiom | Name | Frame condition |
|---|---|---|
| `□A→◇A` | D | serial (∃u. wRu) |
| `□A→A` | M/T | reflexive |
| `□A→□□A` | 4 | transitive |
| `A→□◇A` | B | symmetric |
| `◇A→□◇A` | 5 | Euclidean |
| `□(□A→A)` | (shift-reflexivity) | wRv ⇒ vRv |

T = K+M; S4 = T+4; S5 = T+5 (equivalently S4+B). KD = K+D. The Lemmon–Scott theorem gives frame correspondence for all axioms of the form `◇ʰ□ⁱA → □ʲ◇ᵏA` (hijk-convergence); Sahlqvist generalizes it. SEP also states K is sound and complete for K-validity, S5 for validity over all non-empty world sets with universal accessibility.

**Interpretive point that matters here.** SEP stresses that `□A→A` is *wrong* for “it ought to be”: obligations are violated. Deontic frames are therefore at most serial (D), and the only reflexivity-like deontic condition is *secondary reflexivity* (`wRv ⇒ vRv`, validating `O(OA→A)`), which SEP discusses as the extension SDL+.

**Why this matters for the kernel.** Correspondence is a *second-order* fact. In a HOL kernel with a shallow embedding it is a provable theorem scheme rather than a meta-assertion: e.g. `(∀φ w. □φ w → φ w) ⟺ reflexive R` follows by instantiating φ to a singleton predicate in one direction. Such correspondence lemmas can live in the standard library and give users automatic reduction from “logic S” to “frame class”.

### 2. Standard Deontic Logic and its paradoxes

**SDL** (SEP): classical propositional logic plus `O(p→q)→(Op→Oq)` (K), `Op→¬O¬p` (NC, i.e. D), MP, and OB-NEC (`⊢p ⇒ ⊢Op`). Semantics: serial acceptability relation; `Op` true at `i` iff `p` true at all `i`-acceptable worlds. Equivalent *ordering* semantics: world-relative betterness orders plus the **Limit Assumption** (existence of best worlds), with “acceptable = best”; SEP cites Goble 2003 for the proof that this also determines SDL. Derived: OB-RM (inheritance), OB-M, `¬O⊥`, `O⊤`. Traditional scheme: `Pp := ¬O¬p`, `Ip := O¬p`, `OMp := ¬Op`, optional `¬Op∧¬O¬p`; the traditional threefold classification is equivalent (given RE and the definitions) to NC.

**Known problems** (verified in SEP section 4 and 6, and the LogiKEy paper):

- **Ross's paradox**: from `Op` infer `O(p∨q)` via RM (“You ought to mail the letter” ⊢ “…or burn it”). Responses: defend RM and blame pragmatics (Føllesdal & Hilpinen 1971; Castañeda 1981), or drop RM.
- **Good Samaritan** (Prior 1958): `O(h∧r)` entails `Or`: if helping the robbed man is obligatory then his being robbed is obligatory. Cause: RM over conjunction. Åqvist 1967 “Good Samaritans, contrary-to-duty imperatives, and epistemic obligations” is the classical reference.
- **Chisholm's contrary-to-duty (CTD) paradox** (Chisholm, *Analysis* 24, 1963, pp. 33–36): four sentences — ought to go; if goes, ought to tell; if doesn't go, ought not tell; doesn't go — that are intuitively consistent and logically independent but cannot be represented that way in SDL (either inconsistent or redundant). SDL with monadic O plus material conditional cannot capture both factual detachment and deontic detachment (SEP section 4.2 discusses the two types of detachment).
- **Forrester's gentle murder** (1984): “if Doe kills his mother he ought to do so gently” ⇒ in SDL, ought-to-kill.
- **Free-choice permission** (Kamp 1974): “you may take an apple or a pear” seems to imply may-apple ∧ may-pear, which SDL cannot give without trivializing.
- **Conflicting obligations / dilemmas** reject NC; SEP lists conflict-tolerant logics, prima facie vs. pro toto obligations, and priority structures.
- **Other principles under attack**: OB-NEC, OB-RM; hyperintensionality (truthmaker semantics).

**Implication for Kant.** The FUL derivation and the duty tests are *consistency* and *willability* arguments about a single agent's maxims; they stay within SDL/KD as a first approximation. But “you ought not to make a false promise even if you will in fact make it” (CTD flavour) and “weakening” issues (e.g., from “ought to help” to “ought that someone be in need”) are risk areas; the library should therefore expose a deontic interface and make it cheap to substitute E or I/O logic.

### 3. Dyadic and preference-based deontic logics

**Carmo & Jones DDL** (verified from Benzmüller, Farjami, Parent “Faithful semantical embedding of a dyadic deontic logic in HOL”): designed for contrary-to-duty conditionals; neighbourhood semantics; weakly complete over finite models; “immune to the well-known contrary-to-duty paradoxes, like Chisholm's.” Language: `¬`, `∨`, dyadic `○(ψ/φ)` (“ought ψ given φ”), `□` (all worlds), `□ₐ`/`□ₚ` (actual/potential versions of the current world), monadic `○ₐφ` (actual obligation) and `○ₚφ` (primary obligation). Model `⟨S, av, pv, ob, V⟩` where `av(s)⊆pv(s)`, `s∈pv(s)`, `av(s)≠∅`, and `ob : P(S)→P(P(S))` obeys five constraints, among them `∅∉ob(X)`, closure under intersection of non-empty subfamilies when the intersection meets X, and a restricted weakening/strengthening condition (`Y⊆X`, `Z∈ob(X)`, `Y∩Z≠∅ ⇒ Z∈ob(Y)`). Truth: `⊧ ○(ψ/φ)` iff `V(ψ)∈ob(V(φ))`. Pitfall flagged in the LogiKEy bibliography: Kjos-Hanssen (*Studia Logica* 105(1), 2017) “A conflict between some semantic conditions of Carmo and Jones for contrary-to-duty obligations” — i.e. DDL's semantic conditions themselves have been challenged; this reinforces keeping DDL optional rather than foundational.

**Åqvist's system E** (dyadic, preference-based): `O(B/A)` read as B holding in all *best* A-worlds under a betterness ordering `[unverified: precise clauses; only the existence of the Isabelle/HOL embedding and a faithfulness theorem were confirmed via search and the LogiKEy paper's section titles]`. The LogiKEy paper uses E as its worked example of an implemented state-of-the-art logic (its Sect. 4) and runs CTD examples on it; the Isabelle sources are in the LogiKEy repository.

### 4. Input/output logic (Makinson & van der Torre)

Verified from Parent/van der Torre/Sun's handout. A normative system is a set `N` of pairs `(a,x)` of propositional formulas (“given a, it ought to be that x”); semantics is *operational*, not truth-functional; four closure operations on input sets `A`:

| Operation | Rules derivable |
|---|---|
| out₁ simple-minded: `Cn(N(Cn(A)))` | SI, WO, AND |
| out₂ basic | + OR |
| out₃ reusable | + CT (cumulative transitivity: from (a,x), (a∧x,y) infer (a,y)) |
| out₄ basic reusable | + OR, CT |

Each has soundness and completeness w.r.t. its rule set; out₁ lacks OR and contraposition. SI = strengthening of input, WO = weakening of output. I/O logic avoids deriving obligations from *the norms' contrapositive* and handles CTD by not requiring a truth-conditional `O`. Constraints on the output (consistency filtering) are handled by Makinson & van der Torre's “constraints for input/output logics” (J. Phil. Logic 30(2), 2001) and permission is treated in a 2003 paper (both found via search). An embedding of I/O logic in HOL exists (“I/O Logic in HOL — First Steps”, arXiv 1803.09681, found via search).

**Relevance**: these closure operators are directly definable as HOL functions on sets of formula-pairs (inductive closure under rules), which suits a library that also needs a *syntactic* object (norm sets) — something modal embeddings do not provide.

### 5. Agency: STIT logic, ability, “ought implies can”

**STIT** (verified from SEP Logic of Action): a stit frame is `(T, <, Agents, C)` with `T` a set of moments, `<` an irreflexive tree ordering, and a choice function giving for each moment `m` and agent `i` a partition `C_i^m` of the histories through `m`; each cell is an *action open to i*. Formulas are evaluated at moment/history pairs. Two operators:
- Chellas stit `[i cstit: φ]`: φ holds throughout the agent's choice cell (positive condition).
- Deliberative stit `[i dstit: φ]`: cstit plus the negative condition that φ is not settled (not true at all histories through m).

They are interdefinable with historical necessity `□`: `dstit_i φ ↔ (cstit_i φ ∧ ¬□φ)`, `cstit_i φ ↔ (dstit_i φ ∨ □φ)`. Group agency extends naturally. Primary references: Belnap et al. (2001) collection, Horty's *Agency and Deontic Logic* (2001), Xu (1998) axiomatization (all attributed in SEP). Horty's papers “The deliberative stit” (J. Phil. Logic) and “Agency and obligation” (Synthese 1996) are the sources for dominance-based `ought`. Note the ontological stance of stit: actions are not individuated as entities (SEP); dynamic logic (PDL) is the alternative where actions are explicit terms.

**Ought implies can in deontic STIT** (verified, van Berkel & Lyon, DEON 2020): the traditional utilitarian deontic STIT validates only one reading, *Ought implies Ability* `⊗ᵢφ → ◇[i]φ` (OiA). They formalize **ten** OiC readings with labelled sequent calculi: OiLP (`⊗ᵢφ→¬⊗ᵢ¬φ`), OiAP (`⊗ᵢφ→◇φ`), OiA, OiV (violability, `⊗ᵢφ→◇¬φ`, equivalent to “no vacuous obligations”), OiR (refrainability, `⊗ᵢφ→◇[i]¬[i]φ`), and others including normative readings; they also construct *countermodels from failed proof search* to show independence and define an “endorsement principle” saying which readings commit one to which. The paper attributes OiC to Kant (A548/B576) but notes it is open which reading Kant would accept — a direct warning for goal (d): “ought implies can” is a *family* of principles and the choice must be an explicit assumption.

**Action logics beyond STIT** (SEP): dynamic logic `P→[S]Q`; situation calculus with Reiter's successor-state axioms (frame problem); event calculus; BDI (Cohen–Levesque, Rao–Georgeff on CTL) and KARO (dynamic logic with knowledge, belief, desire, ability `A`, opportunity, practical possibility, commitment). KARO's decomposition *ability + opportunity ⇒ practical possibility* is a useful template for “can” in Kant.

### 6. First-order modal logic: Barcan formulas and varying domains

Verified from SEP (section 16 “Quantifiers in Modal Logic”): adding quantifiers to modal logic is nontrivial. *Fixed-domain* semantics needs no change to classical quantifier rules, and the corresponding systems are axiomatized with the **Barcan Formula** (BF) added; with terms and classical rules, the **converse Barcan formula** (CBF) is provable and forces certain domain behaviour. Varying-domain semantics breaks one or both; actualist reservations (Linsky & Zalta 1994, Williamson 2013) can be answered by reading fixed-domain quantifiers as ranging over possibilia. The usual frame correspondences (BF ⇔ decreasing, CBF ⇔ increasing domains along `R`) `[unverified: not read in this session]`.

**Benzmüller's SSE treatment** (verified from the LogiKEy paper, Sect. 2.1): modal operators are λ-terms over a world type `i`; a quantifier is lifted to `Π' := λΦ.λw. Π(λx. Φ x w)` so `◇∀x.Px` becomes `λw.∃v. Rwv ∧ ∀x. Pxv`; this is a **possibilist** (constant-domain) quantification, and actualist quantifiers “can be introduced in a few lines” (via an existence predicate; see Benzmüller & Paulson). Quantification over all types, including higher types, is obtained with *one polymorphic definition*. Global validity is `∀w. φ w`; local validity is at a named actual world.

### 7. Shallow semantical embeddings (SSE) in HOL and the LogiKEy workbench

**SSE, concretely** (LogiKEy paper, verified):
- HOL (Church's simply typed λ-calculus with base types `o`, `i`; Henkin semantics) is the meta-logic; modal/deontic operators are *defined constants*; propositions are `i→o`.
- “Shallow” contrasts with “deep”: a deep embedding represents the logic's syntax as an inductive datatype and evaluates semantics recursively (typically requires inductive proofs and hampers automation); SSE directly encodes the *semantics*.
- Benefits cited: the standard translation of modal logic into FOL is realised inside the logic; propositional modal formulas reduce to guarded-fragment HOL; automation (Sledgehammer, Leo-III, SAT/SMT inside) works with no logic-specific provers.
- SDL (KD) is obtained by postulating that `R` is serial; K-schema and necessitation are then derivable, as is D.

**How faithfulness is proved.** Benzmüller & Paulson (“Quantified multimodal logics in simple type theory”, Logica Universalis 2013; arXiv 0905.2435) prove the quantified multimodal SSE sound and complete w.r.t. Henkin semantics for HOL. The DDL paper (arXiv 1802.08454) states the main theorem as: the embedding of DDL in HOL “is proven sound and complete, that is, faithful”; it uses Henkin-semantics HOL (“which does not suffer from Gödel's incompleteness results, [so] several sound and complete theorem provers have been developed”). LogiKEy's methodology (Sect. 7) lists the SSE-validation steps in order: *Consistency* of the SSE (model finders), *derive original axioms/rules from the semantics* with ATPs, **Faithfulness** (explicit pen-and-paper soundness and completeness proofs; e.g., its Thm. 4 for system E), **Implications** (do expected non-theorems still have countermodels? e.g., countermodels to propositional and first-order Chisholm variants in higher-order DDL combined with Kaplan's LD), and **Benchmarks** — because pen-and-paper proofs “provide no guarantee that an implementation is free of bugs.”

**Reasoning tasks LogiKEy distinguishes** (Sect. 5.1): compliance checking, non-compliance analysis, entailment checking, non-entailment analysis, consistency checking, inconsistency analysis (minimal conflicting norms). Consistency, non-compliance and non-entailment analyses are served by *model finders*; the others by theorem provers. Our Kant tasks map as: “premise necessary?” = non-entailment analysis; “minimal assumption set” = inconsistency/core analysis.

**CTD case study (verified).** The same paper's Sect. 6.1 shows that encoding Chisholm's scenario in an SDL-based SSE gives a knowledge base whose inconsistency is found by theorem provers and Nitpick reports no model; re-encoding in the dyadic logic E gives a consistent KB (“Nitpick tells us the knowledge base has a model”). That is the template for demonstrating our SDL → DDL swap.

**A larger precedent: Gewirth's Principle of Generic Consistency (PGC)** (LogiKEy Sect. 6.2): a full ethical *argument* (not just a logic) mechanized in a combination of higher-order DDL with Kaplan's logic of demonstratives, “to enable the latter work an extended contrary-to-duty compliant higher-order deontic logic has been provided.” This is the closest prior art to our milestone; its design choices (agent-indexed operators, higher-order quantification over properties, context-dependent “I”) are worth studying before inventing our own.

### 8. Model finding and countermodels

**Nitpick** (verified, Blanchette–Nipkow extended abstract). Counterexample generator for Isabelle/HOL built on Kodkod: it searches for a finite model of `A ∧ ¬P` (`A` = relevant axioms, `P` = putative theorem), *systematically enumerating* the domain cardinality of each type variable, so a finite counterexample is found if one exists (memory permitting). Encoding details: functions as constrained relations; predicates/functions into a 2-element range as sets; higher-order quantifiers skolemized or replaced by k-element vectors; λ as comprehension; **infinite types approximated by a finite prefix plus an undefined value, producing a three-valued logic and “potential counterexamples”** (spurious possibilities must be confirmed); inductive datatypes via an Alloy idiom (each constructor its own cardinality), inductive predicates by bounded unrolling (so the value is typically True or ⊥, rarely False). Predecessor Refute searched finite models via SAT; its three-valued logic was unsound for infinite types.

**Kodkod** (Torlak & Jackson, TACAS 2007): SAT-based relational (first-order with transitive closure) model finder using *lower/upper bounds* for partial solutions and symmetry breaking; it is the engine under Alloy and Nitpick. **Alloy 6** (alloytools.org) added a temporal time horizon (bounded transitions). **Mace4** (McCune): for a given domain size, constructs all ground instances of the first-order clauses with equality and hands them to a SAT-style search. A comparison table in Day & Vakili's finite-model-finding paper lists Fortress (SMT), Kodkod (SAT, relational), Paradox (SAT), Mace4 (SEM) and Reynolds' SMT-based finder, differing in typed sorts, functions, and relational operators `[table partially seen via search snippet]`.

**Nunchaku** (OCaml, BSD, Inria; a “spiritual successor to Nitpick”): front-ends for Isabelle, Coq, etc.; pipeline of transformations from HOL (with datatypes, inductive predicates, higher-order) to first-order backends, then finite model finders (the listing cites a pipeline and higher-order-translation documents). It is the design to emulate for a *language-independent* intermediate representation.

**Rust-accessible SAT/SMT** (retrieved):

| Crate | What it is | Notes relevant to us |
|---|---|---|
| `varisat` (jix) | Pure-Rust CDCL SAT solver, library + CLI; Apache-2.0/MIT; 0.2.x; DIMACS and **DRAT/LRAT/own proof formats**, plus a separate `varisat-checker` and `varisat-lrat` crates in the repo | incremental solving documented in its manual (`lib/incremental.md`); the repo lists 290 stars, 25 open issues; **maintenance status/date of last release not verified** |
| `splr` 0.19.0 | Pure-Rust CDCL inspired by Glucose 4.1 and Kissat; LRB/VMTF, vivification, trail saving, rephasing | DRAT certificate output (`--certify`) verified by `drat-trim`; **no incremental mode as of 0.18.0** (author says it is not part of the development direction); benchmarks show many SAT Competition 2025 instances timing out |
| `cadical` (mmaroti/cadical-rs) | Rust binding + vendored C++ source of **CaDiCaL 1.9.5**, statically linked at build; MIT; IPASIR-style safe API (`add_clause`, `solve`, `value`) | needs a C++ toolchain at build; incremental; best raw performance; CaDiCaL won SAT Race 2019 (per the README) |
| `z3` crate (prove-rs/z3.rs) | High-level (`z3`), raw (`z3-sys`), and vendored-source (`z3-src`) bindings; 548 stars; min Z3 4.13.3 from crate v0.21; model, optimize, tactics, datatype, set, sequence APIs | heavy dependency (build time or system Z3); gives SMT-LIB-level modeling, quantifier elimination, MaxSMT (`optimize`) |

`[INFERENCE]` Because our target problems are *small finite structures with many named assumptions*, performance headroom matters less than (a) incremental solving with assumptions, (b) unsat cores, (c) proof logging, and (d) a trusted-base story. That favours a thin `SatBackend` trait over `cadical` (default), `varisat` (pure-Rust fallback, proof checking), with `z3` as an optional back end for theories (integers, bit-vectors) and MaxSMT.

### 9. Representing maxims, actions, ends, agents, universalization

**Kant's text** (from memory unless noted; all `[unverified]` as page cites, standard Akademie volume 4): FUL “act only on that maxim through which you can at the same time will that it become a universal law” (4:421); FLN “act as if the maxim of your action were to become through your will a universal law of nature” (4:421); the four examples — suicide from self-love, false promise (perfect duties, contradiction in conception), neglect of talents and non-beneficence (imperfect duties, contradiction in will) — are at 4:421–423, with the conception/will distinction at 4:424; hypothetical imperatives and the analytic principle “whoever wills the end wills the means” at 4:417; Formula of Humanity at 4:429; Autonomy at 4:431–432; Kingdom of Ends at 4:433; the argument from freedom in Groundwork III at roughly 4:446–448. OiC is attributed (by van Berkel & Lyon, verified) to Kant, A548/B576 (*Critique of Pure Reason*).

**Published formal precedent.** Lindner & Bentzen, “A Formalization of Kant's Second Formulation of the Categorical Imperative” (arXiv 1801.03160; verified abstract): *Kantian causal agency models* represent moral patients, actions, goals and causal influence; they formalize several readings of the Formula of Humanity corresponding to strict/wide duties to self and others; they note a case in Kant's examples the machinery cannot handle satisfactorily. Powers' “Prospects for a Kantian machine” (IEEE Intelligent Systems 2006) and Lindner et al.'s “Automated Kantian Ethics: A Faithful Implementation” (KI 2022) were confirmed to exist by search but not read (ACM returned 403).

**Proposed formal vocabulary** `[INFERENCE]`:

- `Agent`, `RationalAgent ⊆ Agent`, `Act` (act-types), `Circ` (circumstance-types), `End` (purposes), `World`.
- `Maxim := (circ : Circ, act : Act, end : End)`, read “in circumstances C I will do A in order to E”. (Kantian literature also speaks of maxims including the agent's description; keep it an optional field.)
- `adopts : Agent → Maxim → World → Prop`; `performs : Agent → Act → World → Prop`; `achieves : Agent → End → World → Prop`.
- `universalize M := λw. ∀a:RationalAgent. adopts a M w` (or, for FLN, `holds_as_law_of_nature M`).
- `Nat ⊆ World`: worlds satisfying an explicit theory `T_N` of “nature” (including the teleological, purposive structure Kant intends for FLN). FLN = reasoning in `Nat`.
- **Contradiction in conception**: `CC(M) := ¬∃w∈Nat. universalize M w ∧ achievable(M)(w)` — universalization makes the maxim's own means–end link impossible.
- **Contradiction in will**: `CW(M) := ∃E∈NecEnds. W_a (universalize M) → W_a (¬ achievable_end E)` for a rational will `W_a` and the set of necessary ends (Kant: one's own happiness; imperfect duties); plus consistency (KD) of `W_a`.
- `FUL(M) := ¬CC(M) ∧ ¬CW(M)` and `permissible M := FUL M`; `forbidden M := CC M ∨ CW M` (to be tested against 4:424's strict/wide distinction).

**Key modelling decisions to expose as options, not hide:** (i) act-type individuation (the notorious “relevant description” problem — different descriptions of the same act give different universalization results); (ii) whether the circumstances in the maxim are universalized along with the act; (iii) whether FLN's “nature” is a set of worlds or a *theory* closed under a teleological law; (iv) the status of necessary ends (axiom of the will vs. derived from rationality); (v) Humanity: `uses_merely_as_means a b M w` per Lindner & Bentzen's causal reading versus consent-based readings `[INFERENCE]`.

### 10. Ability and freedom (Groundwork III)

For the argument from freedom (“a being that cannot act otherwise than under the idea of freedom is, practically, free”, 4:448 `[unverified]`), the natural formal substrate is the **atemporal fragment of STIT**: a single moment, histories, per-agent choice partitions, independence of agents. In this fragment `[i]` is an S5 operator, `□` an S5 operator, and “free” can be defined as having at least two choice cells (`¬□[i]φ ∧ ◇...`), and OiA/OiR are the candidate bridging principles. The claim that this fragment is exactly “S5 per agent plus independence” is from my recollection of the atemporal STIT literature `[unverified]`; confirm before use. The temporal tree is probably not needed for Groundwork II–III and can be added later if Kant's “future-directed” maxims require it.

## Recommendations

**Ordered by priority.**

1. **Kernel-level and library layering (do first).**
   - Kernel: simply-typed λ-calculus with `o` and a user-extensible base-type mechanism, definitional extension only; Henkin-style semantics assumed in docs. Polymorphism at least in constants (needed for the one-definition polymorphic quantifier trick).
   - Library `Worlds`: type `w`, `Prop := w → o`, lifted `¬ ∧ ∨ → ↔ ⊤ ⊥`, lifted `∀ ∃` at any type (possibilist), global validity `valid φ := ∀w. φ w`, and local validity at a designated actual world. Optional `exists_at` for actualist variants.
   - Library `Modal`: `box R φ`, `dia R φ`, a *parameterized* `R : w → w → o`, frame-class predicates (`serial`, `reflexive`, `transitive`, `symmetric`, `euclidean`, `shift_reflexive`), and proved K, necessitation, and correspondence theorems; named logics K, KD, T, S4, S5 as *frame-class parameters*.
   - Tradeoff: shallow embedding gives automation and tiny TCB but cannot state theorems *about* the logic (“every S5 theorem is provable in S4+B”); add a small deep-embedded Hilbert system for K…S5 later *only* if the project wants the completeness meta-theorem inside the kernel.

2. **Make “assumption” a first-class language/kernel concept.** Frame conditions, bridge principles (e.g. OiA, hypothetical-imperative principle), the necessary-ends axiom, the nature theory `T_N` are all declared assumptions; theorems automatically record their dependency set. This is what goal (e) consumes, and it is more robust than an axiom list. Cost: needs hypotheses tracking in the LCF `thm` type (already standard) and a UX for naming.

3. **Deontic module, in this order:** (a) SDL = KD with the traditional scheme `O/P/F`; derived theorems RM, M, N, NC and *the paradoxes as machine-checked non-theorems/theorems* (Ross, Good Samaritan as theorems of SDL, demonstrating limits). (b) Interface typeclass-like record `DeonticLogic { ought, permitted, forbidden, laws… }` so Kant lemmas can be stated once and instantiated per logic. (c) Åqvist E, later Carmo–Jones DDL (note Kjos-Hanssen caveat) for CTD. (d) Input/output logic as syntactic closure operators for norm sets, with out₁–out₄.
   - Tradeoff: building SDL first risks encoding Kant with Ross-style weakening problems; mitigation is the interface in (b) and a test corpus of the paradoxes.

4. **Volition and agency modules.** `Will` as KD (rational willing is consistent, not factive). `Ability` first as the atemporal-STIT fragment (`[i]` S5 + `□` S5 + agent independence); ten OiC readings (from van Berkel & Lyon) as optional named bridge principles, with OiA as the default and OiR/OiV tested for necessity. Defer time/tree STIT, group agency, and PDL.

5. **Kant library, as definitions over (1)–(4):** `Maxim`, `universalize`, `Nat` with explicit theory, `CC`, `CW`, four example maxims, and the five formulas (FUL, FLN, FH, FA, FKE) as predicates on maxims (or on maxim-sets for Kingdom of Ends); then the bridge assumptions needed for equivalences as named assumptions, never inlined. The Groundwork II derivation of FUL from premises (rationality ⇒ willing the end ⇒ willing the means; categorical imperative has no content other than lawlikeness; the form of a maxim is its universalizability) becomes an explicit proof script with each premise a named assumption; only after that attempt the equivalences.

6. **Finite model finder (parallel track, start early).**
   - Architecture: HOL-over-finite-domains → relational/propositional translation (Kodkod-style: bounds, symmetry breaking, sorts for `w`, agents, maxims) → CNF → `SatBackend` trait. Enumerate cardinalities per sort. Output a finite structure.
   - **Certification**: implement a small trusted *evaluator* for HOL terms over finite structures; countermodels are re-checked by it, giving “this model refutes this entailment” as a certified object; unsat answers come with DRAT/LRAT via varisat/splr proofs when needed but are reported as *bounded non-existence* only.
   - Handling of non-finite types: take Nitpick's idea (finite prefix + `⊥`) only as a *flagged* “potential countermodel” mode; the default should be exact finite sorts declared by the user (our worlds/agents/maxims are naturally finite in examples).
   - Backends: default `cadical` (incremental, assumptions, cores), `varisat` fallback and proof checking, `z3` optional behind a feature flag. Re-verify varisat's activity before depending on it; avoid `splr` as the primary solver given no incremental mode.
   - Minimal assumption sets: selector literals + core minimization (e.g., deletion-based MUS); for “necessity of premise P” run the sat query `premises∖{P} ∧ ¬conclusion` and report the model as the *independence countermodel*.

7. **First-order and domain policy.** Default to possibilist constant-domain; provide `exists_at` for actualist variants; require the type of quantified variable to be explicit so higher-order variables over maxims/propositions are allowed (needed for “for all maxims M”). Document BF/CBF validity so users are not surprised.

8. **Test/benchmark suite from the start.** Port the faithful-embedding sanity checks LogiKEy recommends: (i) D, K, necessitation derivable; (ii) Ross/Good Samaritan provable in SDL; (iii) Chisholm unsatisfiable in the SDL encoding, satisfiable in E/DDL encoding (model found); (iv) OiC independence countermodels from van Berkel & Lyon's taxonomy.

## Open questions

- **Which deontic base for the FUL derivation?** SDL suffices if Groundwork II's premises are formulated as consistency conditions on willing; whether they need dyadic/conditional `O(·/·)` (hypothetical imperatives) or wide-scope I/O norms is undetermined. Wide vs narrow scope of the analytic principle at 4:417 is contested in the secondary literature `[unverified]`.
- **Is contradiction in conception really a modal-logical notion?** It may require a *causal/teleological* theory of nature (Lindner–Bentzen-style causal models) rather than Kripke accessibility. A mixed design (worlds + causal structure) might be needed; this is a major research risk.
- **Individuation of acts and maxims.** No agreed formal answer to the relevant-description problem; our formalization will pick one and the equivalences (goal c) may be sensitive to it.
- **Which OiC reading is Kant's?** van Berkel & Lyon flag it as open. The independence results (goal e) can at best show which readings the Groundwork III argument requires.
- **Faithfulness inside the kernel.** Whether the project wants an in-kernel completeness proof (canonical models) or just trusts published faithfulness theorems; the latter keeps scope small but adds an unchecked bridge for each imported logic.
- **DDL soundness of conditions.** Carmo–Jones' constraints were challenged (Kjos-Hanssen 2017); whether to prefer Åqvist E (fewer disputes?) is unresolved.
- **Maintenance risk of Rust SAT crates.** `varisat`'s release cadence and `cadical` binding maintenance (8 stars, 1 open issue per the repo page) need a decision on vendoring.
- **Defeasible layer interface.** How the deontic base interacts later with ASPIC+/Dung (e.g., representing prima facie obligations) is outside this report; SEP's “prima facie vs pro toto” discussion is the starting point.

## Sources

Retrieved and read (or substantially read):
- Benzmüller, Parent, van der Torre. *Designing Normative Theories for Ethical and Legal Reasoning: LogiKEy Framework, Methodology, and Tool Support*. https://arxiv.org/html/1903.10187v6 (journal: https://doi.org/10.1016/j.artint.2020.103348; abstract page https://arxiv.org/abs/1903.10187)
- Benzmüller, Farjami, Parent. *Faithful Semantical Embedding of a Dyadic Deontic Logic in HOL*. https://arxiv.org/html/1802.08454v2
- McNamara. *Deontic Logic*, Stanford Encyclopedia of Philosophy. https://plato.stanford.edu/entries/logic-deontic/ (notes: https://plato.stanford.edu/archives/fall2015/entries/logic-deontic/notes.html)
- Garson. *Modal Logic*, SEP. https://plato.stanford.edu/entries/logic-modal/
- Segerberg. *The Logic of Action*, SEP. https://plato.stanford.edu/entries/logic-action/
- Parent, van der Torre, Sun. *Input/output logic* (handout). https://xavierparent.github.io/pdf/teach/handia2/iologic.pdf
- van Berkel, Lyon. *The Varieties of Ought-implies-Can and Deontic STIT Logic*. https://ticamore.logic.at/publications/The%20Varieties%20of%20Ought-implies-Can%20and%20Deontic%20STIT%20Logic%20-%20Kees%20van%20Berkel,%20Tim%20Lyon.pdf
- Lindner, Bentzen. *A Formalization of Kant's Second Formulation of the Categorical Imperative*. https://arxiv.org/pdf/1801.03160
- Blanchette, Nipkow. *Nitpick* (extended abstract). https://www21.in.tum.de/~blanchet/tap2009-nitpick.pdf
- Nunchaku project page. http://nunchaku-inria.github.io/nunchaku/
- varisat repository. https://github.com/jix/varisat/
- splr 0.19.0 docs. https://docs.rs/crate/splr/latest
- cadical-rs repository. https://github.com/mmaroti/cadical-rs/
- z3.rs repository. https://github.com/prove-rs/z3.rs/

Confirmed to exist via search results but not read in full:
- Benzmüller, Paulson. *Quantified Multimodal Logics in Simple Type Theory*. https://arxiv.org/pdf/0905.2435 ; https://link.springer.com/article/10.1007/s11787-012-0052-y
- Benzmüller, Farjami, Parent. *Åqvist's Dyadic Deontic Logic E in HOL* (EasyChair preprint 554). https://easychair.org/publications/preprint/8Z4z ; *Implementation of Dyadic Deontic Logic E in Isabelle/HOL*. https://christoph-benzmueller.de/papers/R58.pdf ; *A Dyadic Deontic Logic in HOL*. https://www.mi.fu-berlin.de/inf/groups/ag-ki/publications/dyadic-deontic-logic/C71.pdf
- LogiKEy project. https://logikey.org/ ; https://github.com/cbenzmueller/LogiKEy ; dataset paper https://pmc.ncbi.nlm.nih.gov/articles/PMC7586073/
- Benzmüller, Parent. *First Experiments with a Flexible Infrastructure for Normative Reasoning*. https://arxiv.org/html/1804.02929v1 ; *Harnessing Higher-Order (Meta-)Logic to Represent and Reason with Complex Ethical Theories*. https://arxiv.org/html/1903.09818v2
- Makinson, van der Torre, *Input/Output Logics*. https://philpapers.org/rec/MAKIL-3 ; *Permission from an Input/Output Perspective*. https://philpapers.org/rec/MAKPFA-2 ; *Constraints for input-output logic*. https://icr.uni.lu/leonvandertorre/papers/jpl01.pdf ; *I/O Logic in HOL — First Steps*. https://doi.org/10.48550/arxiv.1803.09681
- Horty. *The deliberative stit*. https://doi.org/10.1007/bf01306968 ; PDF http://www.horty.umiacs.io/articles/1995-dstit-pub.pdf ; *Agency and obligation*. http://www.horty.umiacs.io/articles/1996-obligation-pub.pdf
- Torlak, Jackson. *Kodkod: A Relational Model Finder*. https://asa.iti.kit.edu/kodkod-modelfinder.pdf ; Nitpick full paper https://isabelle.in.tum.de/~nipkow/pubs/itp10.pdf
- McCune. *Mace4 Reference Manual*. https://ftp.mcs.anl.gov/pub/tech_reports/reports/TM-264.pdf ; Prover9/Mace4 manual https://prover9.org/manual-2026/mace4.html
- Alloy 6. https://alloytools.org/alloy6.html ; Practical Alloy, model finding. https://practicalalloy.github.io/chapters/structural-topics/topics/model-finding/index.html
- Day, Vakili et al., finite model finding with EUF (comparison table of Fortress, Kodkod, Paradox, Mace4, Reynolds). https://cs.uwaterloo.ca/~nday/pdf/refereed/2016-VaDa-fm.pdf
- Powers. *Prospects for a Kantian Machine*. https://doi.org/10.1109/mis.2006.77 ; *Automated Kantian Ethics: A Faithful Implementation* (KI 2022). https://dl.acm.org/doi/10.1007/978-3-031-15791-2_16 (fetch blocked, 403)
- `cadical` on crates.io. https://crates.io/crates/cadical

From memory / not retrieved `[unverified]`: Akademie page citations for the Groundwork (4:417, 4:421–424, 4:429, 4:431–433, 4:446–448); the Barcan–domain correspondences; Åqvist E's truth clauses; the exact axiomatization of atemporal STIT; varisat's release date and maintenance status; the Kjos-Hanssen result (cited only through LogiKEy's bibliography entry [60]).
