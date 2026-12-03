# X3. Ground instantiation + kernel tautology proving for short arguments

- Date: 2026-12-03
- Owner: main agent

## Hypothesis
A simple Gilmore-style procedure proves most short, valid first-order arguments of the kind in the corpus, entirely through the kernel and fast enough for interactive use. The procedure is:
1. Try the argument as a propositional tautology, treating maximal non-connective boolean subterms (quantified ones included) as atoms.
2. Otherwise, strip the goal's leading universal quantifiers, instantiate each premise's leading universals with the ground terms of the problem, and retry.
3. Shrink the premise set by deletion.

## Prediction (registered before implementation)
On a fixed test set of 12 valid arguments (syllogisms, a legal rule with an exception, theological fatalism reading B, the Kant-shaped derivation, a two-step chain, one argument needing two instantiations of the same premise, one with an irrelevant premise):
- **Coverage:** at least 10 of 12 (≥ 80%) are proved. Refuted if fewer than 8 (< 67%).
- **Speed:** median under 1 s per argument in a release build, including minimization. Refuted if the median exceeds 2 s.
- **Exactness:** for every proved argument, the theorem's hypotheses are exactly the premises the argument needs (irrelevant premises dropped). Refuted by any mismatch.
- **Soundness of failure:** on 6 invalid arguments, the procedure returns "not proved" (never a theorem, never a hang beyond 5 s).

## Method
- Code: `crates/logic/src/auto.rs` (`Logic::prove`, `Logic::taut`). The search and the premise minimization run natively on truth tables; the kernel builds one proof for the minimized problem.
- Test set: `crates/logic/tests/auto.rs` (`VALID`, `INVALID`), fixed before the first run.
- Command: `cargo test --release -p canon-logic --test auto -- --nocapture --test-threads=1`.
- Machine: AMD Ryzen AI 7 PRO 350 (16 threads), rustc 1.99.0, release profile.

## Result
First run (2026-12-03), classical `taut` only:

| Case | Result | Time |
|---|---|---|
| V1–V6, V8–V12 | proved, hypotheses = exactly the needed premises | 4–43 ms each |
| V7 transitivity used twice | **not proved** | 3 ms |
| I1–I6 | not proved | 5–72 µs each |

Valid: 11/12, median 17 ms. Cause of V7: partially instantiated premises (`! y z. r p y /\ …`) were offered as extra atoms and pushed the problem past the 20-atom cap. Fix: generate only full instances. Second run: **12/12, median 17.8 ms, max 329 ms (V7)**. Invalid: 6/6 not proved, all under 0.1 ms.

**Unexpected observation:** every proof reported the postulate `EXCLUDED_MIDDLE`, including the syllogism, because truth-table case splitting is excluded middle. The report therefore overstated what the arguments rest on. This became experiment [X4](X4-intuitionistic-first.md), and after X4 the same set runs in a median of 0.8 ms.

## Verdict
**Supported** on all four pre-registered criteria: coverage 12/12 (threshold ≥ 10), median well under 1 s, hypotheses exact in every case, and invalid arguments rejected quickly. Limits that the set does not exercise: equality reasoning, existential premises, quantifiers nested under connectives, and problems above 20 atoms after instantiation. The corpus (docs/research/08) will test those next.
