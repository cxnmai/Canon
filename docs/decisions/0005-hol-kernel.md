# 0005. Kernel logic: classical HOL with HOL Light's rule set

- Status: Accepted. The "explicit stacks" clause is superseded by [0011](0011-kernel-recursion-bound.md).
- Date: 2026-12-01
- Refines: [0002](0002-lcf-kernel-in-rust.md)

## Context
ADR 0002 left the kernel logic open. Surveys [01](../research/01-trusted-kernels.md), [03](../research/03-modal-deontic-logics.md) and [06](../research/06-prior-formalizations.md) compared HOL, dependent type theory, and first-order set theory. We need to: embed modal and deontic logics as definitions; quantify over maxims, propositions and predicates; keep the trusted base tiny; and report premises exactly. Most kernel soundness bugs in Rocq and Lean come from features HOL does not have: inductive types, guard checking, universes, modules, and VM conversion. HOL Light's kernel is about 400 lines of OCaml and has been verified twice (Candle down to machine code). Its rules match OpenTheory's article commands one-to-one.

## Decision
- **Logic:** classical higher-order logic (simple type theory) with rank-1 polymorphism, as in HOL Light. That means exactly the ten primitive rules (`REFL`, `TRANS`, `MK_COMB`, `ABS`, `BETA`, `ASSUME`, `EQ_MP`, `DEDUCT_ANTISYM_RULE`, `INST`, `INST_TYPE`) and the two definitional principles (`new_basic_definition`, `new_basic_type_definition`) with their standard side conditions. Nothing else.
- **Foundational axioms:** extensionality (`ETA_AX`), choice (`SELECT_AX`) and infinity are *named postulates*, tracked per theorem like any other premise (ADR 0006). A theorem that does not use choice says so.
- **No datatypes, recursion, inductive definitions or computation in the kernel.** These come as untrusted *definitional packages* in the library that produce kernel proofs. If fast evaluation is ever needed (for example for argumentation semantics), it requires a new ADR with a separate justification, following Candle's verified computation rule.
- **Term representation:** locally nameless, meaning de Bruijn indices for bound variables and named, typed free variables. Binder names are excluded from `Eq`/`Hash`/`Ord`. This removes the variable-capture bug class that Harrison says caused "almost all implementation bugs" in HOL systems.
- **Rust hardening:** `Thm` has private fields and no `Default`/`Deserialize`/`From` impls (cloning an existing `Thm` is fine). `unsafe` is forbidden. `overflow-checks = true` in every profile. Fallible rules return `Result`. There is an explicit signature object and no global interner. Cached flags may only answer "equal" or "closed" when that is provably true. Traversals use explicit stacks with a bounded term depth.
- **Spec first:** the rules are written down in `docs/kernel/spec.md` before they are implemented, with names matching HOL Light and OpenTheory so that published metatheory (including Candle's) applies to our rule set.
- **Proof trace:** kernel rule applications can be logged in an OpenTheory-compatible article format, for independent replay. This is a diversity measure, not a proof of soundness (the 2026 Lean/nanoda incident: an independent checker missed the same bug).

## Consequences
- The kernel stays near the 1,500-line target within the 2,000-line budget, with a published metatheory to lean on.
- HOL is weaker than dependent type theory or ZF. Our domain (ethics, argument) needs neither dependent types nor large cardinals, and HOL derives datatypes and recursion definitionally.
- The library must build connectives, quantifiers, and the bool theory from equality (HOL Light's `bool.ml` route) before any useful proof is possible. That is milestone M2.
- Shallow embeddings make "derivable ⇒ valid over the frame class" immediate. Faithfulness relative to Hilbert axiomatizations stays a pen-and-paper result from the literature unless we later add deep embeddings.
