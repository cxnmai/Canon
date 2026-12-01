# 0004. Layered logic: deductive core, defeasible layer later

- Status: Accepted
- Date: 2026-12-01

## Context
Argumentative reason covers both strict deduction ("these premises entail this") and defeasible dialectic ("this objection defeats that argument unless answered"). The Kant milestone mostly needs deduction plus modal and deontic logic, along with countermodels.

## Decision
- **L0, kernel:** the trusted base logic (see ADR 0002).
- **L1, core library:** connectives, quantifiers, equality, sets, finite structures, and derived rules.
- **L2, intensional logics:** modal (K–S5), deontic (SDL first for its known paradoxes, then a dyadic deontic logic able to handle contrary-to-duty cases), agency and ability, and a theory of agents, maxims, actions, and ends. All of these are *definitions* in the library, with no new kernel axioms.
- **L3, argumentation:** abstract and structured argumentation (Dung, then ASPIC+-style), where strict inferences are kernel theorems and defeasible rules and attacks are data that is checked against the chosen semantics.
- We build in order L0 → L1 → L2 → Kant → L3. Parts of L3 may be pulled forward if the Kant work needs to represent objections.

## Consequences
- The headline Kant results will be deductive ("valid relative to premises P"). Dialectical status ("accepted given objections O") comes with L3.
- The exact choice of deontic logic remains open until `docs/research/03-modal-deontic-logics.md` is done.
