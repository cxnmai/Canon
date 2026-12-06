# Roadmap

This is the single source of truth for "what next". Milestones run in order unless noted. Each task should fit in one session. Tick tasks (`[x]`) in the same commit that completes them, and log the work in [`PROGRESS.md`](PROGRESS.md). Design rationale lives in [`research/00-synthesis.md`](research/00-synthesis.md) and ADRs [0005](decisions/0005-hol-kernel.md)–[0009](decisions/0009-premise-justification.md). Original results live in [`theory/`](theory/).

## Current focus

**Scope (ADR 0013): a general language for auditing arguments.** Kant is one case study and is parked. Done so far:
- the kernel (M1);
- core notation with declared free variables, the bool library with tracked classical logic, and finite types (M2);
- **automation**: Gilmore-style `prove` with native search and minimization, an intuitionistic-first G4ip search, and a classical tautology fallback (experiments X3, X4);
- the **`canon check` CLI** over core-notation `.cn` files, run on `examples/corpus/` in CI;
- the certified audit (M3): countermodels, consistency of *all* declared premises, and roles needed/replaceable/undecided relative to all declared premises (research 07);
- **hidden-assumption finding** (X11): for a claim that does not follow, certified bridge premises, ranked by how much of the stated argument they complete;
- **automatic readings** (X10): standard alternative readings (if/iff, modal scope, quantifier order) that flip a certified verdict are reported without being declared.

Next, in order (driven by the experiments in [`experiments/`](experiments/)):
1. **Fidelity:**
   - X6, X8, X9 show silent interpretive choices are the main failure, and same-model redundancy does not catch them (X9). Declared readings (X8) and Canon's own generated readings (X10) do, for scope and closed-world choices.
   - X12 (30 real arguments): Canon locates the critic's weak point in about half of the logical-gap cases. It cannot tell harmless enthymemes from contested ones, and structural readings fired on 0/30.
   - Next:
     - ~~rank certified bridges by contestedness~~: tried in X13/X13b and refuted. Good real arguments are defeasible, so a deductive step is rightly contested. Kept from it: the CLI prints *the step the argument takes*, and `background` lets the author grant it explicitly;
     - **a defeasible/strength layer** (M10 argumentation, probability coherence): the way to tell a strong inductive step (Snow) from a weak one (Inhofe), per X13b. v1 engine works (ADR 0015). X14 (sourced critical questions) accepted everything: no one answered the questions. X15 and X16 (an explicit objector) discriminate: X16, on unfamiliar arguments, accepted sound 8/8 and brought down flawed 14/16. Next: objection vocabulary, defender replies and preferences, then a messy real-argument test with a non-Anthropic objector;
     - **ambiguity elicitation at translation time** for lexical and referential ambiguity (X8 worked, X12 readings 0/30);
     - a fresh test set to measure X10's precision (its converse filter was chosen post hoc);
     - relevance ranking for bridges (distractor predicates, X11b);
     - equivocation, which structural generators cannot detect (X10/A3);
     - a test with translators from different model families.
2. **Loss of logical form** (X8/A4: a reflexive relation flattened into an unrelated predicate): structure-preservation checks between text and formalization. Open problem.
3. **Automation gaps:**
   - quantifiers below implications and disjunctions;
   - the kernel/logic caching from research 09;
   - ~~the propositional-atom cap in `Logic::prove`~~: search and minimization are now SAT-based (varisat), so the cap (20) applies only to the kernel proof of the minimized core. The old cap silently returned "no proof" (X16/U10, X17 erratum).
4. **Model search:** symmetry breaking and a solver-effort limit (X7 open items).
5. **Report gap from research 07:** split conjunctive premises into separately labelled conjuncts.
6. **Modal/deontic library (M4)** as `def` files, then the rest of **controlled English (M5)** (v0 works, ADR 0014), then **argumentation (M10)**.
7. Corpus entries still open: C3 Gödel (needs quantification over properties), C4 Chisholm (seriality + deontic `def` file), class-C entries of research 08.

**Corpus track (C)** drives and regression-tests all of this. **Parked:** the theory track (T), K0, and Kant milestones M6–M9.

```mermaid
flowchart LR
  M1[M1 kernel] --> M2[M2 library + automation + CLI]
  M2 --> M3[M3 audit]
  M2 --> M4[M4 modal / deontic]
  M2 --> M5[M5 controlled English]
  M3 --> C[C corpus]
  M4 --> C
  M5 --> C
  M3 --> M10[M10 argumentation]
  C -.-> K[Kant case study, parked: K0, M6–M9, T]
```

---

## C. Corpus track: short arguments, each audited end to end

Each entry is a short argument with a known diagnosis. It is done when `canon check` (or, before the CLI, a test) produces a report that matches the diagnosis, with every countermodel kernel-certified.

- [x] C1. Theological fatalism: the two scope readings of "if God knows, you must"; reading A refuted by a 2-world countermodel, reading B rests on exactly the contested premise (`examples/corpus/c1-fatalism-must.cn` with `must` as a `def`; also `crates/audit/examples/fatalism.rs`)
- [x] C2. A legal rule application with an exception clause: `examples/corpus/e6*.cn` (research 08 entry 6; X5)
- [ ] C3. Gödel's ontological argument (original version): premise set inconsistent (known result, Benzmüller & Woltzenlogel Paleo); Scott's variant consistent
- [ ] C4. Chisholm's paradox in SDL: inconsistent only with seriality declared (research 08 entry 9)
- [x] C5. Jointly inconsistent premises that "prove" anything: the barber, `examples/corpus/e4a-barber.cn`. The report certifies the inconsistency (kernel proof of F from Barber) and flags the claim as vacuous
- [ ] C6. Kant's false-promise derivation (from the parked case study, `kant.rs`)
- [x] Research 08 class-A entries 1–8 encoded and scored (X5: 51/51 after existential elimination; 23 files in `examples/corpus/`, all run in CI)

## T. Theory track (parked by ADR 0013): [`theory/`](theory/)

Original results that go beyond the surveys. Every claim is labelled `proof`, `lab` or `kernel` ([theory/README](theory/README.md)). Premise types follow ADR 0009.

- [x] T1. Axiomatic characterization of the universalizability test: which premises carry the 4:420–421 derivation, independence, the exhaustion vs contradiction-in-will tension, the reciprocity thesis → [`theory/T1-characterizing-the-ci.md`](theory/T1-characterizing-the-ci.md)
- [x] T2. Tailoring: {Exhaustion, bridge, redescription invariance} is unsatisfiable; the canonical-description repair is unique; with it, circumstances drop out of the verdict → [`theory/T2-tailoring.md`](theory/T2-tailoring.md)
- [ ] T2b. Readings as parameters and robustness: agent-indexed ends; graded or partial compliance and multi-step universalization (where Exh/Hi need a cut-off); overlapping redescriptions; reason-based canonicalization (needs an attitude model); locate Kleingeld's volitional and Wolf's causal readings in the parameter space
- [ ] T3. Formula of Humanity: "mere means" via possible consent in agent-indexed structures; characterize the class of structures on which FH and the T1/T2 test coincide (the extensional-equivalence claim of 4:436, made exact)
- [ ] T4. Groundwork III: agents with desire profiles; negative freedom as an invariance property; the reciprocity thesis and the 4:450 circle as a dependency-graph property; the "fact of reason" reversal (5:31) as an alternative axiom base
- [ ] T5. Will logic: a non-normal willing operator closed only under necessary means (4:417.08), replacing the KD proposal in survey 03; show KD's side-effect consequences by countermodel
- [x] T6 (exploratory). SAT search over *all* principles: 21 minimal impossibilities, all with single-structure base cases (the T1/T2 model is too local for deep results); T2.1 needs only one direction of anti-tailoring; {WeakExh, Compossible} is unsatisfiable → [`theory/T6-axiomatic-landscape.md`](theory/T6-axiomatic-landscape.md)

## R. Research (done 2026-12-01)

- [x] R1. Trusted kernels → [`research/01-trusted-kernels.md`](research/01-trusted-kernels.md)
- [x] R2. Controlled natural languages → [`research/02-controlled-natural-language.md`](research/02-controlled-natural-language.md)
- [x] R3. Modal/deontic logics → [`research/03-modal-deontic-logics.md`](research/03-modal-deontic-logics.md)
- [x] R4. Argumentation theory → [`research/04-argumentation-theory.md`](research/04-argumentation-theory.md)
- [x] R5. Kant scholarship → [`research/05-kant-categorical-imperative.md`](research/05-kant-categorical-imperative.md) (Ak page.line anchors checked against korpora.org) and an independent second survey, [`research/05b-kant-categorical-imperative-second-survey.md`](research/05b-kant-categorical-imperative-second-survey.md)
- [x] R6. Prior formalizations → [`research/06-prior-formalizations.md`](research/06-prior-formalizations.md)
- [x] R7. Synthesis → [`research/00-synthesis.md`](research/00-synthesis.md), ADRs 0005–0008, this roadmap

## M0. Workspace & CI (done 2026-12-01)

- [x] Pin the Rust toolchain in `rust-toolchain.toml` (`1.99.0`, with rustfmt and clippy)
- [x] Cargo workspace with `crates/kernel` (`canon-kernel`: no dependencies, `unsafe_code = "forbid"` workspace-wide). Further crates are added when their milestone starts, not as empty shells.
- [x] GitHub Actions (`.github/workflows/ci.yml`): `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`
- [x] Kernel line budget check, `scripts/kernel-budget.sh` (2,000 code lines in `crates/kernel/src`), run in CI

## M1. Trusted kernel (L0): ADR 0005, 0006

- [x] `docs/kernel/spec.md`: types, terms, the 10 primitive rules and 2 definitional principles with exact side conditions, the named postulates (`ETA_AX`, `SELECT_AX`, `INFINITY_AX`), and the `Thm = (hyps, postulates, concl)` invariants. Uses HOL Light/OpenTheory names.
- [x] Workspace profiles: `overflow-checks = true` in release
- [x] Types and terms: locally nameless, rank-1 polymorphism, an explicit signature (`Theory`, no global interner), typing checked at construction, binder names ignored by `Eq`/`Ord`. Recursion is bounded by `MAX_DEPTH` = 2000 instead of explicit-stack traversal (spec §2).
- [x] Opaque `Thm` with the 10 primitive rules, `INST` and `INST_TYPE`
- [x] Definitional principles `new_basic_definition` and `new_basic_type_definition` with all side conditions
- [x] Postulates and premise tracking: `Thm::hyps()` (exact) and `Thm::postulates()`. Labels for hypotheses live outside the kernel (spec §6).
- [x] Adversarial corpus in `crates/kernel/tests/rules.rs`: 19 tests, each must-fail case asserting its specific `KernelError`. Four side conditions were mutation-checked (disabling each one makes a test fail).
- [x] Property tests (`crates/kernel/tests/properties.rs`, deterministic, no dependencies): 4,000 random rule applications with invariant I1 checked on every theorem produced, α-invariance, ordering consistency, `INST` round trips
- [x] Independent adversarial review: no soundness bug found; robustness and spec findings fixed (ADR 0011, [`kernel/reviews/2026-12-01.md`](kernel/reviews/2026-12-01.md))
- [ ] Proof trace: an OpenTheory-compatible article writer, and a replay test against an independent checker if one can run in CI

## M2. Core notation & core library (L1): ADR 0007

- [x] `crates/syntax` (`canon-syntax`): core notation (ASCII, `λ` accepted), Pratt parser with an infix/prefix/binder notation table and inference of polymorphic instances, exact printer with clash-free binder renaming. 3,000 random round trips `parse(print(t)) == t`, with asserted counts of binder clashes and polymorphic notation.
- [x] The bool theory from equality (`crates/logic`, `canon-logic`): `T`, `/\`, `==>`, `!`, `?`, `\/`, `F`, `~` *defined* (HOL Light `bool.ml`), with no postulates. Derived rules: SYM, AP_TERM, AP_THM, head beta, unfold, TRUTH, EQT_INTRO/ELIM, PROVE_HYP, CONJ, CONJUNCT1/2, MP, DISCH, GEN (`generalize`), SPEC.
- [x] Derived rules for `?`, `\/`, `~`, `F`: EXISTS, CHOOSE, DISJ1/2, DISJ_CASES, NOT_INTRO/ELIM, CONTR (tests check the exact hypothesis sets)
- [x] Classical logic as the tracked postulate `EXCLUDED_MIDDLE` (ADR 0012, `Logic::new_classical`): `excluded_middle`, `ccontr`, `bool_cases`, `eqf_intro`/`eqf_elim`. Every result that needs classical logic reports it; intuitionistic results report nothing.
- [ ] `ETA_AX`, `SELECT_AX` (with the `@` constant) and `INFINITY_AX`, each added only when a proof first needs it (ADR 0012)
- [x] Untrusted automation that produces kernel proofs: `Logic::taut` (classical tautologies over atoms), `Logic::prove_intuitionistic` (G4ip), and `Logic::prove` (ground instantiation, native minimization, one kernel proof); experiments X3 and X4
- [x] Automation: existential premises (`choose`), equality (ground substitution and symmetry lemmas, iterated, minimized), universals inside conjunctive premises
- [ ] Automation: quantifiers below implications and disjunctions (a tableau, per research 09)
- [x] Readings in `canon check`: `premise L [R]`, goals checked under every reading, `question` goals, INTERPRETATION-SENSITIVE when verdicts differ (`examples/corpus/c1-fatalism-readings.cn`)
- [x] Finite enumerated types (`Logic::new_enum`): defined through `new_basic_type_definition` (no postulate); exhaustiveness `cases`, distinctness `distinct`, quantifiers and `=` over them in `eval`
- [ ] Definitional packages: records (needed for `Maxim`); naturals only if needed
- [x] `crates/cli`: `canon check <file>.cn` (v0 format: `var`, `premise`, `claim`, `refute`; exit status = all expectations met), run on `examples/corpus/*.cn` by `scripts/ci.sh`

## M3. Assumption audit, consistency witnesses & countermodels: ADR 0006

- [x] Premise report per claim (`canon_audit::report`): used premises by label, undeclared assumptions, postulates, certified consistency witness, per-premise necessity, and minimality (every used premise needed ⇒ the used set is minimal, by monotonicity)
- [x] Report the definitions a claim uses, separately from premises ("Definitions used: …"; `def` in `canon check`, `Logic::define`/`expand`)
- [x] Certified inconsistency: when the declared premises have no model, a kernel proof of F names a minimal inconsistent subset; claims resting on it are flagged as vacuous
- [x] Alternative minimal supports (Reiter hitting-set tree over the prover, `canon_audit::supports`)
- [x] Decision procedure for closed boolean formulas (`Logic::eval`: `⊢ φ = T` or `⊢ φ = F` for T, F, ~, /\, \/, ==>, boolean =, quantifiers over bool, beta-redexes); 300 random formulas checked against direct evaluation
- [x] Evaluator over enumerated types: `=` and `!`/`?` over any finite type; quantifiers over enums need no postulate
- [x] Countermodel certification (`crates/audit`, `canon-audit`): sorts are instantiated with enumerated domains `dom1`, `dom2`, … (smallest first), parameters with closed truth-table terms. The kernel proves every premise instance and the negated conclusion, with no hypotheses (`EXCLUDED_MIDDLE` only if a formula quantifies over bool). Search is brute force, capped at 2^22 assignments per size. Not yet: functions into a sort.
- [x] SAT-backed finite model finder (varisat; formulas grounded over the domain, Tseitin, decoded and then certified by the kernel as before; X7: 12/12 countermodels brute force missed, 103/103 target cases under 1 s)
- [x] Consistency witnesses (`canon_audit::consistency`), certified the same way. Making them *mandatory* for named premise sets waits for the CLI (M2 `canon check`).
- [x] Per-premise necessity (`canon_audit::necessity`): "needed" with a certified countermodel, or "not shown necessary" (bounded evidence)
- [ ] Minimal-premise-set search with selector literals and MUS for problems beyond the prover's reach (current support enumeration is complete relative to `Logic::prove` within 32 calls)

## M4. Intensional logics (L2): survey 03

- [~] `Worlds`: possible worlds as a sort, "must" as a user `def` (works: `c1-fatalism-must.cn`); still to do: a library file of lifted connectives and frame conditions
- [ ] Modal K/KD/T/S4/S5 as frame-class parameters; correspondence theorems in the kernel
- [ ] SDL (KD) with the paradoxes as checked theorems or non-theorems (Ross, Good Samaritan, Chisholm)
- [ ] A `DeonticLogic` interface so Kant lemmas can be stated once; then Åqvist E and/or Carmo–Jones DDL
- [ ] `Will` (KD) and `Ability` (atemporal STIT fragment); the ought-implies-can readings as named bridges
- [ ] Benchmarks with known truth values (survey 06): Gödel original (inconsistent), Scott's variant, Chisholm's paradox, Gensler's don't-combine examples

## M5. Controlled English v0: ADR 0007, ADR 0014, survey 02

- [ ] `docs/language/spec.md` (about 10 pages) with a one-page interpretation-rule table, each rule with a test
- [~] Typed vocabulary declarations: `var` plus `gloss symbol: phrase` (ADR 0014; one lexicon for both directions); unknown word = error with near-match hints. Still to do: plurals and morphology beyond the singular, sorts as nouns.
- [~] Sentence parser (`crates/english`, recursive descent, not Earley) with an ambiguity report that shows each reading in English and as a formula. Covers:
  - quantified subjects (every/no/some/everything/…), names, negated verb phrases;
  - relative clauses, reflexives, relations;
  - `There is a N that …`, if/then, both/and, either/or, `it is not the case that`.
  
  Still to do: plurals, `the N`, `exactly when`, variables in English.
- [ ] DRS-lite elaborator (accessibility, `the N` uniqueness); emits core notation and a source map
- [~] Printer from formulas to English (`canon_logic::english`) with a round-trip test (`crates/english/tests/roundtrip.rs`; equality or kernel-proved equivalence). Known gaps are pinned in tests: variable-binding fallbacks, `exactly when`, sets, modals. Biconditionals round-trip up to equivalence.
- [ ] Proof steps (`Assume`, `Let`, `Consider`, `Take`, `Suppose`, `Hence`, `Thus`, `This proves the claim.`) and `by` justifications
- [ ] Premise provenance syntax: citation, quoted source, justification type (ADR 0009), reading
- [ ] CI runs `canon check examples/showcase.cn`. Every block tagged up to M5 must pass.

## K0. Kant premise catalog (docs only, parked): ADR 0008

- [ ] Confirm the Abbott edition we quote (Project Gutenberg #5682) and the citation convention
- [ ] Verify every Ak citation marked `[m]` in survey 05b against korpora.org (as survey 05 did), and record the verified source
- [ ] `docs/kant/premises.md`: one premise catalog reconciled from survey 05 (P1–P50, X1–X8) and survey 05b (P1–P60), with id, Ak cite, quote, statement, reading, targets, and fidelity tag
- [ ] `docs/kant/concordance.md`: Abbott sentence ↔ Ak page for every quoted premise
- [ ] `docs/kant/interpretations.md`: the named interpretive options and the reasons for each

## M6. Kant I: FUL derivation (4:420–421) (parked, ADR 0013)

- [ ] `Maxim` record, `universalize`, and the background-theory-of-nature parameters
- [ ] Derive FUL from the Groundwork II premises, making the "exhaustion" and "conformity → universalizability" premises explicit (survey 05 P10–P12 = survey 05b P7–P9)
- [ ] Four-part verdict: validity, consistency witness, minimality (countermodels), fidelity
- [ ] Negative control: FUL is not derivable from logic and definitions alone (countermodel)

## M7. Kant II: contradiction tests and the four examples (parked)

- [ ] Contradiction in conception and in will (4:424) under each named reading (logical, teleological, practical, volitional, causal)
- [ ] The four examples (4:421–423) under each reading: which readings give Kant's verdicts, and on which premises
- [ ] Negative controls: tailored maxims and parodies

## M8. Kant III: equivalence of the formulas (4:436) (parked)

- [ ] FUL ⇔ FH ⇔ FA ⇔ FKE in each of the three modes (meaning, interderivability, extensional), with explicit bridging premises and a countermodel for each bridge

## M9. Kant IV: Groundwork III (parked)

- [ ] The reciprocity thesis (4:446–447) → acting under the idea of freedom → the intelligible world → bindingness, as a dependency graph
- [ ] Show the alleged circle (4:450) formally, and show the argument goes through only with the two-standpoints premises

## M10. Argumentation layer (L3): survey 04

- [x] ADR for the layer (ADR 0015): flat ABA over kernel theorems (gated assumptions `ok(a)`), grounded semantics, attacks computed from kernel proofs, never stipulated. Preferences and last-link come later.
- [x] v1 engine `crates/argue` and `canon check` syntax: `rule`, `unless`, `objection`, `defend`, `assess`. Tests: Tweety, Nixon, reinstatement, Snow vs Inhofe (`e11`).
- [x] Scheme library with *sourced* critical questions (`docs/experiments/x14/schemes.md`, from research 11); X14 refuted, since open questions default in the argument's favour
- [x] X15: an objector role answers critical questions as `objection`s. Supported with caveats: first discrimination (sound 5/5 accepted, others 76% down); likely recall bias
- [x] X16: objector on unfamiliar (freshly written) arguments. Supported: sound 8/8, flawed 14/16 down; X15 not mainly recall
- [x] Objection vocabulary: `objection L against R: E`, plus derived statistical CQs (S8)
- [x] Usability v1:
  - plain declarations (`kind`, `individual`, `property`, `relation`, `sentence`);
  - `canon questions` (open critical questions as a checklist, with the line that answers each);
  - brief defeasible reports with a bottom line (`--full` for the argument tree), hiding self-attacking artefact arguments;
  - `docs/TUTORIAL.md` with CI-checked examples.
- [-] First human use: dropped (2026-12-05); the owner prefers not to audit their own arguments. Usability is judged through agent-run experiments instead
- [x] Translation checks (X18/R20): English echo of core-notation formulas; rules whose condition nothing stated establishes (certified, with the missing parts); claim words no premise mentions; premises no proof or argument uses. On the 80 stored experiment files the dead-rule check fires on 4: R20 plus R25 (x15, x18) and R28, all real gaps
- [ ] Contested premises: flag a strict premise that the source argues for (the e12 mistake); not mechanically detectable from the file alone, needs the source text or the objector
- [x] Equivocation, part 1 (X19): same-meaning presumptions (pivot words) in `canon check` and `canon questions`; scheme library v3 (S9 verbal classification, E same meaning). Mechanical recall 9/10 (5/10 as a word of its own); as an objector aid, refuted (4/10 with and without). Matches came from S9's definition questions
- [x] Equivocation, part 2a: `equivocation O: word in A and B`, an attackable objection that defeats the argument through a `Same(word)` link (ADR 0015 amendment); the same-meaning checklist offers the line. Limit: not between a premise and the claim
- [x] Equivocation, part 2b (X20): refuted on the comparison. The form adds no detection over S9's definition questions (6/10 vs 6/10). Equivocation work is closed: keep the form and pivot list, build no more detection aids
- [x] Preferences: `prefer A over B`, faithful ABA+ attack reversal (ADR 0015 amendment)
- [x] Defender role in a messy real-argument test (X17, r/changemyview). Refuted on specificity: objections are relevant but not the persuasive ones. The defender answered exactly the persuasive points (4/4, exploratory)
- [x] Scheme library v2 (`x18/schemes.md`): S8 probabilistic evidence, questions derived from sourced principles; X18 statistical items 3/4
- [x] Per-objection reporting: lines of support (which objection took out which line) and decisiveness (each objection removed in turn; jointly decisive sets)
- [ ] Abstract AF library with ICCMA I/O; differential tests against ASPARTIX and ICCMA solvers
- [ ] ASPIC+ with strict rules = kernel theorems, and contrariness declarations = kernel-checked lemmas
- [ ] Grounded certificates (argument-game trees) and explanation output
- [ ] Objections and replies in controlled English (`unless`, `presumably … because`, `rebuts`, `reply`)
