# 0012. Classical logic enters as the named postulate `EXCLUDED_MIDDLE`

- Status: Accepted
- Date: 2026-12-02
- Supersedes: the route in [ADR 0005](0005-hol-kernel.md) and ROADMAP M2 where excluded middle is *derived* from `ETA_AX` and `SELECT_AX` (Diaconescu's argument, as in HOL Light `class.ml`). The rest of 0005 stands, including "extensionality, choice and infinity are named postulates, tracked per theorem".

## Context
The bool theory in `canon-logic` is intuitionistic: it defines `T`, `/\`, `==>`, `!`, `?`, `\/`, `F` and `~` and uses no postulate. Countermodel certification (ADR 0006, M3) needs classical reasoning. The kernel has to prove `⊢ φ = T` or `⊢ φ = F` for a closed formula, and the quantifier case `(! x:bool. P x) = (P T /\ P F)` needs case analysis on a boolean, which is excluded middle.

HOL Light derives excluded middle from extensionality and the choice axiom. Under that route, a theorem that only needs classical propositional reasoning would report `ETA_AX, SELECT_AX` as its postulates. That misdescribes what it rests on. A reader of a Kant result should see "this needs classical logic", not "this needs the axiom of choice". Reporting what an argument actually rests on is the point of the project (ADR 0006).

## Decision
- `Logic::new_classical()` adds one kernel postulate, `EXCLUDED_MIDDLE : ! p:bool. p \/ ~p`, through the existing `new_postulate` rule. The kernel does not change.
- `Logic::new()` stays intuitionistic. Rules that need the postulate (`excluded_middle`, `ccontr`, `bool_cases`, and the evaluator `eval`) fail with a shape error when it is absent.
- Each theorem's `postulates()` names `EXCLUDED_MIDDLE` exactly when its proof used it. A test checks both directions: double-negation elimination reports it, and double-negation introduction does not.
- `ETA_AX`, `SELECT_AX` and `INFINITY_AX` are added only when a proof needs them, each as its own named postulate. Excluded middle is never re-derived from them, so the report stays specific.
- `docs/kernel/spec.md` §5 lists `EXCLUDED_MIDDLE` among the foundational postulates.

## Consequences
- Results now say whether they need classical logic. Intuitionistic results, such as many deontic derivations, say they do not.
- Without `ETA_AX` and `SELECT_AX`, our HOL is weaker than HOL Light's. Function extensionality is not yet available. When a proof needs it, the extensionality postulate will appear in that proof's report.
- Excluded middle follows from `ETA_AX` and `SELECT_AX`. Once those exist, a proof could use either route, and the report depends on which one the proof took. That is accepted, because the report is about the proof, not about the claim. Library automation should prefer `EXCLUDED_MIDDLE`.
- Consistency: HOL with excluded middle has the standard set-theoretic model, the same one that validates HOL Light's three axioms. So adding the postulate cannot make the logic inconsistent unless HOL Light's is.
