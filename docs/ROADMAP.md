# Roadmap

Single source of truth for "what next". Milestones run in order unless noted. Each task is small enough for one session. Tick tasks (`[x]`) in the same commit that completes them, and log the work in [`PROGRESS.md`](PROGRESS.md).

## Current focus

**Milestone R: Research.** The six surveys are being written (see below). After they land, they get synthesized into a revised plan for M1–M10. This roadmap is a **draft** until R7 is done. M0 is done.

---

## R. Research (in progress)

Surveys go in [`research/`](research/). Each one ends with recommendations and sources.

- [ ] R1. Trusted kernels: HOL Light, Candle, Metamath/MM0, Lean kernel, Rust kernels, soundness bug histories, proof export → `research/01-trusted-kernels.md`
- [ ] R2. Controlled natural languages: ForTheL/Naproche, ACE, Isar/Mizar, GF, Catala, Logical English, Rust parser options, draft syntax → `research/02-controlled-natural-language.md`
- [ ] R3. Modal/deontic logics: SDL and its paradoxes, Carmo–Jones DDL, Åqvist E, I/O logic, STIT, HOL embeddings (LogiKEy), model finding → `research/03-modal-deontic-logics.md`
- [ ] R4. Argumentation theory: Dung, ASPIC+, ABA, Carneades, value-based AFs, Walton schemes, AIF → `research/04-argumentation-theory.md`
- [ ] R5. Kant scholarship: structure of the Groundwork with Ak citations, interpretations of the contradiction tests, formula equivalence, GW III, draft premise catalog → `research/05-kant-categorical-imperative.md`
- [ ] R6. Prior formalizations: Singh 2022, Benzmüller/Fuenmayor, Kroy, Gensler, computational metaphysics, methodology → `research/06-prior-formalizations.md`
- [ ] R7. Synthesis: revise this roadmap, confirm or amend ADRs 0002–0004, and write the kernel-logic ADR

## M0. Workspace & CI (done 2026-12-01)

- [x] Pin the Rust toolchain in `rust-toolchain.toml` (`1.99.0`, with rustfmt and clippy)
- [x] Cargo workspace with `crates/kernel` (`fr-kernel`: no dependencies, `unsafe_code = "forbid"` workspace-wide). The other crates (`syntax`, `elab`, `cli`) get added when their milestones start, not as empty shells.
- [x] GitHub Actions (`.github/workflows/ci.yml`) running `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test`
- [x] Kernel line budget check, `scripts/kernel-budget.sh` (2,000 non-blank, non-comment lines in `crates/kernel/src`), run in CI

## M1. Trusted kernel (L0)

The logic depends on R1/R7. The working assumption is HOL-style simple type theory.
- [ ] Types, terms, and type checking (choose a term representation per R1)
- [ ] Primitive inference rules; an opaque `Thm` with hypothesis and premise-dependency sets
- [ ] Definitional extension (constants and types) with the standard side conditions
- [ ] Adversarial test suite: every rule's side conditions have tests that *must fail*
- [ ] Proof export to an independent checker (format per R1)

## M2. Core library (L1)

- [ ] Connectives, quantifiers, equality, and derived rules
- [ ] Basic tactics/automation (untrusted, they call the kernel)
- [ ] Sets, finite structures, and the naturals as needed

## M3. Controlled-English surface (v0)

- [ ] Grammar spec (`docs/language/grammar.md`) per R2
- [ ] Lexicon/vocabulary declarations
- [ ] Parser that reports ambiguity as an error listing the readings
- [ ] Elaboration into kernel terms
- [ ] Pretty-printer from formulas back to controlled English (round-trip tests)
- [ ] Declarative proof steps (`assume`, `hence`, `by`)

## M4. Assumption audit & countermodels

- [ ] `audit` command: list the premises each claim depends on
- [ ] Finite model finder (SAT-backed, untrusted) for countermodels and consistency witnesses
- [ ] Minimal-premise-set search: for each premise, find a countermodel without it or prove it's needed

## M5. Intensional logics (L2)

- [ ] Modal logic K–S5 as a shallow embedding over possible worlds
- [ ] SDL plus regression tests for its paradoxes (Ross, Chisholm, good Samaritan)
- [ ] A dyadic deontic logic able to handle contrary-to-duty cases (choice per R3)
- [ ] Theory of agents, actions, maxims, ends, and universalization

## M6. Kant I: premise catalog & FUL derivation

- [ ] `docs/kant/premises.md`: every premise with an Ak citation and its interpretation
- [ ] Derive FUL from the Groundwork II premises (4:420–421)
- [ ] Consistency witness for the premise set; minimal premise set with countermodels

## M7. Kant II: contradiction tests and the four examples

- [ ] Formalize contradiction in conception and contradiction in will (4:424) under at least the logical, teleological, and practical readings
- [ ] The four examples (4:421–423) under each reading; record which readings give Kant's verdicts

## M8. Kant III: equivalence of the formulas

- [ ] FUL ⇔ Humanity ⇔ Autonomy ⇔ Kingdom of Ends (4:436) under explicit bridging premises, with countermodels for each bridge

## M9. Kant IV: Groundwork III

- [ ] The reciprocity thesis (4:446–447), the freedom argument, and the alleged circle (4:450); state precisely where the argument needs extra premises

## M10. Argumentation layer (L3)

- [ ] Abstract argumentation frameworks and semantics (per R4)
- [ ] Structured arguments where strict steps are kernel theorems
- [ ] Objections and replies in the controlled English; dialectical status reports
