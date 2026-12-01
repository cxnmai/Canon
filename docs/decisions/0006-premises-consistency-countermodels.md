# 0006. Premises, consistency witnesses, and kernel-checked countermodels

- Status: Accepted
- Date: 2026-12-01

## Context
The project's central question is "valid *relative to which premises*, and which of them can be dropped?" Prior work shows the failure modes:
- Gödel's original ontological axioms are inconsistent, and the refutation needs only modal logic K.
- Singh's FUL axiom is inconsistent for ill-formed maxims.
- Rushby's verified proof was near-circular and had unintended models.
- Paulson refereed a paper in which every theorem assumed a vacuous hypothesis.

Rocq's `Print Assumptions` bugs show that dependency tracking done *after the fact* fails exactly where kernels have features. Surveys: [01](../research/01-trusted-kernels.md) §12, [03](../research/03-modal-deontic-logics.md), [06](../research/06-prior-formalizations.md).

## Decision
1. **Premises are hypotheses over parameters, not axioms.** The concepts a theory talks about (`Maxim`, `Wills`, `RationalAgent`, accessibility relations, …) are free *parameters*, and premises are *labelled hypotheses* about them. A theorem is `Γ ⊢ C`, where Γ holds exactly the premises its derivation used. The kernel stays purely definitional and is therefore consistent by construction.
2. **Kernel-maintained dependency sets.** `Thm = (hyps, postulates, concl)`. `hyps` is the HOL hypothesis set, exact by construction. `postulates` is a sorted set of named postulates (the three foundational axioms plus any declared postulate), unioned by every rule, as with HOL4's `Tag`. The kernel exposes `premises_of(thm)` and the library reports `definitions_used(thm)` separately, since definitions are conservative and are not premises.
3. **Consistency witness required.** Every named premise set used in a headline result must have a *model theorem*. That is, instantiate the parameters with concrete definitions (usually over finite types), and the kernel proves every premise. A premise set without a witness is flagged, and results that depend on it are never reported as "established".
4. **Countermodels are kernel theorems.** "Premise P is needed for C" is shown by an instantiation under which the kernel proves every premise in Γ∖{P} and proves ¬C. The untrusted, SAT-backed finite model finder only *proposes* instantiations. There is no separate trusted model evaluator. Bounded "no model found" results are reported as bounded evidence, never as proofs.
5. **Minimal premise sets.** For each headline result the tooling reports: the premises used (from the kernel), and for each one either a kernel-checked countermodel showing it is needed, or "not shown necessary". Search uses SAT selector literals and unsat-core/MUS minimization, behind a `SatBackend` trait (default backend `cadical`, per survey 03).
6. **No premise may enter as a kernel axiom to make a proof go through** (already a hard rule in `AGENTS.md`).

## Consequences
- Goal (e) of the Kant milestone, minimal assumption sets with countermodels, becomes ordinary kernel work, not a trust-me side channel.
- We need a library decision procedure for closed formulas over finite types. It is untrusted and produces kernel proofs, and it is what makes instantiated countermodels cheap to certify.
- Finite instantiation can't refute claims that only fail in infinite models. Those cases get flagged, and they need hand-built countermodels.
