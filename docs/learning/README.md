# Learning track: the logic behind Canon

A curriculum for the project owner, taught Socratically by an agent using the `socratic-tutor` skill. It is one continuous course with no sessions or schedule: do a few questions or a long stretch, whenever you like. The goal is to understand every layer of Canon well enough to review and extend it, not only use it.

Progress, levels and notes live in [`LOG.md`](LOG.md). Agents remember nothing between conversations, so the log is the tutor's memory.

## How it runs

- **Pick up:** say "tutor me" (or "resume"). The tutor reads `LOG.md` and continues from **Next**, mid-topic if that is where you stopped.
- **The loop:** one question at a time on the current subskill, with unannounced review questions on earlier subskills mixed in (spaced review; a failed review lowers the level). Short explanations only for material you cannot derive yourself.
- **Stop anytime:** just stop. The tutor saves to `LOG.md` and commits after every level change and every few exchanges, so at most the last few answers are lost. "save state" forces a save.

Levels: `0` unaware, `1` heard of it, `2` can follow along, `3` can do with help, `4` can do independently, `5` can teach it and handle edge cases. A level goes up only after two independent checks, one of them unprompted recall. **Target: 4 on every subskill**, and 5 on the starred ones (★), because they are the ones a contributor to Canon must be able to defend.

Each subskill ends with a **Canon exercise**: something you do in this repository (write a `.cn` file, explain a function, break a test). Reaching level 4 requires passing it. Your exercise files go in [`exercises/`](exercises/).

## Map

```mermaid
flowchart LR
  U1[U1 Classical logic] --> U2[U2 Proof assistants]
  U1 --> U4[U4 Defeasible reasoning]
  U2 --> U3[U3 Automation and audit]
  U1 --> U5[U5 Modal logic and language]
  U2 --> U5
```

Order: U1, then U2, then U3, U4 and U5 in any order. Within a unit, top to bottom. The tutor may interleave units for review.

## U1. Classical logic

| # | Subskill | Covers | In Canon | Reading |
|---|---|---|---|---|
| 1.1 ★ | Arguments | validity vs soundness vs truth, entailment, consistency, counterexamples, why inconsistent premises prove everything | [tutorial step 1](../TUTORIAL.md), `examples/corpus/e4a-barber.cn` | forall x ch. 1–3 |
| 1.2 | Propositional logic | connectives, truth tables, the material conditional, tautology, equivalence, normal forms | `Logic::eval`, `Logic::taut` in `crates/logic` | forall x Part II |
| 1.3 ★ | Natural deduction | introduction and elimination rules, assumptions and discharge, derived rules | `crates/logic/src/lib.rs` (CONJ, MP, DISCH, …) | forall x Part IV; SEP *Natural Deduction* |
| 1.4 ★ | First-order logic | quantifiers, scope, free and bound variables, English → formula, structures and models | `examples/corpus/c1-fatalism-readings.cn`, the English echo | forall x Parts V–VI |
| 1.5 | Metatheory | soundness, completeness, compactness, decidability, finite vs infinite models; why "not shown necessary" is weaker than "unnecessary" | `canon_audit::necessity`, ADR 0006 | Open Logic, *Sets, Logic, Computation* |
| 1.6 | Classical vs intuitionistic | excluded middle, double negation, proof by contradiction, what "constructive" buys | ADR 0012, `crates/logic/src/intuit.rs` | SEP *Intuitionistic Logic* §1–3 |

Exercises: 1.1 write a valid-but-unsound argument and an invalid one with true premises as `.cn` files, and predict the report before running `canon check`. 1.3 derive `A ==> C` from `A ==> B` and `B ==> C` on paper, then find the same steps in a kernel proof. 1.4 write a sentence with a scope ambiguity, encode both readings, and get INTERPRETATION-SENSITIVE.

## U2. How a proof assistant works (the trusted base)

| # | Subskill | Covers | In Canon | Reading |
|---|---|---|---|---|
| 2.1 ★ | Lambda calculus | abstraction, application, β-reduction, α-equivalence, capture-avoiding substitution, de Bruijn indices, locally nameless | `crates/kernel/src/term.rs`, [kernel spec §2](../kernel/spec.md) | SEP *The Lambda Calculus* §1–2 |
| 2.2 ★ | Simple type theory (HOL) | types, `bool`, everything as functions, polymorphism, connectives defined from equality | `crates/logic/src/lib.rs`, kernel spec §1 | SEP *Church's Type Theory*; Harrison, *HOL Light Tutorial* |
| 2.3 ★ | LCF architecture | the abstract `Thm`, the 10 primitive rules, hypotheses and postulates, the de Bruijn criterion, what "trusted" means | `crates/kernel/src/thm.rs`, kernel spec §3–4, ADRs 0002, 0005, [research 01](../research/01-trusted-kernels.md) | research 01 |
| 2.4 | Definitions | definitional vs axiomatic extension, conservativity, why each side condition exists | kernel spec §5, `crates/kernel/tests/rules.rs` | research 01 §9 (historic soundness bugs) |
| 2.5 | Rust for reading the kernel | enums, `match`, ownership and borrowing, `Result`, modules and privacy (how privacy protects `Thm`) | the whole of `crates/kernel` | *The Rust Programming Language* ch. 1–9 |

Exercises: 2.1 β-reduce terms by hand, then with locally nameless indices. 2.3 explain, line by line, one primitive rule in `thm.rs` and the adversarial test that guards it; then disable a side condition locally and watch a test fail (do not commit). 2.4 explain why `new_basic_definition` rejects a free variable on the right-hand side, with the inconsistency it would allow.

## U3. Automation and the audit

| # | Subskill | Covers | In Canon | Reading |
|---|---|---|---|---|
| 3.1 | SAT solving | CNF, the Tseitin transformation, DPLL, the idea of CDCL | `crates/logic/src/auto.rs`, `varisat` | [research 09](../research/09-proof-automation.md) |
| 3.2 | Proof search | sequent calculus, G4ip, ground instantiation, why automation may be untrusted | `auto.rs`, `intuit.rs` | SEP *The Development of Proof Theory* |
| 3.3 ★ | Countermodels | grounding over finite domains, model finding, why a countermodel is certified by the kernel | `crates/audit/src/lib.rs`, X7 | Open Logic (models chapter) |
| 3.4 ★ | Premise analysis | monotonicity, minimal supports, minimal unsatisfiable sets, Reiter's hitting sets, premise necessity | `canon_audit::supports`, `report`, ADR 0006 | research 09 |

Exercises: 3.1 Tseitin-encode a small formula by hand and count clauses. 3.3 predict the smallest countermodel to an invalid `.cn` argument, then compare with Canon's. 3.4 build an argument with two alternative minimal supports and predict the report.

## U4. Defeasible reasoning and argumentation

| # | Subskill | Covers | In Canon | Reading |
|---|---|---|---|---|
| 4.1 | Nonmonotonic reasoning | defaults, exceptions, why adding a premise can remove a conclusion (Tweety, Nixon) | [tutorial step 2](../TUTORIAL.md) | SEP *Non-monotonic Logic* |
| 4.2 ★ | Abstract argumentation | Dung frameworks; conflict-free, admissible, complete, grounded, preferred, stable; labellings | `crates/argue` | Dung 1995; Modgil & Prakken 2014 §1–2 |
| 4.3 ★ | Structured argumentation | flat ABA, ASPIC+, rebut vs undercut vs undermine, preferences and ABA+ | `crates/argue`, ADR 0015 and amendments | Modgil & Prakken 2014; [research 04](../research/04-argumentation-theory.md) |
| 4.4 | Informal logic | argumentation schemes, critical questions, enthymemes, equivocation | [tutorial step 3](../TUTORIAL.md), `canon questions`, research 10 and 11 | SEP *Argument and Argumentation* |

Exercises: 4.2 compute the grounded extension of a 5-argument graph by hand, then encode it in Canon and compare. 4.3 write an objection, a reply and a preference that flip a verdict twice. 4.4 audit one real newspaper argument end to end.

## U5. Modal logic and language

| # | Subskill | Covers | In Canon | Reading |
|---|---|---|---|---|
| 5.1 | Modal logic | Kripke semantics, K/T/S4/S5, frame correspondence, de re vs de dicto, embedding modal logic in HOL | `examples/corpus/c1-fatalism-must.cn` | Open Logic, *Boxes and Diamonds*; SEP *Modal Logic* |
| 5.2 | Deontic logic | SDL, Ross's paradox, the Good Samaritan, Chisholm's paradox | ROADMAP M4 and C4; [research 03](../research/03-modal-deontic-logics.md) | SEP *Deontic Logic* |
| 5.3 | Natural-language semantics | compositionality, quantifier scope, anaphora, DRT, controlled languages | `crates/english`, ADR 0014, [research 02](../research/02-controlled-natural-language.md) | SEP *Discourse Representation Theory* |
| 5.4 | Parsing | grammars, recursive descent, Pratt parsing, ambiguity | `crates/syntax/src/parse.rs`, `crates/english/src/parse.rs` | *Crafting Interpreters* ch. 4–6 |

Exercises: 5.1 the fatalism argument under S5 and under K, with a 2-world countermodel by hand. 5.2 encode Chisholm's four sentences in SDL and find the inconsistency (this is open ROADMAP item C4: a real contribution). 5.4 add one English pattern to the parser with a test.

The Kant case study (`docs/kant/`, research 05) is parked in the ROADMAP and is not part of the curriculum. It can be added as U6 if the project returns to it.

## Reading list

All free online; links checked on 2026-12-11.

- P. D. Magnus, T. Button et al., *forall x: Calgary*. https://forallx.openlogicproject.org/
- Open Logic Project, *Sets, Logic, Computation* and *Boxes and Diamonds*. https://builds.openlogicproject.org/, https://bd.openlogicproject.org/
- J. Avigad, R. Lewis, F. van Doorn, *Logic and Proof* (alternative to forall x, with Lean). https://leanprover-community.github.io/logic_and_proof/
- J. Harrison, *HOL Light Tutorial*. https://www.cl.cam.ac.uk/~jrh13/hol-light/tutorial.pdf
- Stanford Encyclopedia of Philosophy: [Classical Logic](https://plato.stanford.edu/entries/logic-classical/), [Natural Deduction](https://plato.stanford.edu/entries/natural-deduction/), [Intuitionistic Logic](https://plato.stanford.edu/entries/logic-intuitionistic/), [The Lambda Calculus](https://plato.stanford.edu/entries/lambda-calculus/), [Church's Type Theory](https://plato.stanford.edu/entries/type-theory-church/), [The Development of Proof Theory](https://plato.stanford.edu/entries/proof-theory/), [Non-monotonic Logic](https://plato.stanford.edu/entries/logic-nonmonotonic/), [Argument and Argumentation](https://plato.stanford.edu/entries/argument/), [Modal Logic](https://plato.stanford.edu/entries/logic-modal/), [Deontic Logic](https://plato.stanford.edu/entries/logic-deontic/), [Discourse Representation Theory](https://plato.stanford.edu/entries/discourse-representation-theory/)
- P. M. Dung (1995), "On the acceptability of arguments…", *Artificial Intelligence* 77(2). https://dai.fmph.uniba.sk/~sefranek/kri/dung.pdf
- S. Modgil, H. Prakken (2014), "The ASPIC+ framework for structured argumentation: a tutorial". https://webspace.science.uu.nl/~prakk101/pubs/ASPICtutorial.pdf
- *The Rust Programming Language*. https://doc.rust-lang.org/book/
- R. Nystrom, *Crafting Interpreters*. https://craftinginterpreters.com/
