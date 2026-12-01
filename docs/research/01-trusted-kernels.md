# Trusted Kernels and Small Proof Checkers: Choosing the Logic and Design of Our Rust Kernel

Scope: this report surveys LCF-style trusted kernels and small independent proof checkers (HOL Light, HOL4, Isabelle/Pure, HOL Zero, Candle, Metamath/Metamath Zero, the Lean 4 kernel and its external checkers nanoda, lean4lean, con-leche/con-ron, the Coq/Rocq kernel, Dedukti/Lambdapi), the documented soundness-bug histories of these systems, proof-export formats that allow independent re-checking (OpenTheory, Lean NDJSON export, Dedukti), and how kernels track axiom/premise dependencies per theorem. It then turns these findings into concrete design decisions for our Rust kernel: the kernel logic (simple type theory vs dependent type theory vs first-order set theory), term representation, how Rust's module privacy enforces the LCF abstraction, defences against known bug classes, and how every theorem can report exactly which premises it depends on. It does not cover the surface controlled natural language, the deontic logics themselves, or the argumentation layer, except where they constrain the kernel.

## Key takeaways for this project

- **Adopt classical higher-order logic (HOL) as the kernel logic, with exactly HOL Light's ten primitive rules and two definitional principles.** HOL Light's kernel is about 400 lines of OCaml (`fusion.ml` is 680 lines including comments today). It has been verified twice: a model was verified in HOL Light itself, and Candle is verified down to machine code. Its rules match OpenTheory's article commands one-for-one, so our proofs can be exported to existing and independently verified checkers.
- **Embed modal and deontic logic shallowly in HOL.** Treat propositions as `world → bool` and modal operators as quantification over accessible worlds (Benzmüller and Paulson). Fuenmayor and Benzmüller already formalized an ethical-theory argument this way in Isabelle/HOL: Gewirth's Principle of Generic Consistency, with alethic and dyadic deontic modalities, indexicals and higher-order quantification. The kernel stays fixed while object logics multiply.
- **Make premises first-class and tracked by the kernel, not by tooling.** Each `Thm` should carry (a) the HOL hypothesis set Γ, which is exact by construction, and (b) a kernel-maintained set of named postulates/oracles that every rule unions, like HOL4's `Tag` (axioms and oracles per theorem) and Isabelle's per-theorem oracle sets. Lean's `#print axioms` works the same way but traverses the declaration graph after the fact.
- **Prefer "premises as hypotheses over parameters" to global axioms.** If Kant's premises are hypotheses about free parameters (uninterpreted predicates such as `Maxim`, `RationalAgent`, `Wills`), the kernel stays purely definitional, so it is consistent by construction. Countermodels for goal (e) then become ordinary kernel theorems: instantiate the parameters with concrete definitions, prove the remaining premises, and refute the conclusion. Independence results are then machine-checked, not just found by a model finder.
- **"Premises used" ≠ "premises needed."** Kernel tracking gives an exact *upper bound* (what this derivation used). Minimality requires a countermodel for each dropped premise. Design both into the language from day one.
- **Use locally nameless terms:** de Bruijn indices for bound variables, named and typed free variables. This removes the bug class behind most HOL implementation errors (variable capture and alpha-conversion). Harrison reports that "almost all implementation bugs in HOL Light and other versions of HOL have involved variable renaming". Binder names must be excluded from `Eq`/`Hash`/`Ord`.
- **Enforce the LCF abstraction with a separate `kernel` crate:** private `Thm` fields; no `Default`/`Deserialize`/`From` impls; `#![forbid(unsafe_code)]`; overflow checks on in release builds. Our users write the controlled natural language, not Rust, so the interpreter boundary is a second, stronger abstraction barrier than ML's type system.
- **Cached metadata in terms must be conservative under overflow.** In 2025 Lean's kernel had a soundness bug because a cached loose-bound-variable range was stored in a fixed-width field and `hasLooseBVars` returned false for `bvar 2^20`. In 2026 there was an `unsigned → size_t` truncation bug. Use checked arithmetic and treat any fast path (pointer equality, cached flags) as "may answer *equal*/*closed* only when provably so".
- **Plan for at least two independent checkers from the start.** Lean's experience (nanoda caught a 2022 arithmetic bug in the official kernel; `comparator --paranoid` runs several kernels) and the 2026 wave of AI-found kernel bugs in Rocq (7 proofs of False found with Claude Opus 4.6), HOL4 (about 14 reports in 2026 alone in Bernstein's list) and Isabelle show that a single unaudited kernel will be attacked and broken. OpenTheory export gives us a second checker cheaply.
- **The printer is part of the trusted path.** For a controlled natural language, "Pollack-consistency" is essential: the system must re-parse what it prints into the same term (Wiedijk). HOL Zero was built around unambiguous display. A user who misreads a CNL statement is as badly misled as one shown a kernel bug.
- **Keep the kernel free of computation and inductive types.** Most Coq/Rocq critical bugs sit in the guard checker, module system, universes and VM/native conversion. HOL gets datatypes, recursion and inductive definitions as *derived* definitional packages outside the kernel (Paulson). If argumentation semantics later need fast evaluation, add a separately justified computation rule, as Candle did with a verified one.

## Findings

### 1. The LCF architecture and the de Bruijn criterion

The LCF approach, originating with Milner's Edinburgh LCF in the 1970s, rests on two ideas (Harrison, *HOL Light: an overview*, TPHOLs 2009): (1) all proofs ultimately reduce to a small set of primitive inferences in a "kernel", and (2) the system is embedded in a programming language whose type discipline guarantees that values of the abstract type `thm` can only be produced by those primitives. An "inference rule" is just a function returning `thm`; tactics, decision procedures (`REAL_ARITH`, `MESON_TAC`) and user extensions are untrusted, because whatever they compute must be replayed through the primitives. Harrison notes that a buggy derived rule can at worst fail, or return a *true but different* theorem, which sanity checks catch.

The alternative is the **de Bruijn criterion**: the system emits a proof object that a much simpler independent program checks. Harrison observes that an LCF prover satisfies the de Bruijn criterion "except that the proof exists only ephemerally", and that it is "straightforward to instrument an LCF kernel so that it does actually output separately checkable proofs" (*Towards self-verification of HOL Light*). Lean, Coq and Metamath are de Bruijn-style: proof terms are stored and re-checked. HOL systems are LCF-style but can log proofs (OpenTheory, Common HOL proof modules). **For us the right design is both**: an LCF kernel for interactive use, plus a proof-trace export so independent checkers can replay the trace.

Since our users write a controlled natural language interpreted by Rust, rather than Rust itself, the LCF barrier sits at two levels. The interpreter only exposes kernel operations, so user programs cannot forge theorems at all. Inside our Rust code, module privacy protects `Thm` against accidental misuse by tactic authors.

### 2. HOL Light: the reference minimal kernel

**Logic.** Simple type theory with rank-1 polymorphic type variables. Primitive types are `bool` and `ind`, with the function-type constructor `→`. The only primitive constant is polymorphic equality `= : α → α → bool`; the choice operator `ε : (α → bool) → α` is added to state an axiom. Judgements are sequents `Γ ⊢ p` with Γ a finite set of boolean terms.

**Ten primitive rules** (Harrison 2009, verified against `fusion.ml`):

| Rule | Statement |
|---|---|
| `REFL t` | `⊢ t = t` |
| `TRANS` | `Γ ⊢ s = t`, `Δ ⊢ t = u` ⟹ `Γ ∪ Δ ⊢ s = u` |
| `MK_COMB` | `Γ ⊢ s = t`, `Δ ⊢ u = v` ⟹ `Γ ∪ Δ ⊢ s u = t v` (types must agree) |
| `ABS x` | `Γ ⊢ s = t` ⟹ `Γ ⊢ (λx. s) = (λx. t)`, provided x is not free in Γ |
| `BETA` | `⊢ (λx. t) x = t` (only for the bound variable itself; general β is derived) |
| `ASSUME p` | `{p} ⊢ p` (p : bool) |
| `EQ_MP` | `Γ ⊢ p ⇔ q`, `Δ ⊢ p` ⟹ `Γ ∪ Δ ⊢ q` |
| `DEDUCT_ANTISYM_RULE` | `Γ ⊢ p`, `Δ ⊢ q` ⟹ `(Γ − {q}) ∪ (Δ − {p}) ⊢ p ⇔ q` |
| `INST θ` | substitute terms for free variables throughout Γ and p |
| `INST_TYPE θ` | substitute types for type variables throughout Γ and p |

All connectives are *definitions* in terms of equality: `⊤ ≝ (λp. p) = (λp. p)`, `∀ ≝ λP. P = λx. ⊤`, `∧ ≝ λp q. (λf. f p q) = (λf. f ⊤ ⊤)`, `⇒ ≝ λp q. p ∧ q ⇔ p`, `⊥ ≝ ∀p. p`, `¬ ≝ λp. p ⇒ ⊥`, and so on. These definitions yield intuitionistic natural deduction. **Three mathematical axioms** are then added: `ETA_AX` (`(λx. t x) = t`, extensionality), `SELECT_AX` (`P x ⇒ P (ε P)`, choice, which by Diaconescu's argument makes the logic classical), and `INFINITY_AX` (`ind` is infinite).

**Definitional principles.** In `fusion.ml`, `new_basic_definition` accepts `c = r` only if `r` is closed, every type variable in `r` occurs in the type of `c`, and `c` is not already defined. `new_basic_type_definition` takes a theorem `⊢ P t` with *no hypotheses* and a closed `P`, and introduces a type with `abs`/`rep` bijections. Both rules yield conservative extensions. `new_axiom` also exists in the kernel; `axioms()` lists every axiom globally, but **HOL Light records no per-theorem axiom usage**.

**Size and representation.** Harrison describes the kernel as about 400 lines of "mostly functional OCaml"; today's `fusion.ml` has 680 lines including comments and interface. Types are `Tyvar of string | Tyapp of string * hol_type list`, and terms use **named** variables: `Var of string * hol_type | Const | Comb | Abs of term * term`. As a result, the kernel needs alpha-equivalence (`orda`/`alphaorder`), capture-avoiding `vsubst`, and the renaming-heavy type instantiation `inst`. These are exactly where its soundness bugs occurred (§9).

**Self-verification.** Harrison (2006) verified "an imperfect but quite detailed model" of the kernel *without* the definitional mechanisms. He proved `I ⊢ Con(HOL)` for a new large-cardinal-style axiom `I`, and `HOL ⊢ Con(HOL − {∞})`. His argument is that most implementation bugs show up as contradictions with or without infinity, so verifying the infinity-free variant is a real reassurance.

### 3. Candle: a verified HOL Light

Candle (Abrahamsson, Myreen, Kumar, Sewell; ITP 2022; extended version JAR 69:32, 2025) is a clone of HOL Light on CakeML. It has "an end-to-end correctness theorem that guarantees the soundness of the entire system down to the machine code": every fact exported over a special kernel-controlled FFI channel (`Kernel.print_thm`) is valid in HOL. The proof is done in HOL4. It builds on Kumar–Arthan–Myreen–Owens, *HOL with Definitions: Semantics, Soundness, and a Verified Implementation* (ITP 2014, JAR 2016), which gave a formal semantics and soundness proof for HOL *including* definitions. Follow-up work added an efficient, verified **computation** primitive to the kernel (ITP 2023; JAR 2025 *Fast, Verified Computation for HOL ITPs*). Abrahamsson's earlier *A Verified Proof Checker for Higher-Order Logic* (JLAMP 2020) is a verified standalone checker for **OpenTheory** articles. Bernstein's survey also cites this as a 2022 computer-checked proof of a standalone OpenTheory checker.

Lesson: if our kernel implements *exactly* HOL Light's logic, our exported proofs can be re-checked by a checker whose soundness is proved down to machine code. That is a far stronger guarantee than any Rust code we could write ourselves.

### 4. HOL4, Isabelle/Pure and HOL Zero

**HOL4** uses an equivalent logic but a different kernel. Each theorem carries a `Tag` (`src/prekernel/Tag.sml`, by Konrad Slind, 1998), described as "a pair (D,O,A) where O is a list of oracles … and A is a list of axioms … used to track the use of axioms in proofs", while D records proof dependencies. Inference rules merge tags, so every theorem knows which axioms and oracles (for example `DISK_THM`, or `cheat`) it rests on. This is the closest existing precedent for what we need.

**Isabelle/Pure** is a *logical framework*: an intuitionistic fragment of higher-order logic with three levels of λ-calculus/arrows, `⇒` (function types), `⋀` (universal quantifier) and `⟹` (implication), plus `≡`. Object logics such as HOL, ZF and FOL are declared inside it. Its term type is `Const | Free | Var | Bound of int | Abs of string*typ*term | $`, a **locally nameless** representation with de Bruijn `Bound` indices. `thm.ML` (2,804 lines today) stores a derivation in each theorem, whose body tracks `oracles` and `thms`; inference rules union the oracle sets (`Proofterm.union_oracles`). Optional proof terms (Berghofer and Nipkow) can be re-checked; Nipkow and Roßkopf formalized Isabelle's metalogic and built a verified checker for these proof terms (JAR 2023). Adams estimates Isabelle's core system at about 18,000 lines of SML. The Pure framework is attractive for our layered design (several object logics over one meta-logic), but its kernel is much larger than HOL Light's.

**HOL Zero** (Mark Adams, Proof Technologies) is a deliberately "trustworthy" HOL with essentially the same 10 primitive rules as HOL Light. Its core system is about 3,900 lines of OCaml, including about 1,250 lines of logical core. It has "a queriable state for all axioms, definitions and display settings" and, unlike other HOL systems, **unambiguous display**. It also defends against OCaml's mutable strings by copying (Adams, *Proof Auditing Formalised Mathematics*, JFR 2016). In that audit, Flyspeck was exported from HOL Light via Common HOL proof modules (159 MB compressed, about 7 hours) and imported into HOL Zero. The audit confirmed that "HOL Zero's list of axioms was not added to", i.e. the theory was not made inconsistent. **For us this is the model of a "proof audit"**: replay into a trusted target, then inspect the axioms, the definitions the statement depends on, and the printed statement.

### 5. Metamath and Metamath Zero

Metamath is the extreme minimal checker: a logic-agnostic substitution engine with no built-in binders. The logic (for example ZFC in `set.mm`) lives entirely in axiom files. **Metamath Zero (MM0)** (Carneiro; arXiv 1910.10703, CICM 2020; thesis 2023) is "essentially a multi-sorted first order logic" with a binary proof format designed for near-linear-time verification. It checks `set.mm` in under 200 ms, and its C verifier is about 730 lines (FoMM 2020 slides). It translates to and from Metamath, OpenTheory, Lean and a HOL variant. Its goal is to verify the verifier itself down to x86. Carneiro also wrote `mizar-rs` (ITP 2023), a Rust reimplementation of Mizar's checker that found several Mizar soundness bugs (listed in Bernstein's survey as arXiv 2304.08391 §7).

Caveat: Metamath's own record is not perfect. Bernstein lists 9 reported soundness issues for Metamath (2017–2025), spanning the `set.mm` database and the `metamath-exe` program. The tiny-kernel approach moves risk into the *axiom files*: a bad axiom or syntax declaration is a soundness bug that no verifier can catch. This argues for definitional extension over freely declared axioms.

### 6. Lean 4 kernel and external checkers

Lean 4 implements a dependent type theory: a variant of CIC with universe polymorphism, inductive families, quotients, proof irrelevance, and kernel extensions for `Nat`/`String` literals. The reference kernel is in C++. The three "standard" axioms are `propext`, `Classical.choice` and `Quot.sound`. `#print axioms thm` lists the axioms that a theorem *and its dependencies* use, which is how `sorryAx` and custom axioms are detected (Lean reference manual, *Validating a Lean Proof*).

**Independent checkers.** The reference manual describes an escalation ladder: blue check marks → `#print axioms` → `lean4checker` (replays `.olean` files through the kernel) → `comparator` (with `--paranoid`, the proof is built in a sandbox, exported, and checked by several independent kernels, enforcing an axiom whitelist). The independent kernels are:
- **nanoda** (Rust; ammkrn): checks the Lean NDJSON export. It is configured by JSON with a `permitted_axioms` whitelist and optional `nat_extension`/`string_extension`, and hash-conses expressions into one DAG. De Moura says nanoda "implements the entire verification logic in under 5,000 lines of code".
- **lean4lean** (Lean; Carneiro, arXiv 2403.14064, TYPES 2025): "running between 20% and 50% slower" than the C++ kernel, and able to check all of Mathlib. Partial verification work on it "has already paid off": one soundness bug was found and fixed.
- **con-leche** (Lean, with a formal consistency proof of its pure checker) and **con-ron**, a Rust port proven to refine a Lean "twin" through the Aeneas Rust-to-Lean translator. con-ron stores hash-consed expressions in a two-tier arena addressed by `u32` handles (`EIdx`). It keeps **one array per expression constructor** instead of an `enum`, so `is_app` and similar checks need no dereference; names and levels are also hash-consed.

**Export format.** `lean4export` (merged into core as of v4.35.0) emits NDJSON, with a flag to include unsafe declarations as negative tests. The **Lean Kernel Arena** publicly tests 7 kernels against 133 benchmarks of proofs that must be accepted and invalid proofs that must be rejected (de Moura, March 2026).

Lesson for us: a stable, documented, line-oriented export format plus a public good/bad test corpus is what made independent kernels viable for Lean. We should specify our trace format early and keep negative test cases (proofs that must fail) alongside positive ones.

### 7. Coq/Rocq kernel and checker

Rocq's kernel checks the Calculus of Inductive Constructions with universes (including universe and sort polymorphism), SProp, primitive projections, a module system with functors, a syntactic guard checker for (co)fixpoints, and three conversion engines: lazy reduction, a bytecode VM, and native compilation to OCaml. Adams (2016) put the "logical core" at about 11,500 lines of OCaml plus 1,600 lines of C, and the independent checker `coqchk` at about 4,500 lines of OCaml plus over 3,000 lines shared with Coq. MetaCoq/MetaRocq ("Coq Coq Correct!", POPL 2020; JACM 2025) verifies a type checker for PCUIC inside Coq. That checker relies on a postulate of strong normalization, and it covers an idealized calculus rather than the OCaml kernel.

The critical-bugs file (`dev/doc/critical-bugs.md`, 1,476 lines) is the best public taxonomy of kernel failure modes. Categories and representative entries:
- *Typing:* "substitution missing in the body of a let"; "de Bruijn indice bug in computing allowed elimination principle"; a Prop ≤ Set conversion bug.
- *Guard condition:* over 20 entries, e.g. "missing lift in checking guard"; "guard checker does reduction in the wrong context accepting wrong fixpoints"; an incompatibility with propositional extensionality.
- *Module system:* missing substitutions when strengthening functors; "kernel and checker accept incorrect name aliasing information".
- *Universes:* "Set+2 incorrectly simplified to Set+1"; template-polymorphism constraints not collected.
- *Conversion machines:* "translation of identifier from Coq to OCaml was not bijective, leading to identify True and False"; buffer overflows and arbitrary code execution in the VM and native compiler.
- *Still unfixed:* "Print Assumptions + Parameter Inline fails to report some inconsistent flags"; "Print Assumptions does not report Unset Universe Checking used during functor application". In other words, **the assumption-reporting mechanism itself can lie**.

In early 2026, a researcher using Claude Opus 4.6 found 7 independent proofs of False in Rocq, mostly in the guard checker and module system (Stérin, *In search of falsehood*; de Moura, *Who Watches the Provers?*).

### 8. Dedukti / Lambdapi

Dedukti type-checks the λΠ-calculus modulo rewriting, a logical framework in which a logic is defined by declaring symbols and rewrite rules. Lambdapi is the interactive companion, which reads and writes Dedukti files. Encodings exist for HOL Light, Rocq, Agda and polymorphic first-order logic (`lambdapi-logics`), and the Deducteam ran a project to share a library across the HOL family through Dedukti (Thiré, arXiv 1807.01873). The catch is that soundness depends on the *confluence and termination of user rewrite rules*: Dedukti by default accepts non-left-linear rules, which "usually generate non confluent rewrite systems when combined with beta-reduction" (README), and Lambdapi delegates confluence and termination checks to external tools. Dedukti is therefore a good **interchange target** but a poor model for *our* kernel, because it gives up the property that the logic is fixed and audited once.

### 9. Soundness bug histories: causes and lessons

Bernstein's catalogue *False computer-checked proofs* (2026) lists reported soundness bugs: HOL Light 3; Mizar 7; Metamath 9; Isabelle 20; Lean 3/4 23 (excluding `native_decide`); HOL98/HOL4 24, many of them reported in 2026. The bugs cluster into recurring classes:

1. **Variable renaming and capture (named terms).** HOL Light, 1 Sep 2003 (`term.ml`, found by Solovay and Watkins): "an asymmetry in the way alpha-conversion made its tests, which didn't check the proper correspondences between binding instances", exploited with `\z. \z. z` versus `\x. \y. x`. Paulson describes an LCF bug he introduced himself: an α-equivalence test using a pointer-equality shortcut treated `λx.x` and `λy.x` as equivalent. Harrison: "functions implementing logical operations were found not to rename variables to avoid free variable capture".
2. **Optimisation shortcuts.** HOL Light, July 2003 (Hales): in `inst`, the "unchanged" short-circuit "was bypassing the test for consistency with the environment". Lean 2025: `hasLooseBVars` answered *no loose bound variables* for `bvar (2^20)` because of a bounded cached field. Carneiro showed that axiom declarations reaching the limit could be built without stack overflow, which made lean4lean accept false theorems. Lean 2026: an `unsigned → size_t` truncation (Stérin notes that `-Wconversion` would have flagged it). Lean 2022: a big-number arithmetic bug in the kernel's `Nat` extension, caught by nanoda.
3. **Definitional principles.** HOL Light 28 Mar 1996 / HOL88: `new_definition` with a type variable in the definiens but not in the constant's type (`X = !x:A. !y. x = y`), instantiated at `:one` and `:bool` to derive a contradiction. HOL88 also omitted the check that right-hand-side variables appear on the left. Isabelle accepted circular overloaded definitions: Obua found this in 2005, and Kunčar found a subtler case in 2015, which led Kunčar and Popescu to rebuild the definitional foundation.
4. **Matching/instantiation.** HOL Light, Feb 2001: `type_match` (in `basics.ml`, outside the kernel) accepted inconsistent assignments such as `[num/A; bool/A]`. Harrison logged it as a bug, but it is not among the three soundness bugs Bernstein counts. [INFERENCE] The kernel's own checks contained it, which is the LCF architecture working as intended.
5. **Complex type theory features.** Rocq's guard, universe, module and VM bugs (§7); Lean's nested inductives and projections (CVE-2026-72844, as reported in news coverage).
6. **Bypassing the kernel.** Isabelle 2025: normalisation by evaluation "bypasses the proof kernel" (Paulson). Lean `native_decide` / `Lean.trustCompiler`, now one axiom per native computation. Isabelle's multithreaded "promises" let later proofs proceed on a looping proof (Paulson).
7. **Presentation.** Pollack-inconsistency: the printer shows something the parser would read differently (Wiedijk, UITP 2010), and users can reconfigure the parser to read "False" as "True" (Isabelle mailing list discussion of HOL Zero). Bernstein notes that user-interface vulnerabilities "can have the same important effect of misleading a user as to what has been proven", citing Adams 2016.

Takeaways: a minimal HOL kernel with de Bruijn binders removes class 1. Class 2 is avoided by keeping fast paths *conservative*. Class 3 needs a small, literature-backed set of definitional side conditions. Class 5 is avoided by not putting inductive types, universes, modules or a reduction engine in the kernel. Class 6 is avoided by having no oracle that does not appear in the theorem's tag. Class 7 is a requirement on the CNL printer.

### 10. Proof export formats for independent checking

- **OpenTheory article format** (Hurd; standard since 2007, v6). A UTF-8 text file of commands for a stack-based virtual machine with a dictionary. Reading an article produces an *import set Γ of assumptions* and an *export set Δ of theorems*, and "the theory Γ ⊳ Δ … consists of a proof that the theorems in Δ logically derive from the assumptions in Γ". The commands include `refl`, `trans`, `appThm` (MK_COMB), `absThm` (ABS), `betaConv`, `assume`, `eqMp`, `deductAntisym`, `subst` (INST and INST_TYPE combined), `axiom`, `defineConst`, `defineConstList`, `defineTypeOp`, and `thm`. Constants and type operators are equal only if they have the same name *and* the same definition (or are both external), which handles the "same name, different meaning" hazard. Readers and writers exist for HOL Light, HOL4 and ProofPower; the `opentheory` tool processes packages; Abrahamsson's verified OpenTheory checker runs on CakeML. **Γ ⊳ Δ is exactly our "argument with explicit premises" shape.**
- **Common HOL proof modules** (Adams): an exporter for HOL Light with about 55% runtime overhead, and importers for HOL Light and HOL Zero. It was used for the Flyspeck audit.
- **Lean NDJSON export** (`lean4export`, now in core): consumed by nanoda, lean4lean, con-leche/con-ron and comparator. It shows that a format serving many checkers must be versioned and include negative tests.
- **Dedukti**: a universal target via encodings, at the cost of trusting the encoding and the rewrite system.
- **MM0**: the MM0 tooling translates to and from OpenTheory, so an OpenTheory export also opens a path to MM0-based checking.

### 11. Tracking axiom and premise dependencies per theorem

Existing systems use three mechanisms:
- **Hypotheses in the sequent (all HOL systems).** `Γ ⊢ p` records exactly the undischarged assumptions. It is precise and kernel-maintained, because every rule computes Γ (union in TRANS/MK_COMB/EQ_MP; removal in DEDUCT_ANTISYM_RULE).
- **Tags/oracle sets carried in the theorem (HOL4 `Tag`, Isabelle derivation `oracles`).** These are unioned by every rule. HOL4 tracks axioms *and* oracles; Isabelle tracks oracles, and full dependencies if proof terms are on.
- **Post-hoc graph traversal (Lean `#print axioms`, Rocq `Print Assumptions`).** These walk the constants a proof term uses. They are precise only if every way to inject a declaration is visible to the traversal. Rocq's unfixed critical bugs (§7) show how that fails.

Global axiom lists (HOL Light `axioms()`) say what the *theory* assumes, not what a *theorem* depends on. Kernel-carried sets are the most robust option, because the information flows through the same code path that creates theorems.

Two distinctions matter for the Kant project. First, **used vs. needed**: a derivation's dependency set is an upper bound, and showing that a premise is *necessary* needs a countermodel (goal e). Second, **definitions vs. assumptions**: definitions cannot introduce inconsistency (Paulson: a wrong definition makes theorems mean something else, "but you will not be able to prove 1 = 0"), but they do carry *meaning*. A theorem's report should therefore list (i) premises/postulates used, (ii) oracles (should be empty), and (iii) the transitive definitions its *statement* mentions, which are what an auditor must read (Adams' Flyspeck audit did exactly this).

### 12. Rust implementations and Rust-specific design

**Existing Rust kernels.** Mature: **nanoda** (Lean 4 checker, about 5k LOC verification logic, multi-threaded, hash-consed DAG); **con-ron** (refinement-proven port of con-leche via Aeneas, per-constructor arenas, `u32` handles); **mizar-rs** (Mizar checker; found real Mizar bugs). Experimental or low adoption, judging by their crates.io/GitHub pages, which I have not reviewed: `isabelle-rs` (an "Isabelle/Pure-inspired LCF kernel" with oracle tracking), `MiniLean4` (a teaching kernel with a book), `logicaffeine-kernel` (CoC with inductives). I found no mature Rust implementation of a HOL Light-style LCF kernel, so we would be writing the first serious one. That is a risk, but an adaptation of 400 well-understood lines is a small one.

**Term representation.**
- *Named (HOL Light):* simple printing, but needs α-equivalence, capture-avoiding substitution and renaming in type instantiation, which is the historically dominant bug source.
- *Pure de Bruijn:* α-equivalence is structural equality, but every operation under binders must shift indices correctly. Coq's "missing lift" bugs show the risk when terms carry many binder forms (let, fix, match).
- *Locally nameless (Isabelle, Lean):* bound variables are `Bound(i)` indices and free variables are named and typed. Opening a binder replaces `Bound(0)` with a fresh free variable. With only one binder (`λ`) in HOL, index bookkeeping lives in roughly three functions (`instantiate`, `abstract`, `lift`), all of which can be property-tested exhaustively. With type instantiation, `λx:α. y:bool` cannot capture after `α := bool`, because the bound variable has no name. This removes the 2003 `inst` bug class.

**Sharing and hash-consing.**
- `Arc<TermNode>`, with each node caching its type, hash, a loose-bound-variable bound (`u32`, saturating or checked) and a has-free-vars flag, is the simplest thread-safe design. Use `Rc` only if the kernel is single-threaded forever; parallel checking (nanoda's `num_threads`) argues for `Arc`.
- Global hash-consing (an interner of weak references, or an arena with `u32` handles as in nanoda/con-ron) gives O(1) equality and big memory savings. However, **pointer equality may only be used to conclude "equal", never "different"**, unless the interner is provably total, i.e. every node in existence was created through it. Paulson's LCF bug is the cautionary tale.
- Arena handles plus a mutable arena complicate the LCF boundary: a `Thm` holding `u32` handles is only meaningful relative to one arena. Tie each `Thm` to its arena or theory generation at the type level (a branded lifetime or an `Arc<Theory>` identity check), or a theorem from one context can be replayed in another. Isabelle checks that a theorem's theory certificate is compatible; OpenTheory compares constants by name and definition. Start with `Arc` nodes plus an optional interner, and move to arenas only if profiling demands it.

**Enforcing LCF in Rust.**
- Put the kernel in its own crate, with `pub struct Thm { hyps: HypSet, concl: Term, deps: DepSet }` and *private* fields. The only constructors are the primitive rules, `define_const`, `define_type` and a logged `postulate`.
- Do not derive or implement `Default`, `serde::Deserialize`, `From<…>` or any builder for `Thm`. Deserialisation of proofs must go through replay of the primitive rules, never through constructing `Thm` from bytes.
- `Clone` is sound (theorems are reusable) and cheap with `Arc`.
- Put `#![forbid(unsafe_code)]` in the kernel crate and `unsafe_code = "deny"` in workspace lints. Rust privacy cannot stop `unsafe { transmute }` in another crate; the realistic threat is accidental misuse, and the export plus independent checker covers the malicious case.
- Avoid interior mutability in `Term`/`Thm` (`Cell`, `RefCell`, `Mutex` fields). HOL Light suffered from mutable OCaml strings in names, which HOL Zero fixed by copying.
- Keep the signature (constant and type tables) append-only and owned by the kernel. A name may never be redefined. Constants should carry a unique definition identity, not just a string.
- Recursion depth: deeply nested terms overflow the stack, and a Rust stack overflow aborts the process. That is a denial of service, not unsoundness, but use explicit work stacks in `instantiate`/`abstract`/`type_of`, or run checking on threads with a large stack (nanoda defaults to 32 MB per worker).
- Turn on `overflow-checks = true` in the release profile for the kernel crate, and enable clippy `cast_possible_truncation`/`arithmetic_side_effects` there (the lesson of Lean's 2018 "silent overflow" and 2026 truncation bugs).
- Use custom `PartialEq/Eq/Hash/Ord` on terms that ignore binder display names. A derived `PartialEq` that compares names is *incomplete* (it rejects valid steps), not unsound, but it would be an endless source of confusing failures. Hypothesis sets should be `BTreeSet`/sorted vectors under this α-invariant order, matching HOL Light's `term_union` with `alphaorder`.

**Verification options for the Rust kernel itself.** con-ron demonstrates a path: write a Lean (or HOL) model of the kernel, prove it sound, then relate the Rust code to it via Aeneas. For a 1–2k-line HOL kernel this is feasible later. Alternatively, rely on export to Candle's verified OpenTheory checker, which needs no proof work from us.

### 13. Choice of kernel logic: HOL vs dependent type theory vs first-order set theory

What the Kant project needs from the logic: (a) quantification over *maxims*, *actions*, *ends* and *agents*, and over *properties of maxims* ("a maxim such that you can at the same time will that it become a universal law", *Groundwork* 4:421). Universalizability quantifies over maxims and over the willing of states of affairs, which is naturally higher-order. (b) Modal and deontic operators (possibility of a world in which a maxim is universal law; contradiction in conception vs in will), possibly several interacting modalities. (c) Explicit premise sets and countermodels. (d) A kernel small enough for us to own the soundness burden. (e) A readable surface language.

| Criterion | Classical HOL (HOL Light-style) | Dependent type theory (Lean/Rocq-style) | First-order set theory (Metamath/Mizar-style) |
|---|---|---|---|
| Kernel size | about 400–1,500 lines; 10 rules + 2 definitional principles | 5k (nanoda) to 10k+ lines; inductives, universes, conversion | tiny verifier (MM0: 730 lines of C), but the logic lives in axiom files |
| Bug history | few kernel bugs; nearly all renaming- or definition-related | dozens (Rocq critical-bugs list; 23 Lean reports) | Metamath 9, Mizar 7 |
| Modal/deontic embedding | shallow semantic embedding is standard and proved faithful (Benzmüller–Paulson); many deontic logics already embedded (SDL, Carmo–Jones DDL, Åqvist E) | possible (worlds as a type), but proof-relevance and universes add noise | worlds and accessibility as sets; no λ, so every operator is a defined class; verbose |
| Higher-order quantification over maxims/properties | native | native | via sets (comprehension); fine but verbose |
| Countermodels as kernel theorems | yes: instantiate parameters with definitions over finite types | yes | yes, as set-theoretic models |
| Independent verified checker | Candle (machine-code-level), verified OpenTheory checker | lean4lean (partial), con-leche (consistency proof), MetaRocq (idealized) | MM0 (aiming at x86-level) |
| Datatypes/recursion | derived definitional packages, outside the kernel | in the kernel | derived from set theory |
| CNL readability | terms are just typed predicates and functions; easy to verbalize | dependent types and universe levels are hard to verbalize | untyped sets make agent/action sorting a user burden |

Dependent type theory's advantages (proofs as data, propositions-as-types for constructive reading, strong automation ecosystems) matter little for a classical moral argument, while its kernel complexity is precisely where the bugs live. First-order set theory has the smallest checkers, but every modal operator, sort and function becomes a set-theoretic encoding, which works against both readability and our layered logic. HOL gives typed sorts (`agent`, `action`, `maxim`, `world`) for free, λ-abstraction for "the property of being a maxim such that…", and a semantics-preserving route to modal and deontic logics with no kernel changes. Two existing results support it: Benzmüller and Paulson prove the embedding of quantified multimodal logic in simple type theory sound and complete, and Fuenmayor and Benzmüller formalized Gewirth's PGC, with alethic and dyadic deontic modalities and indexicals, in Isabelle/HOL. Singh's *Automated Kantian Ethics* (KI 2022) formalized the FUL in Isabelle/HOL using Carmo and Jones' DDL, which is direct prior art for HOL as the right level.

Choices within HOL:
- **Polymorphism:** keep HOL Light's rank-1 type variables. Generic modal operators over an arbitrary world type `ω` need them, and INST_TYPE is a small, well-understood rule.
- **Axioms:** keep the three as *named, tracked* postulates rather than silently built in. Most Kant results should need neither choice nor infinity; reporting "uses SELECT_AX" is then informative (classicality via Diaconescu). If we want classical logic without choice, an excluded-middle axiom suffices for propositional classical reasoning, but HOL Light derives EM *from* ε. Decide which presentation users see (see Open questions).
- **Deep vs. shallow embedding:** shallow for doing the ethics. Add a deep embedding (syntax of the deontic logic as a HOL datatype, plus a semantics function) when we need metatheorems such as "this premise set is consistent in all KD frames" or "FUL and FH are inter-derivable in logic L but not in L′".

## Recommendations

Ordered by priority.

1. **Kernel logic = HOL Light's logic, exactly.** Polymorphic simple type theory with `bool`, `ind` and `→`; constants `=` and `ε`; the 10 primitive rules; `define_const` (closed RHS, type variables ⊆ the constant's type variables, fresh name) and `define_type` (closed predicate, hypothesis-free non-emptiness theorem, fresh names); and the three axioms as named postulates. *Tradeoff:* we give up constructive readings and proof-relevant objects. In return we get the smallest well-studied kernel, a soundness proof of the logic with definitions (Kumar et al.), and direct compatibility with OpenTheory and therefore Candle's verified checker. Deviate only with a written justification and a matching OpenTheory encoding.

2. **Rust kernel crate with a minimal API**, roughly:
   ```rust
   // crate `kernel`, #![forbid(unsafe_code)]
   pub struct Thm { hyps: HypSet, concl: Term, deps: Deps }   // fields private; no Default/Deserialize
   pub struct Deps { postulates: BTreeSet<PostulateId>, oracles: BTreeSet<OracleId> }
   impl Thm {
       pub fn hyps(&self) -> &HypSet; pub fn concl(&self) -> &Term; pub fn deps(&self) -> &Deps;
   }
   pub fn refl(t: &Term) -> Result<Thm>;            pub fn trans(a: &Thm, b: &Thm) -> Result<Thm>;
   pub fn mk_comb(a: &Thm, b: &Thm) -> Result<Thm>; pub fn abs(v: &Var, a: &Thm) -> Result<Thm>;
   pub fn beta(t: &Term) -> Result<Thm>;            pub fn assume(p: &Term) -> Result<Thm>;
   pub fn eq_mp(a: &Thm, b: &Thm) -> Result<Thm>;   pub fn deduct_antisym(a: &Thm, b: &Thm) -> Result<Thm>;
   pub fn inst(s: &Subst, a: &Thm) -> Result<Thm>;  pub fn inst_type(s: &TySubst, a: &Thm) -> Result<Thm>;
   impl Theory { pub fn define_const(..) -> Result<Thm>; pub fn define_type(..) -> Result<(Thm, Thm)>;
                 pub fn postulate(&mut self, name, p: &Term) -> Result<Thm>; }
   ```
   Every rule unions `deps` and emits one trace record (see 4). Terms are locally nameless with `Arc` nodes and cached type, hash, loose-bound-variable bound and free-variable flag; checked arithmetic; α-invariant `Eq/Ord/Hash`. Target: under 1,500 lines of kernel code, excluding the trace writer. *Tradeoff:* `Arc` costs more than an arena, but it is simpler to audit, and arenas complicate the LCF boundary.

3. **Premises: hypotheses first, postulates second.** In the language, an *argument* is a block of named premises over declared vocabulary (sorts become types, terms become free variables/parameters). Proofs run under `ASSUME`d premises, so a theorem reports `{P1, P3} ⊢ C` exactly. Exporting the argument discharges the premises into `⊢ P1 ∧ P3 ⇒ C` and generalizes the parameters. Global `postulate`s are reserved for genuinely global commitments (e.g. classical choice) and are tracked in `deps`. "Sorry"/admitted steps become an oracle that blocks the "verified" status. Report for every theorem: premises used (Γ and postulates), oracles, and the definitions mentioned in its statement. *Tradeoff:* hypothesis sets grow large in long proofs. HOL Light handles this with sorted lists and alpha-ordering, which is adequate at our scale.

4. **Proof trace export from day one,** in two formats. (a) Our own line-oriented trace, one record per primitive step, carrying stable IDs for terms and theorems. (b) An **OpenTheory article** writer, so `opentheory`, HOL4/HOL Light importers and Abrahamsson's verified checker can re-check our results, with Γ ⊳ Δ mirroring premises ⊳ conclusions. Write a second, deliberately different checker for (a), possibly in another language or as an OpenTheory consumer, and run both in CI on every theorem. Keep a corpus of must-reject proofs (a mini "kernel arena") covering each historical bug class from §9. *Tradeoff:* trace logging costs time (Common HOL measured about 55% overhead), so make it switchable for interactive use but mandatory for "verified" status.

5. **Countermodels as kernel-checked independence theorems (goal e).** Use an untrusted finite model finder (our own, or exported problems for Nitpick/Nunchaku-style tools) to *find* a model. Then *certify* it in the kernel: define finite types (2–4 worlds, agents, maxims) with `define_type`, define the parameters, prove the remaining premises, and prove `¬C`. The output is a theorem `⊢ ¬(∀params. Γ∖{P} ⇒ C)`, with its own dependency report (which should be empty). This turns "minimal assumption sets" into checked artefacts. *Tradeoff:* proving finite-model facts needs decent automation (enumeration over finite types, a simplifier). Budget for a small decision procedure for finite domains, outside the kernel.

6. **Modal/deontic layer as a definitional library (shallow embedding)**, starting with a world type and box/diamond over an accessibility relation, then SDL and a dyadic deontic logic (coordinate with DeonticResearch). Add a deep embedding only for metatheory. No kernel changes.

7. **CNL printer as part of the trusted presentation path.** Require Pollack-consistency: `parse(print(t)) == t`, property-tested. Use no user-redefinable notation for logical constants (as in HOL Zero). For every verified theorem, also offer a canonical "raw" rendering, so a reader can audit the statement independently of the CNL rendering.

8. **Defensive engineering for the kernel crate:** fuzz the primitive rules with random well-typed and ill-typed inputs; check property-based invariants (`type_of` of every theorem's concl is `bool`; hypotheses are boolean; INST/INST_TYPE commute with `type_of`); `overflow-checks`; Miri in CI; clippy cast lints; no recursion deeper than an explicit limit. Later (lower priority), a Lean/HOL4 model of the kernel plus Aeneas refinement, following con-ron.

9. **Defer the argumentation layer's computational needs.** Dung/ASPIC+ semantics are finite combinatorics definable in HOL. If evaluation by inference is too slow, first build a proof-producing evaluator outside the kernel. Add a kernel computation rule only with a soundness argument as strong as Candle's.

## Open questions

- **Choice and classicality in the user-facing story.** HOL Light's classical logic comes from ε via Diaconescu. Should we (a) keep ε plus `SELECT_AX` for OpenTheory compatibility and report its use, or (b) take excluded middle as the axiom and leave out ε? Option (b) breaks exact OpenTheory compatibility unless EM is exported as an assumption. Kantians may also care whether results hold intuitionistically. A derivation of FUL that uses no `SELECT_AX` is a more interesting fact.
- **Is `ind` / `INFINITY_AX` needed at all?** Probably not for the Kant milestone. Dropping it lets Harrison's HOL ⊢ Con(HOL − {∞}) style argument apply directly, but every OpenTheory import of the standard library would then carry it as an assumption.
- **Hypotheses vs. locales.** Should "an argument with premises" be a kernel concept, or only a library convention (discharged implications under ∀-closure)? A kernel concept gives better reports but enlarges the kernel. A convention keeps the kernel minimal, but the report has to be recovered from Γ.
- **Granularity of dependency reports.** Should conjunctive premises be split so that the report says "used only the first half of P2"? This affects how premises are stated in the CNL.
- **How far to trust model finders.** Certifying finite countermodels in-kernel is clean, but some independence results may need infinite models (e.g. infinitely many agents). Decide whether such cases need a deep embedding with a semantic argument.
- **Second checker language.** A second Rust checker shares compiler and runtime risk with the first (con-ron's motivation was exactly the opposite pairing). OpenTheory→Candle avoids this but depends on CakeML tooling being maintained. This is untested for our use; [INFERENCE] the opentheory tool and Candle's checker should accept articles written by a new producer, but nobody has demonstrated it.
- **Contested:** the 2026 surge of AI-found bugs (HOL4: about 14 reports in 2026 in Bernstein's list; Isabelle: several in Sept–Nov 2026) suggests that small LCF kernels are less "obviously correct" than folklore claims. I did not inspect these HOL4/Isabelle reports individually, so their causes are not classified here.

## Sources

- Harrison, *HOL Light: an overview*, TPHOLs 2009 — https://www.cl.cam.ac.uk/~jrh13/papers/hollight.pdf
- Harrison, *Towards self-verification of HOL Light*, IJCAR 2006 — https://www.cl.cam.ac.uk/~jrh13/papers/holhol.pdf
- HOL Light kernel source `fusion.ml` — https://raw.githubusercontent.com/jrh13/hol-light/master/fusion.ml
- HOL Light `CHANGES` (1996, 2001, 2003 soundness entries) — https://raw.githubusercontent.com/jrh13/hol-light/master/CHANGES
- HOL Light Reference Manual — https://hol-light.github.io/references/reference.pdf
- Candle project page — https://cakeml.org/candle
- Abrahamsson, Myreen, Kumar, Sewell, *Candle: A Verified Implementation of HOL Light (Extended Version)*, JAR 69:32 (2025) — https://link.springer.com/article/10.1007/s10817-025-09743-8
- *Candle*, ITP 2022 — https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ITP.2022.3
- *Fast, Verified Computation for HOL ITPs*, JAR 2025 — https://link.springer.com/article/10.1007/s10817-025-09719-8
- Kumar, Arthan, Myreen, Owens, *HOL with Definitions: Semantics, Soundness, and a Verified Implementation*, ITP 2014 — https://www.cse.chalmers.se/~myreen/itp14.pdf
- Abrahamsson, *A Verified Proof Checker for Higher-Order Logic*, JLAMP 2020 — https://cakeml.org/jlamp20.pdf (linked from the Candle page; not read)
- Abrahamsson, *A Verified Theorem Prover for Higher-Order Logic* (thesis, Chalmers) — https://research.chalmers.se/publication/532951/file/532951_Fulltext.pdf
- HOL4 `Tag.sml` — https://raw.githubusercontent.com/HOL-Theorem-Prover/HOL/develop/src/prekernel/Tag.sml
- Isabelle `thm.ML` — https://github.com/isabelle-prover/mirror-isabelle/blob/master/src/Pure/thm.ML ; `term.ML` — https://raw.githubusercontent.com/isabelle-prover/mirror-isabelle/master/src/Pure/term.ML
- Isabelle/Isar Reference Manual (Pure framework) — https://www.cl.cam.ac.uk/research/hvg/Isabelle/dist/Isabelle2026/doc/isar-ref.pdf
- Nipkow, Roßkopf, *A Formalization and Proof Checker for Isabelle's Metalogic*, JAR — https://link.springer.com/article/10.1007/s10817-022-09648-w (abstract seen via search only)
- Adams, *Proof Auditing Formalised Mathematics*, JFR 9(1) 2016 — http://www.proof-technologies.com/flyspeck/qed_paper.pdf ; https://jfr.unibo.it/article/view/4576
- Adams, *The Common HOL Platform* — https://arxiv.org/abs/1507.08718
- HOL Zero primitives (Prooftoys) — https://prooftoys.org/hol-zero/
- Wiedijk, *Pollack-inconsistency*, UITP 2010 — https://www.cs.ru.nl/F.Wiedijk/pubs/rap.pdf
- Carneiro, *Metamath Zero: The Cartesian Theorem Prover* — https://arxiv.org/abs/1910.10703
- Carneiro, *Metamath Zero — or: How to verify a verifier* (FoMM 2020 slides) — https://www.andrew.cmu.edu/user/avigad/meetings/fomm2020/slides/fomm_carneiro.pdf
- Carneiro, MM0 thesis — https://digama0.github.io/mm0/thesis.pdf
- Carneiro, *Reimplementing Mizar in Rust*, ITP 2023 — https://arxiv.org/abs/2304.08391 ; https://github.com/digama0/mizar-rs
- Carneiro, *Lean4Lean: Verifying a Typechecker for Lean, in Lean* — https://arxiv.org/abs/2403.14064
- Lean reference manual, *Validating a Lean Proof* — https://lean-lang.org/doc/reference/latest/ValidatingProofs
- lean4export (NDJSON export) — https://github.com/leanprover/lean4export
- nanoda_lib — https://github.com/ammkrn/nanoda_lib
- con-ron — https://github.com/leanprover/con-ron ; con-leche — https://github.com/leanprover/con-leche (linked; not read)
- Lean Kernel Arena — https://arena.lean-lang.org/checker/nanoda
- Lean Zulip, *Soundness bug: hasLooseBVars is not conservative* (2025) — https://leanprover-community.github.io/archive/stream/270676-lean4/topic/Soundness.20bug.3A.20hasLooseBVars.20is.20not.20conservative.html
- de Moura, *Who Watches the Provers?* (2026) — https://leodemoura.github.io/blog/2026-3-16-who-watches-the-provers/
- Stérin, *In search of falsehood* (2026) — https://tristan.st/blog/in_search_of_falsehood
- Bernstein, *False computer-checked proofs* — https://cr.yp.to/proofs/falseccp.html
- Paulson, *Broken proofs and broken provers* (2026) — https://lawrencecpaulson.github.io/2026/01/15/Broken_proofs.html
- Rocq critical bugs list — https://github.com/rocq-prover/rocq/blob/master/dev/doc/critical-bugs.md
- News report on Rocq and Lean 4 kernel bugs (CVE-2026-72844) — https://freenode.net/article/rocq-and-lean-4-kernel-bugs-let-checked-proofs-of-false-through (search snippet only)
- MetaRocq project — https://metacoq.github.io/ ; *Coq Coq Correct!* POPL 2020 — https://dl.acm.org/doi/10.1145/3371076
- OpenTheory project — http://www.gilith.com/opentheory/ ; article format — https://www.gilith.com/opentheory/article.html
- Hurd, *The OpenTheory Standard Theory Library*, NFM 2011 — https://www.gilith.com/papers/stdlib.pdf
- Thiré, *Sharing a Library between Proof Assistants: Reaching out to the HOL Family* — https://arxiv.org/abs/1807.01873
- Lambdapi — https://lambdapi.readthedocs.io/en/latest/about.html ; Dedukti — https://github.com/Deducteam/Dedukti
- Benzmüller, Paulson, *Quantified Multimodal Logics in Simple Type Theory* — https://arxiv.org/abs/0905.2435
- Fuenmayor, Benzmüller, *Harnessing Higher-Order (Meta-)Logic to Represent and Reason with Complex Ethical Theories* — https://arxiv.org/abs/1903.09818 ; AFP entry — https://devel.isa-afp.org/entries/GewirthPGCProof.html
- Benzmüller, Farjami, Parent, *Faithful Semantical Embedding of a Dyadic Deontic Logic in HOL* — https://arxiv.org/html/1802.08454v2
- *First Experiments with a Flexible Infrastructure for Normative Reasoning* (SDL and DDL in HOL) — https://arxiv.org/pdf/1804.02929
- Benzmüller, Farjami, Parent, *Åqvist's Dyadic Deontic Logic E in HOL* — https://easychair.org/publications/preprint/8Z4z/open
- Singh, *Automated Kantian Ethics: A Faithful Implementation*, KI 2022 — https://arxiv.org/abs/2207.10152 ; https://github.com/lsingh123/automatedkantianethics
- Rust crates seen but not reviewed: isabelle-rs — https://crates.io/crates/isabelle-rs ; MiniLean4 — https://github.com/h5i-dev/MiniLean4 ; logicaffeine-kernel — https://crates.io/crates/logicaffeine-kernel
- Isabelle users list, *soundness of Isabelle/HOL* (parser reconfiguration; HOL Zero) — https://isabelle.systems/zulip-archive/stream/336180-Archive-Mirror.3A-Isabelle-Users-Mailing-List/topic/.5Bisabelle.5D.20soundness.20of.20Isabelle.2FHOL.html
