# Controlled Natural Languages and Readable Proof Languages: Design Input for a Deterministic, English-Like Surface Syntax

This report surveys the systems that already map English-like text deterministically (or nearly so) onto logic — ForTheL/SAD/Naproche/Naproche-ZF, Attempto Controlled English (ACE), Logical English, Catala, Diproche, Verbose Lean, Inform 7, Grammatical Framework (GF) — and the declarative proof languages that shaped them (Mizar, Isabelle/Isar). It extracts mechanisms (lexicon declarations, quantifier scope, anaphora, plurals, modality words, negation scope, ambiguity reporting), compares parser technologies available in Rust, covers round-tripping (formula → controlled English), collects usability and error-message lessons, and ends with a **draft** syntax sketch for our language with a Kant-flavoured example. The language is assumed to sit in front of a small LCF-style Rust kernel (FOL first, then modal and deontic); the CNL front end is therefore *untrusted*, but it determines which statement the kernel ends up checking, so its fidelity is a correctness concern of its own.

## Key takeaways for this project

1. **Make the CNL a front end over an explicit, ASCII-printable core syntax, and treat the CNL parser/elaborator as untrusted.** The kernel only ever sees formulas; the CNL is one *concrete syntax* of an abstract syntax (the GF architecture). The real trust risk is *misreading*, not unsoundness: a premise that parses to the wrong formula is checked faithfully. So every sentence must be echoed back as its elaborated formula and re-verbalized in canonical English (Naproche prints `[Translation]` lines; we should do it by default).
2. **Ambiguity policy: reject-and-explain, never guess.** ForTheL rejects units with several readings and tells the author to add parentheses; Naproche rejects an overloaded `0 = 0` with an "ambiguity error"; ACE removes ambiguous constructs and resolves the rest by a *small, published* list of interpretation rules. Our rule: the grammar plus lexicon must yield exactly one parse; zero parses → expected-token error; ≥2 parses → an ambiguity report that renders each reading in unambiguous bracketed English. Unknown words are errors, never guessed (Inform 7's "life support unit fits the egg" bug, ACE's optional word-guessing).
3. **Quantifier scope must follow one documented, left-to-right rule, with explicit forms for the rest.** ACE: a quantifier's scope starts at its textual position and runs to the end of the (coordinated) sentence; `Every customer inserts a card` is ∀∃ and `A card is inserted by every customer` is ∃∀. ForTheL differs (its `every subset of some set S is equal to S` elaborates to ∃S∀x). Document ours; require explicit `for every … ,` / `there is … such that` in axioms/premises/definitions so no formal premise relies on subtle scope.
4. **Modal words are scope-sensitive and must be prefix operators or have a fixed scope rule.** ACE puts `it is necessary/possible that` and `can` into the grammar and makes antecedents under modals, negation, `that`-clauses, universals and `if` inaccessible to later pronouns. We should adopt the same discipline: `it is obligatory/permitted/forbidden/necessary/possible that S` as the canonical forms; bare `must/may/can` are sugar with *textual-order* scope (`Every agent must pay` = ∀x O(pay x); `It is obligatory that every agent pays` = O ∀x). Ban bare `can`/`cannot` unless a lexicon entry says which modality; Kant's "cannot will" (¬◇will φ vs ◇will ¬φ) is precisely the ambiguity that would corrupt the contradiction-in-will test.
5. **No pronouns in the formal fragment; named variables and a strict "the N" rule.** Logical English has no pronouns at all; ACE resolves them by accessibility/recency/specificity and, if a definite NP cannot be resolved, *silently introduces a new object* plus a warning. We should do the opposite: `the maxim` is legal only if exactly one maxim variable is in scope, otherwise an error listing candidates.
6. **Plurals: distributive only; collectives need an explicit group noun.** ACE reads bare plurals collectively (`Two girls lift a table`), ForTheL ignores number, Naproche-ZF now enforces agreement. For Kant's *Kingdom of Ends* (a systematic union of rational beings) collective predicates will occur; make them explicit group terms (`the kingdom of S`) instead of overloading plural nouns.
7. **Vocabulary is declared, typed, and checked; patterns are the unit of lexicon.** ForTheL's `Signature.`/`Let … stand for` patterns, Mizar's vocabulary/`reserve`, Logical English's `*a person*` templates and Naproche-ZF's scan-then-parse pipeline show one design: declare a surface pattern with typed argument slots → get both a parse rule and a printing rule. We should have each pattern carry morphology (smart-paradigm defaults, explicit overrides), argument sorts, and a kernel symbol.
8. **Definitions generate proof obligations (Mizar `correctness`).** `the universalization of M` is only a term once existence/uniqueness is shown; Mizar leaves ill-defined applications unconstrained, ForTheL silently allows `the`. We want a conservative-extension check at declaration time, which is also what makes the later "minimal assumption sets / countermodels" work meaningful.
9. **Proof language: Mizar/Isar skeleton semantics with CNL surface; `by` must name something the kernel can replay.** Take `assume / let(fix) / consider(obtain) / take / per cases / thus` plus the explicit "thesis" tracking from Mizar; avoid Isar's implicit-free approach where possible. Naproche/Diproche give `by` a *restricting* role (only cited facts reach the prover). Under an LCF kernel the justification must be a rule/lemma name or a bounded automation that emits a kernel proof; do not accept ATP "yes" answers as proofs.
10. **Round-trip by construction:** write each English rule once as a bidirectional template (parse production + linearization), generate the Earley grammar and the printer from the same table, and test `parse(print(φ)) = φ` on random formulas. Informath's observation is that informalization (formal → text) is a total function while formalization is partial; use that: the printer must be total (falls back to explicit `for every x, …` English), the parser partial.
11. **Parser stack: hand-written tokenizer + hand-written block/skeleton parser (fixed keywords) + a small Earley chart parser for sentences whose grammar is generated from the lexicon.** PEG/combinator parsers resolve choice by ordered commitment, so they cannot *report* ambiguity; Naproche's monadic-combinator parser had exponential cases and mis-located errors, which motivated Naproche-ZF's Earley rewrite (cubic worst case, quadratic if unambiguous). Sentence lengths are tiny; choose for error quality and ambiguity detection, not throughput.
12. **Keep the language small and its spec short.** Diproche's authors report that growing the CNL does not make it feel more natural — each new construct raises expectations for neighbours — and Kuhn's PENS scheme explicitly trades precision/expressiveness/naturalness/simplicity. Aim for a language describable in ≲10 pages (PENS S⁴/S³ boundary), natural *sentences* (N⁴) inside a structured document, not free prose.

## Findings

### 1. Taxonomy: where we want to sit (Kuhn's PENS)

Kuhn's survey of 100 English-based CNLs defines a CNL as a constructed language based on exactly one natural language, more restrictive in lexicon/syntax/semantics, preserving most natural properties. He classifies languages on four 1–5 axes: **P**recision (P⁴ = deterministically parsed to a formal representation, possibly with parameters left open; P⁵ = fixed semantics, fully specified), **E**xpressiveness (E³ = FOL-level: universals, n-ary relations, general rules, negation; E⁴ adds second-order quantification over concepts/relations), **N**aturalness (N⁴ = valid natural sentences, but a whole text "seems clumsy and repetitive"; N⁵ = natural flow over complete texts) and **S**implicity (S⁴ = exact description fits in 1–10 pages; S³ = more than 10). Our natural target: **P⁵ E³–E⁴ N⁴ S³/S⁴** — the sentence semantics is fully fixed by the kernel (P⁵), FOL plus modal/deontic operators and quantification over maxims-as-properties (E³/E⁴), natural single sentences, and a spec short enough to implement completely. Kuhn's example of the minimum syllogistic CNL (four patterns: `Every A is a B.`, `Some A is a B.`, `No A is a B.`, `Some A is not a B.`; P⁵E¹N⁴S⁵) is a useful sanity anchor: a very small, perfectly natural, exactly-specified core exists; the design question is how far to grow it.

### 2. Naproche / SAD / ForTheL

**Lineage.** SAD (System for Automated Deduction, Paskevich's PhD thesis 2007, continuing the Evidence Algorithm project begun by Glushkov in the 1970s) introduced ForTheL ("Formal Theory Language"); Naproche (Bonn) has two phases: Cramer's 2003–2013 system (DRT-based, "Ackermann-like function theory", weaker automation) and Naproche-SAD (2015–), a direct continuation of SAD with Isabelle/PIDE integration, a LaTeX dialect, and Kelley–Morse class theory as foundation (EuroProofNet CNL white paper). Naproche-ZF (De Lon, 2024) is a reimplementation targeting scaling beyond chapter-sized texts.

**Unit structure of ForTheL (Paskevich, 2007).** Four kinds of units: *notions* (class nouns with attributes: `cyclic group G`, `natural numbers q,r such that …`), *terms* (definite: `the complement of S`, symbolic `X * Y`; or quantified notions `every/each/all/any/some/no <notion>`), *predicates* (verbs/adjectives: `converges`, `divides N`) and *statements*. Attributes come as left adjectives (`prime`), right attributes (`that doesPredicate`, `such that <statement>`). Examples with their first-order images: `every bird is a feathery animal` ↦ ∀x (x∈Bird ⊃ (x∈Animal ∧ isFeathery x)); `no equation in G has a positive solution` ↦ ∀x((x∈Equation ∧ isIn(x,G)) ⊃ ¬∃y(y∈SolutionOf(x) ∧ isPositive y)). The thesis notes ForTheL deliberately keeps the *fine structure* of human text (nouns vs adjectives, definitions vs lemmas, proof schemes) rather than flattening everything to predicates, because that structure guides proof search. Its Formula-image section is a pipeline of explicit passes (desugaring, resolving quantified notions, unifying attributes, splitting compound predicates, eliminating "there exists", handling `has`/`is a` predicates, resolving synonyms, special statements) — a useful checklist for our elaborator.

**Dynamic lexicon.** "At each point of parsing, we work with a certain collection of primitives that reflects the signature of the text's portion read so far" (the *current vocabulary*). Base primitives are introduced by `Signature`/`Definition`/synonym declarations; a *pattern* is an alternation of tokens and argument variables (`subset of S`, `divides n`, `x <= y`, `Pow x`), producing six base groups: class nouns, definite nouns, adjectives/verbs, symbolic operators, symbolic relations, plus derived primitives (e.g. noun patterns with an `of` argument yield `has an element`). Token groups (`[cross/crosses]`, `[number/-s]`) equate inflections and must precede use. Articles, forms of "to be" and one-letter words are not allowed as tokens. Non-symbolic tokens are case-insensitive; symbolic tokens and variables are case-sensitive. Variables are single Latin letters, introduced by pretyping (`Let x,y,z denote natural numbers.`); an undeclared variable is a *parser* error (`free undeclared variables: u`). Free variables in a theorem are implicitly universally quantified over their declared type — convenient, but it silently closes formulas; we should echo the closure.

**Scope surprises.** ForTheL's elaboration of `every subset of some set S is equal to S` is `∃S (S∈Set ∧ ∀x (x∈SubsetOf(S) ⊃ x = S))` — the existential inside the noun phrase's `of` argument takes widest scope, unlike ACE's left-to-right rule. Takeaway: every CNL has its own scope rules, they differ, and they must be written down.

**Ambiguity.** "Like any natural language, ForTheL is not (and is not intended to be) free from ambiguity": in `some point of any straight line that crosses L lies on L` the relative clause may attach to the point or the line; "the parser has no way to choose … therefore, such units are rejected", with two escape hatches: rephrase (`every straight line that crosses L has a point that lies on L`) or add parentheses (`some point of (any straight line that crosses L) lies on L`). Symbols too: if `0` is declared both as a natural number and as a matrix, `0 = 0` gets "an ambiguity error" (Koepke's Naproche introduction). Naproche-ZF further strictifies: it drops the plain-text dialect, uses math-mode markup to separate "a" (variable) from "a" (determiner), and *requires number agreement* (older Naproche accepted `x,y is natural numbers` via `[synonym number/-s]`), because the looser grammar led to student formalizations whose meaning differed from what they intended.

**Statements and sections.** Connectives: `not` / `it is false that`, `and`, `or`, `if … then`, `iff` / `if and only if`. Assumption openers `let us | we can assume | presume | suppose [that]`/`let`; optional filler `then | hence | thus | therefore | consequently` *with no semantic content*; `we have` before symbolic statements. Top-level sections: Signature, Definition, Axiom, Theorem/Lemma/Corollary/Proposition with optional `Proof … qed`. Naproche-ZF proof steps: `Follows by <justification>` where justification ∈ {"set extensionality", "assumption", "definition", ⟨ref⟩}; `We have Φ`/`Thus Φ` (new claim becomes an assumption after being proved); `Assume Φ`, `Suppose not`, case distinctions; `Consider x,y,z ∼ X such that Φ` (obtain witnesses); `Fix x,y,z ∼ X such that Φ` (universal goals); `It suffices to show Φ`; calculational `align*` chains with a citation per step. An existential claim in a proof implicitly introduces a local constant like `Consider` (a modelled pragmatic phenomenon). Only explicitly cited theorems plus local assumptions and relevant definitions are given to the prover, which is both a speed and a readability device.

**Linking to ATPs.** Naproche parses the whole text into its internal first-order logic, then checks it sentence by sentence; each claim becomes a TPTP `fof(…, conjecture, …)` task with all preceding hypotheses; the system calls the ATP E (Naproche) or E/Vampire (Naproche-ZF; default 10 s per task, thread pool, optional caching of the successful prefix keyed on exact premises because "adding irrelevant premises can make ATP proofs fail"). It retries failing tasks after unfolding definitions (SAD heritage), which causes sudden checking-time explosions; Naproche-ZF removed this. Scale: Naproche-ZF's standard library is ~4600 lines checking in <10 s (Vampire, i7-13700K), >10× faster than Naproche on comparable texts; Naproche medium-size texts (~3000 lines) took ~30 min. **For us:** this ATP link is the thing we deliberately *don't* copy — the kernel must replay — but the "proof task per claim with explicit premise restriction" structure is the right interface for any future untrusted automation that proposes kernel proofs.

**Parsing technology in Naproche-ZF vs Naproche.** Naproche: monadic parser combinators (Hutton–Meijer) that "statefully modif[y] itself as it encounters definitions and translates to an internal formula representation on the fly", hard to extend, exponential-time cases, and mislocated errors ("unexpected '.'" because an unexpected word is silently taken as a new variable). Naproche-ZF: (1) a stateful tokenizer handling nested math/text modes; (2) a regex-applicative scanner extracting *all lexical items first*; (3) smart paradigms (from GF) to guess plurals so authors rarely give inflections; (4) a context-free grammar written in an embedded DSL and run with the Haskell `Earley` library (cubic worst case, quadratic if unambiguous); (5) translation to higher-order logic with Henkin semantics using generalized de Bruijn indices. Result: new rules are declarative, no left-recursion elimination, and the parser "can reliably offer a list of valid tokens at the location of the error".

### 3. Attempto Controlled English (ACE)

ACE is the best-documented *interpretation-rule* CNL. Its meta-principle (ACE in a Nutshell): constrain ambiguity by (i) excluding some ambiguous constructs and providing unambiguous alternatives; (ii) interpreting the remainder deterministically by a *small number of interpretation rules*; (iii) letting the user either accept the assigned reading or rephrase. Each ACE sentence "has only one meaning"; a paraphrase facility shows it. Key rules (ACE 6.0 Interpretation Rules):

- **Quantifier scope.** `a` is existential (`A cat is an animal` = there is a cat that is an animal). A local quantifier (`every`, `each`, `a`, `some`) opens its scope at its textual position and extends to the end of the sentence or, in coordinated sentences, the respective conjunct. *Global* quantifiers (`for every`, `there is a`) extend over the whole sentence, coordinated or not. `Every customer inserts a card` = each inserts some (possibly different) card; `A card is inserted by every customer` / `There is a card that every customer inserts` = one card for all. Universals and `if-then` are equivalent (`Every customer enters a card` ≡ `If there is a customer then the customer enters a card`).
- **Negation and subordination.** `does not`, `no`, `there is no`; sentence negation `It is false that …`; negation as failure `It is not provable that …`. *Predefined modal phrases*: `it is true/false that`, `it is (not) possible that`, `it is (not) necessary that`, `it is not provable that`; the scope of such a `that`-clause ends at the end of the simple sentence — to coordinate inside it the word `that` must be repeated: `{It is false that a man waits} and a dog barks.` vs `{It is false that a man waits and that a dog barks}.` Modal auxiliary `can`: `A trusted customer can insert a card`; propositional-attitude verbs (`believes that`) take sentence complements.
- **Coordination.** Binding order `and > or > ,and > ,or` (a comma before `and` reverses the standard precedence). Relative clauses modify the immediately preceding noun; to coordinate within a relative clause the relative pronoun must be repeated (`a card that is valid and that has a code`). PPs attach to the verb, not the noun. If an adverb could modify the preceding or following verb it modifies the preceding one. `if … then`: the `then` scope runs to the end of the coordination.
- **Plurals.** Collective by default (`A clerk enters two cards`: one act); distributive only with `each of` (`A clerk enters each of two cards`). `Of`-constructs: `the father of John` is *not* a function application but the relation `a father of John`.
- **Anaphora.** Proper names always accessible. Otherwise resolution by accessibility, recency, specificity, reflexivity. *Inaccessible*: antecedents under `at most`/`less than`, in negated sentences, with modal auxiliaries, in `that`-subordinated sentences, inside universals or `if-then` (except if-part → then-part), and in earlier disjuncts. Non-reflexive pronouns resolve to the most recent accessible agreeing NP that is not subject/object of the same sentence (`*John sees his wife.` must be `his own wife`). A definite NP is resolved to the most recent and *most specific* agreeing antecedent that *textually contains all its constituents*; unresolved definite NPs are reinterpreted as indefinite with a **warning**.
- **Lexicon.** A basic content-word lexicon ships with the parser (APE); users import their own (user words win); unknown words can be guessed or prefixed by class (`n:kitkat`, `p:Thomas`, `v:google`, `a:trusted`). Countable/mass overlaps are resolved by preferring countable; phrasal and prepositional verbs must be hyphenated (`waits-on`, `looks-up`) to disambiguate verb categories.
- **Semantics target.** Sentences map to Discourse Representation Structures (DRS) and thence to FOL; accessibility is DRS-box accessibility. ACE texts are sequences of anaphorically interrelated declarative, interrogative and imperative sentences.

**Lessons for us:** (a) ACE's rules are a ready-made model for a *written* scope/anaphora policy; (b) its accessibility conditions are exactly the shape of constraints a modal/deontic layer imposes (a referent introduced inside `it is permitted that …` must not be visible outside); (c) its leniency (guess unknown words, reinterpret unresolved definites) is the part to reject for a kernel-adjacent language.

### 4. Logical English (Kowalski) and Catala: law-oriented CNLs

**Logical English (LE).** A controlled English that is syntactic sugar for logic programs (Prolog, LPS, ASP/s(CASP)); inspired by the language of law ("a programming language executed by humans"). Design choices relevant to us (LPOP 2020 paper): *no pronouns* ("to reduce ambiguity"); *all nouns and verbs singular* (so no `all`/`some` plurals); variables are common nouns with articles (`a` first occurrence, `the` later, `another`/`the other`/ordinals for further variables of the same type) or optional named variables (`P1`, `C1`); implicit quantification (in a range-restricted clause all variables are universal; an unrestricted variable in the head is existential and scopes wider — `An event of a person acquiring citizenship … occurs on a day if …` skolemized); embedded sentences as arguments (`a confirmation of the transaction states that the transaction is governed by IsdaAgreement`, translated both as a predicate and, for meta-level mention, a function symbol). The roadmap lists "common nouns as types", better error pinpointing, named rules for priority/exception, `show types`, and *templates*: "Any combination of words between the asterisks identifies a type" (e.g. `*a person*`), so a declared template carries sort information for its slots. Pitfall: implicit quantification and range-restriction readings are a trap for a proof language (an unsound-looking edit is just a changed scope).

**Catala.** Not a CNL, but a literate DSL for statutes with formal semantics (prioritized default logic, POPL/ICFP-line work cited in its book). Source is Markdown-like law text with embedded code blocks; articles are headings; a rule is a `definition x under condition … consequence equals …`; exceptions are first-class: `exception definition …`, `label article_2`, `label article_3 exception article_2`. If two valid definitions are not ordered the *run-time error shows both source spans with their articles* ("conflict between multiple valid consequences for assigning the same variable"), and the book states that "prioritizing exceptions is a legal act of interpretation" — the error is an invitation to ask the domain expert. **For us:** (i) the literate "source text + formalization side by side, cited by article" model is exactly what Kant citations (`Groundwork 4:421`) need; (ii) when we reach the defeasible/ASPIC+ layer, explicit labelled rules with `exception to <label>` plus span-quoting conflict errors is a proven usability pattern.

### 5. Diproche and Verbose Lean: CNLs for teaching

**Diproche** ("Didactic Proof Checking", Flensburg) reads a controlled German; it is a Naproche descendant with an ATP deliberately limited to elementary steps appropriate to each exercise. It gives feedback on unknown words, ill-formed formulas, unprocessable sentences, type errors (undeclared variables or ill-sorted use), non-verifiable steps, known mistake patterns (e.g. concluding ¬B from A→B and ¬A) and partial goals; counterexamples for propositional logic and Boolean set theory. First-year course (228 students, 184 attempts on 14 number-theory exercises): 57% accepted, 16% "minor mistakes" — the commonest being **forgetting to state the proof goal as the final sentence**. Student questionnaire: 63% said typing Diproche is not easy; only 19% could locate an error from the message and 33% could fix text with it; 67% of complaints concerned error messages; 28% found it too meticulous about typos/punctuation; 88% felt encouraged by a success message vs 41% discouraged by an error. The authors' footnote on CNL growth: "a larger language does not necessarily yield an improved 'naturalness' … adding a new (kind of) expression often leads to the natural expectation that several other expressions should also be available … the distinction between processable and nonprocessable expressions becomes less intuitive." It also used makeshift ASCII symbols (`ε`, `~`, `&`, `v`) that confused beginners — keep symbols standard where they appear.

**Verbose Lean 4** (Massot) provides a French/English CNL *as Lean tactics* on a shared back end. Its stated goal is "not to make Lean code easier to write, the goal is to make Lean code easier to transfer to a traditional paper proof." Document shape: `Exercise "…" Given: (…) Assume: (…) Conclusion: … Proof: … QED`. Steps: `Let's prove that …`, `Fix ε > 0`, `Assume hyp : …`, `By hf applied to ε using that ε > 0 we get δ such that (δ_pos : δ > 0) and …`, `Since A and B we conclude that C`, `Let's prove that N works`, `By Hf applied to u n it suffices to prove …`, `Fact fact₁ : … from hN₁ applied to n using hn₁`, `Calc a = b from h / _ = c by computation`, `Let's first prove that … / Let's now prove that …`. A `By … we get …` *forward* step names the lemma, its instantiation and the new hypotheses; `Since …` steps do not need labels (the prover finds the instantiation). Lessons: (1) proof steps in CNL are *verb phrases with fixed slots*, easily parsed; (2) labels are optional; (3) every step is replayed by Lean's kernel — the same trust story we want (parser untrusted, kernel trusted). Waterproof (TU/e) is another Coq/Lean-based teaching CNL; I did not retrieve its primary documentation `[unverified]`.

### 6. Declarative proof languages: Mizar and Isar

**Mizar** (Trybulec, since ≈1973; Wiedijk's overview). Quasi-natural but *not* a sublanguage of English. A proof is a list of steps `label: statement by labels;` where `by` gives a justification checked by a fast, deliberately weak automation ("not full first-order provability… approximately only one premise's universal quantifiers instantiated; good at type reasoning, equalities, existential deductions" — Rudnicki's *obvious inferences*); otherwise `proof … end` follows the statement. `then` prefixes a step to use the preceding step; **skeleton steps** relate to the current *thesis*: `assume` (→ implication intro), `let x be T` (∀-intro), `consider x being T such that … by …` (∃-elim), `take e` (∃-intro), `per cases … suppose …` (∨-elim), `thus` (discharges part of the thesis), and `hence` = `then thus`; `thesis` names what is left (`hence thesis` occurs 36,885 times in the library). Equational chains `.=`; schemes via `from`. Definitions: `definition let x,y; assume A1: …; func x-y -> Real equals …; correctness;` — definitions carry **existence/uniqueness/coherence proof obligations**, and `reserve x,y for Real;` pretypes variables. Lexical syntax is not fixed: each article has an `environ` and a vocabulary file giving each symbol a lexical category (functor, predicate, mode, attribute, brackets…) and a priority; notation, constructors and vocabulary are separate imports. Semantics quirk: applying a partial functor outside its preconditions is allowed (1/0 is an unknown real), which makes the axiom of choice provable from the way first-order logic is implemented — a warning about leaving term-definedness implicit.

**Isar** (Wenzel; "The Isar Proof Language after Two Decades"). Philosophy: "human-readable and machine-checkable proofs by simple interpretation process"; "proof documents, not scripts"; proof *methods*, not tactics. Core: `fix x`, `assume A`, `show B`, `have`, chaining `then/from/with/using`, `obtain x where …`, `consider … | …`, calculational `also/finally/moreover/ultimately`, structured statements `have B if A for x`, `sorry`. Wenzel notes `hence`/`thus` are Mizar legacy ("slightly odd English") and "legacy since 2000" in Isar, and that *implicit thesis reduction does not exist in Isar* — goal refinement is explicit via `show`. `assume` means different things in Mizar and Isar; `have`, `obtain`, `sorry` have been reused by Lean. **For us:** reuse the *shapes*, not the words; where an English word carries two meanings across systems (`assume`, `hence`), define ours once and publish it.

### 7. Inform 7: natural-language programming as a design experiment

Nelson's paper states four guidelines: (1) "A casual reader should easily be able to guess what a sentence does, and that guess should be correct"; (2) economical but intelligible; (3) "If in doubt as to syntax, imitate books or newspapers"; (4) "Contextual knowledge is best supplied by the author, rather than being built in." Kinds and relations are declared in prose (`A weight is a kind of value.`, `Definition: Something is invisible if the player cannot see it.`); structure comes from headings (parts/chapters/sections) and tables; source has few lexical categories (quoted text, unquoted text, `[comments]`). Pitfalls reported by the author: `is` compiles to `=`, `==`, a pattern match or implication depending on context; `of` is used in about ten grammatically different ways; *guessing* produced a bug — `The life support unit fits the egg.` was parsed with verb "support", inventing items "life" and "unit fits the egg"; past-tense conditions over variables have point-of-event vs point-of-reference ambiguities. Error handling: Inform's *Problems* are not line-number errors but multi-line prose that quotes the source, explains likely cause, "typically gives examples of correct and incorrect usage", and may differ for the same underlying error depending on its guess at how it arose; Nelson contrasts gcc's "parse error at end of input" which "describe[s] an accident in terms of the evidence, not the proximate cause".

### 8. Grammatical Framework (GF)

GF separates **abstract syntax** (semantic trees, optionally with dependent types, variable binding via higher-order abstract syntax, and semantic definitions) from **concrete syntaxes** per language (linearization with parameters/agreement, inflection tables, smart paradigms); one grammar gives parsing, generation and translation ("reversibility"), plus a Resource Grammar Library for ~morphology/syntax of many natural languages. EuroProofNet's white paper reports: *GFLean* (parse a simplified ForTheL-like CNL into ASTs and linearize Lean expressions) formalised 42 of 62 undergraduate statements with minor rephrasing; failures were mostly coverage; and its **static grammars make it hard to add user-defined notions dynamically** — the key mismatch with a proof language whose vocabulary grows with definitions. *Informath* builds on GF with Dedukti as interlingua for informalization; it claims one line of GF can replace hundreds of CFG rules, that each additional phrasing for a formula can be accompanied by a semantic rule proving it a conservative extension, and that informalization can be a *total* function (formal → text) while formalization is necessarily partial. **For us:** adopt the architecture (single abstract syntax; verbalization and parsing derived from one rule table), not the dependency (a Haskell system, static grammars).

### 9. Mechanisms: quick comparison

| Mechanism | ForTheL / Naproche | ACE | Logical English | Verbose Lean / Diproche | Our draft |
|---|---|---|---|---|---|
| Vocabulary | `Signature`/`Definition` patterns, dynamic; `[synonym …]` | lexicon + `n:`/`v:` prefixes; guessing allowed | templates `*a person*`; singular only | Lean/Diproche fixed + exercise-specific | declared patterns with sorts + smart morphology; unknown word = error |
| Ambiguity | reject; parenthesize | avoid + fixed interpretation rules + paraphrase | avoid (no pronouns) | fixed phrases | one parse or error; list readings |
| Scope | ∃-in-argument widest (ForTheL) | textual order, local vs global | implicit ∀/∃ by range | explicit logic in Lean terms | textual order; explicit forms required in axioms |
| Anaphora | names; `the` | accessibility/recency/specificity | none | hypothesis labels | named variables; unique-`the` or error |
| Plurals | ignored (Naproche) → agreement (ZF) | collective default; `each of` | singular only | n/a | distributive only; explicit groups |
| Modality | none native | `can`, `it is necessary/possible that` | via LPS/ASP extensions | n/a | prefix `it is obligatory/permitted/…`; scoped sugar |
| Proof steps | assume/let/consider/fix/thus | none (text, not proofs) | none | `Fix`, `Assume`, `By…we get`, `Since…` | Mizar/Isar skeleton with CNL verbs |
| Back end | ATPs (E, Vampire) | DRS → FOL / reasoners | Prolog / LPS / s(CASP) | Lean kernel | LCF kernel replay |

### 10. Parser technology for a Rust implementation

Requirements: (R1) dynamic vocabulary introduced mid-file; (R2) *report* ambiguity with all readings; (R3) high-quality, located errors with expected-token lists; (R4) multiple errors per run, error recovery at sentence boundaries; (R5) small deterministic grammar whose rules double as the printer; (R6) Rust-native, no runtime codegen step that breaks a dynamic grammar.

- **Hand-written recursive descent (+ Pratt for symbolic terms).** Best error messages and trivial control over recovery; ideal for the *document skeleton* (keyword-led paragraphs: `Vocabulary.`, `Definition.`, `Premise …`, `Proof.`, proof steps), where the grammar is fixed and LL(1)-ish. Poor for the sentence level once users add patterns: you re-implement chart-like backtracking by hand, and ambiguity silently becomes "first match wins".
- **PEG / parser combinators (pest, chumsky, winnow, nom).** Ordered choice commits to the first success, so a PEG *cannot report* that a second reading exists `[inference from the PEG definition]`; ForTheL/Naproche's experience (monadic combinators → exponential cases, mislocated errors) supports avoiding them for the sentence level. They are attractive for the tokenizer and for the symbolic-math sub-language. Chumsky's documentation (retrieved) lists: expressive combinators, zero-copy parsing, error recovery strategies producing multiple errors and partial ASTs, pattern *labelling* for user-friendly "expected …" messages, Pratt parsing, context-sensitive combinators, left-recursion detection in debug mode, `ariadne` for diagnostics rendering, and integration examples with `logos` (tokenizer). Its self-reported JSON benchmark ranks it among the fastest, but performance is irrelevant here. pest's generated parsers depend on a build-time grammar file, which conflicts with R1/R6 for the sentence level `[inference]`.
- **LR(1) generators (LALRPOP).** Reject grammar conflicts at generation time — useful as a *design check* for the static core — but cannot absorb vocabulary added at run time and give poorer natural-language-style errors `[inference]`.
- **Earley / chart parsing.** Handles all CFGs including ambiguous and left-recursive ones, O(n³) worst case, O(n²) if unambiguous (the Naproche-ZF paper's numbers for the Haskell `Earley` library), returns *all* parses (a forest) — exactly what R2 needs; grammar can be assembled at run time from the lexicon (R1), and error position = furthest column reached, expected tokens = predicted terminals there (R3). In Rust, the `earlgrey` crate (README retrieved) is an Earley parser "for context-free grammars. Handles ambiguous grammars, extracts all parse trees, and supports EBNF-style grammar definitions", with `ParserBuilder` binding grammar rules to AST actions; version 0.4.1 is listed on docs.rs and the README shows 0.5. Its maturity and maintenance are unknown to me — evaluate or write our own (a basic Earley recognizer with an SPPF/ambiguity-aware tree extractor is a few hundred lines; the tokens are words, sentences are <50 tokens) `[inference]`. I did not retrieve documentation for any Rust GLR crate and make no claim about one `[unverified]`.
- **Recommendation: hybrid.** Tokenizer (hand-written or `logos` `[unverified beyond chumsky's example mention]`) → hand-written block parser for the skeleton, with sentence *spans* handed to → Earley sentence parser whose productions are `core grammar ∪ lexicon-derived rules`; lexicon extracted by a first scan of `Vocabulary`/`Definition` paragraphs (Naproche-ZF phase split). Per-sentence parse results cached so editing is incremental. Elaboration (parse tree → formula, with ACE-style discourse context for anaphora, scope, accessibility) is a separate, deterministic pass.

### 11. Round-tripping (formula → controlled English)

- **Total printer, partial parser.** Every kernel formula must be verbalizable. Use idiomatic patterns when a vocabulary template matches (`A adopts M` etc.), else a guaranteed fallback in explicit core English (`for every agent A, if …`). Informath's claim that informalization is a total function is the design principle.
- **One table.** Each pattern is declared once as a *template* (`"{A:agent} adopts {M:maxim}"`, category, argument sorts, kernel symbol, morphology); the parser's productions and the printer both derive from it (GF's abstract/concrete split in miniature). Variants accepted on input (`iff` / `if and only if`; `not` / `it is false that`; `then/hence/thus/therefore`) normalize to one canonical output; the printer never emits the fillers.
- **Bracketing and scope must be reproduced.** The printer needs the same precedence table as the parser (ACE: `and > or > ,and > ,or`; `that` repeated to extend scope) and must choose quantifier-order surface forms (`Every X Vs a Y` vs `There is a Y that every X Vs`). Variable naming: avoid LE's `another`/`the other`; always print named variables when more than one of a sort is in scope.
- **Where it is used:** (i) elaboration echo (every claim and premise is displayed as formula + canonical English; mismatch with the author's intent = misreading); (ii) ambiguity report (each reading verbalized unambiguously, like ForTheL's parenthesized rewrite); (iii) kernel proof → readable proof (Coscoy-style informalization, cited by the white paper as a long-standing line; the white paper also notes mechanically produced texts easily become "hopeless to read, and … boring and mechanical" for large proofs, so print *our* high-level proofs, not kernel traces); (iv) documentation/Kant tables.
- **Testing.** Property: for randomly generated well-sorted formulas φ, `parse(print(φ)) = φ` up to α-equivalence; golden tests of paired ambiguous sentences; fuzz the lexicon with homonyms.

### 12. Error messages and usability lessons

1. **Success feedback matters, failure feedback must be actionable.** Diproche: 88% encouraged by success; only 19% could locate errors from messages. Show the failing *sentence*, the *kind* (unknown word / ambiguity / sort error / kernel-rejected step / goal not reached), and a suggestion.
2. **Expected-token lists beat "unexpected token".** Naproche-ZF's Earley parser lists valid tokens at the error location; Naproche's combinators produce mislocated errors.
3. **Quote source, name the likely cause, give a correct example** (Inform 7 Problems); do not describe the compiler's internal state.
4. **Ambiguity errors show all readings** in unambiguous English (+ formula), and how to select one (parentheses, rephrasing, global quantifier form).
5. **Report conflicts at both sites** (Catala shows both conflicting definitions with spans and article labels).
6. **Make the goal explicit and check it.** Diproche's most frequent "almost correct" cause was a missing final goal statement; Mizar's explicit `thesis` and `hence thesis` solve this structurally.
7. **Do not guess unknown words**; do suggest near-miss vocabulary (edit distance) and offer to declare it.
8. **Typos/punctuation strictness annoys (28%)**; accept optional articles/commas where they cannot change meaning, but not where they affect scope (ACE comma, repeated `that`).
9. **Don't over-expand the language** (Diproche footnote); prefer a few documented alternatives over many.
10. **Do not rename familiar symbols** (Diproche's `ε`/`~`/`&`/`v` confused students); allow standard logical symbols alongside words.
11. **Labels optional, but stable and citable.** Verbose Lean allows unlabeled `Since …`; Mizar labels everything; for our provenance needs, *premises* get mandatory names and source citations, intermediate steps optional.
12. **Check parse/elaboration for the whole file even after a failure** (Naproche stops checking at the first failure, forcing manual splitting); our recovery at sentence boundaries should continue, marking dependents as unchecked.

## Recommendations

**P0 — decisions to make before any grammar work**

1. **Three layers.** L0: kernel terms/formulas (Rust types). L1: *core syntax* — explicit quantifiers, infix connectives, ASCII/Unicode, fully unambiguous, with a Pratt-parsed expression language and an exact printer (kernel-facing, also the target of CNL elaboration and the form shown in echoes). L2: CNL — a bidirectional layer over L1. Tradeoff: two syntaxes to maintain, but it gives a debugging view (cf. Naproche `[dump on]`), a place to specify the semantics exactly (L2 ↦ L1 rules, which *are* the interpretation rules), and an escape hatch for formulas CNL cannot express.
2. **Adopt "unique parse or error" with ACE-style published interpretation rules** (quantifier scope by textual order; modal scope by textual order; `and > or`, comma to override; relative clause attaches to nearest noun; PP to verb; `that` repeated to extend scope; negation scope by explicit `does not`/`it is false that`/`no`). Publish them as a one-page table; each rule gets a test. Tradeoff: less "natural" than permissive parsing, more predictable than ACE's leniency.
3. **Elaboration echo + round-trip as a first-class feature**: `check` prints, for every premise/claim, the formula and the canonical English; CI test of print/parse round trip.
4. **Typed vocabulary declarations** (kinds, adjectives, relation/verb patterns, function nouns, propositional-attitude operators) with explicit sorts per slot, smart plural/verb-form paradigms, overrides, and an *unknown-word = error* policy. Decide whether nouns elaborate to sorts (many-sorted kernel) or unary predicates with guards (ForTheL/Naproche-ZF); the CNL does not care, but the kernel and the existential-import semantics (`Every X is Y` with no X) do — coordinate with the kernel owner.

**P1 — implementation plan**

5. **Parser**: hand-written tokenizer + hand-written skeleton parser + Earley sentence parser with lexicon-derived grammar and ambiguity-forest extraction; evaluate `earlgrey` first (fast to prototype, EBNF, all trees), plan to replace by an in-house implementation if error reporting needs lower-level hooks. Use `ariadne`-style span diagnostics (chumsky's docs name Ariadne as its renderer; any equivalent works). Avoid PEG for sentences.
6. **Elaborator = DRS-lite**: a discourse context stack with boxes for negation, modality (each modal operator opens a box), universals/conditionals, disjunction; accessibility rules copied from ACE; named variables and `the N` with uniqueness check. It outputs L1 and a source map.
7. **Proof language** (see draft): sentence-level steps `Assume`, `Let`, `Then … by …`, `Consider … such that`, `Take`, `Cases`, `Suppose`, `Hence`/`Therefore` (= forward step on the previous fact; *no* thesis-discharging side-effect), `Thus` (= discharges the thesis, Mizar-style), `Contradiction`, a `thesis` keyword, and an explicit closing step `This proves the claim.` that the checker requires. Justifications: `by <premise/lemma name>…`, `by definition of <word>`, `by <rule-name>` (kernel rules: modus ponens, universal instantiation, …), `by simplification`/`by tableau` (bounded, kernel-producing automation); never `by <external prover>`.
8. **Source provenance as syntax**: `Premise P3 (source: Groundwork 4:421): "…" …` — a citation block with the quoted original text, the formalizing sentence, and a *fidelity tag* (`literal | interpretive | bridging-assumption`), so the minimal-assumption-set and countermodel work can report which assumptions are Kant's vs ours. Catala-style: heading structure mirrors the source text.
9. **Definitions with obligations**: `Definition … Existence. … Uniqueness. …` (Mizar `correctness`) for function nouns/`the`-terms; predicates defined by `if and only if` are conservative by construction (check no free variables on the right).

**P2 — later**

10. Plural/group terms, `each of`, and collective predicates for the Kingdom of Ends; units/numerals/dates not needed.
11. Defeasible layer syntax: labelled rules + `exception to <label>` (Catala) with conflict-reporting errors that quote both rules.
12. Optional literate mode (Naproche-ZF/Catala/Inform headings: prose outside formal blocks is commentary) and a formatter/pretty-printer that rewrites variant phrasings to canonical ones.
13. Localisation (French/German CNL, à la Verbose Lean/Diproche) only after the abstract-syntax/linearization split is stable.

## Open questions

- **Kernel representation of nouns**: sorts or guarded predicates? Interacts with empty-domain semantics, with Kant's "rational being" as a sort vs a predicate (are non-rational agents in the domain?), and with whether `every maxim that …` quantifies over a *sort of maxims* or over propositions-with-structure.
- **How are maxims and propositional attitudes represented**: reified sentences (`A wills that S` with S a quoted sentence-term), a modal operator indexed by agent, or structured terms (circumstance, action, end)? The CNL needs a quotation/`that`-nominalization form; LE's "meta-level mention vs object-level use" (predicate + function symbol) and ACE's `that`-subordination are the two precedents. Scope of quantifiers into attitude contexts (de re vs de dicto) must be fixed.
- **Modal auxiliaries**: ban bare `must/may/can` altogether (cleanest, less natural), or allow them with textual-order scope (more natural, a documented trap)? The deontic research agents' semantics (SDL, dyadic, agent-indexed) will determine the prefix-operator inventory.
- **Plural/collective semantics** for the Kingdom of Ends: first-order sets/groups vs plural quantification.
- **Scope policy** for noun-phrase-internal quantifiers (ForTheL widest-∃ vs ACE textual order): our choice has no precedent in the literature we found that is clearly better; user testing needed.
- **How much automation behind `by`** can be made kernel-checked without becoming slow, and how readable are bounded-automation steps (Mizar's "obvious inference" threshold is notoriously idiosyncratic).
- **Implicit universal closure of declared variables** (ForTheL/Mizar `reserve`): keep for convenience (with echo) or require explicit quantifiers in all theorem statements?
- **Case, punctuation, layout**: sentence-final periods vs newline termination; Diproche's strictness complaints argue for forgiveness exactly where meaning is unaffected.
- **Whether to adopt Earley dependencies or write our own** (maintenance, error-message hooks, SPPF extraction) — needs a short spike.
- **Evaluation protocol**: no CNL paper we read gives a robust method for measuring *misreading* rate of authors' intended meaning; we should design an echo-based user test with Kant scholars.

## Draft syntax sketch (DRAFT — for discussion; not a specification)

Conventions: one sentence/paragraph ends with a period; keywords are capitalized at the start of a paragraph; `--` starts a comment; indented lines continue a paragraph. Everything outside the formal paragraphs of a literate document is commentary. `⟦…⟧` lines are *tool output* (the echo), not source.

### A. Informal grammar (EBNF-ish)

```
file        ::= paragraph*
paragraph   ::= section | vocab | letdecl | definition | premise | claim | proof | note
section     ::= "Section" STRING "."
note        ::= "Note" ":" TEXT "."                       -- commentary, not checked
vocab       ::= "Vocabulary" "." vocab_item+ "End" "."
vocab_item  ::= "Kind" ":" noun_forms "."
              | "Adjective" ":" adj_forms "."
              | "Relation" ":" template "."               -- verb/relational phrase with typed slots
              | "Function" ":" template "returns" sort "."
              | "Attitude" ":" template "."               -- slot of sort 'sentence'
letdecl     ::= "Let" name ("," name)* ("be" | "range over") article? kind "."
definition  ::= "Definition" label? ":" defbody ("Existence" "." proof)? ("Uniqueness" "." proof)? 
premise     ::= ("Axiom" | "Premise") label "(" "source" ":" citation ("," tag)? ")" ":" quote? statement "."
claim       ::= ("Theorem" | "Lemma" | "Claim") label? ":" statement "." proof?
proof       ::= "Proof" "." step+ ("This proves the claim" | "QED") "."
step        ::= ("Assume" | "Suppose") statement "."
              | "Let" name "be" ... "."                   -- fresh arbitrary element
              | ("Then" | "Hence" | "Therefore") statement justification? "."
              | "Thus" statement justification? "."       -- discharges (part of) the thesis
              | "Consider" binders "such that" statement justification? "."
              | "Take" term "."
              | "Cases" ":" ... | "Case" statement ":" step+ "End" "."
              | "Within the possibility" ":" step+ "End" "."  -- modal sub-block
              | "Contradiction" justification? "."
justification ::= "by" refs | "by definition of" word | "by" rule_name
statement   ::= sentence with connectives:
                "not" | "it is false that" | "and" | "or" | "if … then" | "… if and only if …"
                determiners: "every" | "each" | "some" | "a/an" | "no" | "for every …," | "there is … such that"
                modal prefixes: "it is obligatory/permitted/forbidden/necessary/possible that S"
```

### B. Interpretation rules (the ones this sketch assumes)

- **R1** Quantifier scope = textual order, left to right, to the end of the clause. `for every N, S` / `there is N such that S` are global forms. Formal paragraphs (Axiom, Premise, Definition, Theorem) must use fully-closed statements: free variables must be declared by `Let`; the echo shows the closure.
- **R2** Negation: `does not`/`is not` negates the verb phrase; `no N V` = ¬∃; `it is false that S` negates S. `not` alone before a quantifier phrase is an error.
- **R3** Coordination: `and` binds tighter than `or`; `, or` / `, and` reverse; relative clauses attach to the nearest noun; to extend a prefix operator over a conjunction, repeat `that`.
- **R4** Modal prefixes scope over the rest of the clause (`it is obligatory that S`); bare `must`/`may` are sugar with textual-order scope; bare `can`/`cannot` are errors unless a Vocabulary entry assigns a reading.
- **R5** Anaphora: no pronouns. `the K` is legal iff exactly one accessible variable of kind K exists. Referents introduced inside negation, modal prefixes, `that`-clauses, universals and the if-part of a conditional are not accessible outside them (if-part is accessible in the then-part).
- **R6** Plural nouns are distributive (`A and B are rational` ≡ both). Group terms are explicit.
- **R7** Unknown word, undeclared variable or sort-mismatched slot is an error with suggestions.
- **R8** A sentence with more than one parse is an error; the message lists each reading in bracketed English and L1.

### C. Kant-flavoured example (FUL fragment; contents are illustrative, not an adequate formalization)

```
Section "Groundwork II: universal law and the false promise".

Vocabulary.
  Kind: agent.                                  -- plural "agents"
  Kind: maxim.
  Kind: end.
  Adjective: rational.
  Relation: "A adopts M"        with A: agent, M: maxim.
  Relation: "M aims at E"       with M: maxim, E: end.
  Relation: "A achieves E"      with A: agent, E: end.
  Relation: "A makes a false promise".   with A: agent.   -- nullary-style pattern with one slot
  Relation: "promises are believed".     -- 0-ary proposition symbol
  Attitude: "A wills that S"    with A: agent, S: sentence.
End.

Let A range over agents. Let M range over maxims. Let E range over ends.
Let lp be a maxim.                                -- the maxim of the lying promise

Definition D1: A maxim M is universalizable if and only if
  it is possible that every rational agent adopts M and every rational agent
  that adopts M achieves the end that M aims at.
⟦ echo: ∀M. universalizable(M) ↔ ◇(∀A. (rational A → adopts(A,M)) ∧ ∀A. ((rational A ∧ adopts(A,M)) → ∃E. (aims_at(M,E) ∧ achieves(A,E)))) ⟧
⟦ NOTE: 'the end that M aims at' presupposes uniqueness of E; D1 as written uses ∃E. Declare 'Function: "the end of M"' with Existence/Uniqueness proofs to use the definite form. ⟧

Axiom FUL (source: Groundwork 4:421, tag: literal-paraphrase):
  "Act only according to that maxim through which you can at the same time will
   that it become a universal law."
  For every agent A and every maxim M, if it is permitted that A adopts M
  then M is universalizable.

Premise P1 (source: Groundwork 4:422, tag: interpretive):
  It is necessary that if every rational agent adopts lp then promises are not believed.

Premise P2 (source: Groundwork 4:422, tag: interpretive):
  It is necessary that if promises are not believed then no rational agent that adopts lp
  achieves the end that lp aims at.

Premise P3 (source: bridging, tag: bridging-assumption):
  Some rational agent exists.

Claim C1: lp is not universalizable.
Proof.
  Assume that lp is universalizable.
  Then it is possible that every rational agent adopts lp and every rational agent
    that adopts lp achieves the end that lp aims at, by D1.
  Within the possibility:
    Hence promises are not believed, by P1.
    Hence no rational agent that adopts lp achieves the end that lp aims at, by P2.
    Let B be a rational agent, by P3.                 -- instantiate the existential premise
    Then B adopts lp, since every rational agent adopts lp.
    Hence B achieves the end that lp aims at, since every rational agent that adopts lp does.
    Contradiction, since no rational agent that adopts lp achieves the end that lp aims at.
  End.
  Hence it is not possible that [the supposition], so lp is not universalizable.
This proves the claim.
```

Notes on the sketch: the `Within the possibility:` block is a modal subproof (kernel: ◇-elimination with a fresh world; P1/P2 are used because they are `necessary`); `Hence` = forward step using the previous fact plus the named justification; `since …` inside a justification names a *local* fact by quoting it (parsed as a statement and matched against the context). The last-but-one line is deliberately flagged: the parser must reject `[the supposition]` placeholder text — real syntax would be `Hence it is not possible that every rational agent adopts lp and …, by contradiction.` (long) or a named abbreviation `Let S0 stand for "every rational agent adopts lp and …".` borrowed from ForTheL's `Let … stand for`. A mock ambiguity report:

```
error[ambiguous-reading] Groundwork.rsn:41:3
  "A makes a promise that no rational agent believes."
   two readings:
   (1) [A makes a promise that (no rational agent believes it)]       -- relative clause on 'promise'
   (2) [A makes a promise] that [no rational agent believes ...]      -- 'that' attached to 'makes'
   rephrase with brackets, e.g.: A makes (a promise that no rational agent believes).
```

### D. What the draft deliberately does not do yet

No pronouns, no bare `can`, no implicit plural-collective readings, no word guessing, no free-prose proof steps; no deontic *semantics* (only the surface forms of `it is obligatory/permitted/forbidden that`); no automation named beyond kernel rules and bounded tableaux; no localisation.

## Sources

Retrieved and read (primary or near-primary):

- Paskevich, A. *The syntax and semantics of the ForTheL language* (2007). http://nevidal.org/download/forthel.pdf
- Koepke, P. *An Introduction to the Naproche Natural Language Proof Checker* (2021). https://www.math.uni-bonn.de/ag/logik/teaching/2021SS/Introduction_Naproche.pdf
- De Lon, A. *The Naproche-ZF Theorem Prover (Short Paper)*, IJCAR 2024. https://link.springer.com/chapter/10.1007/978-3-031-63498-7_7
- De Lon, A. *Naproche-ZF: Lessons learned from implementing a new natural-language-oriented theorem prover*, AITP 2024 abstract. https://aitp-conference.org/2024/abstract/AITP_2024_paper_28.pdf
- Cerna, De Lon, Koepke, Pathak, Ranta. *Integration of controlled natural language in formal mathematics systems* (EuroProofNet white paper, Oct 2025). https://europroofnet.github.io/_pages/WG5/EPN_Deliverable_14___CNL_white_paper.pdf
- Fuchs, N. E. *ACE 6.0 Interpretation Rules*. https://attempto.ifi.uzh.ch/site/docs/ace/6.0/ace_interpretationrules.html
- Fuchs, N. E. *ACE 6.7 in a Nutshell*. https://attempto.ifi.uzh.ch/site/docs/ace_nutshell.html
- Kuhn, T. *A Survey and Classification of Controlled Natural Languages*, Computational Linguistics 40(1), 2014. https://aclanthology.org/J14-1005.pdf
- Kowalski, R. *Logical English*, LPOP 2020 position paper. https://www.doc.ic.ac.uk/~rak/papers/LPOP.pdf
- LogicalContracts/LogicalEnglish repository README and release notes (templates, roadmap). https://github.com/LogicalContracts/LogicalEnglish
- Catala book, *Conditional definitions and exceptions*. https://book.catala-lang.org/en/2-2-conditionals-exceptions.html ; Catala project: https://github.com/CatalaLang/catala
- Carl, Lorenzen, Schmitz. *Natural Language Proof Checking in Introduction to Proof Classes – First Experiences with Diproche*, EPTCS 354 (2022). https://arxiv.org/html/2202.08131
- Massot, P. *Verbose Lean 4* repository, README and `Verbose/English/Examples.lean`. https://github.com/PatrickMassot/verbose-lean4 ; https://raw.githubusercontent.com/PatrickMassot/verbose-lean4/master/Verbose/English/Examples.lean
- Wiedijk, F. *Mizar: An Impression*. https://www.cs.ru.nl/F.Wiedijk/mizar/mizarintro.pdf
- Wenzel, M. *The Isar Proof Language after Two Decades* (slides, 2020). http://www.math.uni-bonn.de/ag/logik/events/MLPTT/Wenzel_document.pdf
- Nelson, G. *Natural Language, Semantic Analysis and Interactive Fiction* (Inform 7). https://www.cs.tufts.edu/comp/150FP/archive/graham-nelson/WhitePaper.pdf
- Ranta, A. *Grammatical Framework Tutorial* (table of contents and Lesson 1; confirms abstract/concrete syntax, smart paradigms, dependent types and variable binding in abstract syntax). https://www.grammaticalframework.org/doc/tutorial/gf-tutorial.html
- chumsky documentation (features, error recovery, Ariadne, logos example). https://docs.rs/chumsky/latest/chumsky/index.html
- earlgrey (Rust Earley parser) README. https://github.com/rodolf0/tox/blob/master/earlgrey/README.md ; crate page: https://crates.io/crates/earlgrey
- Pi Stack, *Rust Parsing Libraries Compared* (secondary blog; used only for the characterization of pest/lalrpop/nom/winnow/chumsky and error-message quality, not for benchmarks). https://www.pistack.xyz/posts/2026-07-30-rust-parsing-libraries-nom-pest-lalrpop-chumsky-combine-winnow/

Confirmed to exist via search but not read in full: Naproche project pages (https://naproche.github.io/, https://naproche.github.io/publications.html); Tufts/other copies of Nelson's paper; Isabelle Isar reference/quick-reference (https://isabelle.in.tum.de/website-Isabelle2026/dist/library/Doc/Isar_Ref/Quick_Reference.html); Mizar syntax file (https://mizar.uwb.edu.pl/version/current/doc/syntax.txt); GF resource grammar synopsis (https://www.grammaticalframework.org/lib/doc/synopsis/); Inform 7 handbook relations chapter (https://inform-7-handbook.readthedocs.io/en/latest/chapter_10_advanced_topics/relations/); Logical English for Legal Applications/ISDA article (https://link.springer.com/article/10.1007/s10506-021-09295-3).

Marked `[unverified]` / `[inference]` in the text:

- Kant citations used in the draft example (`Groundwork 4:421` for the Formula of Universal Law, `4:422` for the false-promise example) are from memory and were **not** retrieved here `[unverified]`; the quoted FUL wording is a paraphrase placeholder, not a checked translation.
- Waterproof's design (TU/e) `[unverified]`; a Rust GLR crate `[unverified]` (none confirmed); `logos` as tokenizer is only confirmed as an example integration in chumsky's docs.
- Statements tagged `[inference]` (PEG cannot report ambiguity; pest/LALRPOP unsuited to run-time vocabularies; size of an in-house Earley implementation) are my reasoning, not findings from the sources.
