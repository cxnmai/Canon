# X4. Intuitionistic-first proving removes spurious "needs classical logic" reports

- Date: 2026-12-03
- Owner: main agent
- Origin: an unexpected observation in X3. Every proof from the truth-table prover (`taut`) reported the postulate `EXCLUDED_MIDDLE`, even a plain syllogism, because case-splitting on an atom *is* excluded middle. The report then claims the argument needs classical logic when it does not, which defeats ADR 0012.

## Hypothesis
A proof-producing search for intuitionistic propositional logic (Dyckhoff's contraction-free sequent calculus G4ip), run before the classical prover on the same instantiated problem, yields proofs without `EXCLUDED_MIDDLE` for exactly the arguments that are intuitionistically valid, at acceptable cost.

## Prediction (registered before implementation)
On the X3 valid set:
- V1–V11 are intuitionistically valid, so their theorems report **no postulates**. V12 (`~~p ⊢ p`) is not, so it still reports `EXCLUDED_MIDDLE`. Refuted if any of V1–V11 still reports it, or if V12 does not.
- Hypotheses stay exactly the needed premises (as in X3).
- Median time stays under 100 ms, and no case exceeds 1 s. Refuted if the median exceeds 250 ms.

## Method
- Code: `crates/logic/src/intuit.rs` (`Logic::prove_intuitionistic`, a G4ip-style search building kernel theorems directly). `prove` calls it on the minimized items before falling back to `taut`.
- Tests: `crates/logic/tests/auto.rs`. The X3 test now asserts that only V12 reports a postulate. A new soundness test checks that 7 intuitionistic laws are found with no postulate, that 5 classical-only tautologies (excluded middle, double-negation elimination, Peirce's law, the linearity axiom, and one De Morgan direction) are *not* found, and that the full prover still proves those 5 while reporting `EXCLUDED_MIDDLE`.
- Machine and command as in X3.

## Result

| Case | Postulates reported | Time (X3 run → X4 run) |
|---|---|---|
| V1–V11 | none (before: `EXCLUDED_MIDDLE`) | V1 14.6 ms → 0.31 ms; V3 42.7 ms → 2.1 ms; V7 329 ms → 112 ms |
| V12 `~~p ⊢ p` | `EXCLUDED_MIDDLE` | 5.4 ms → 6.3 ms |

Median 0.80 ms (before: 17.8 ms), max 112 ms. Hypotheses are unchanged and still exact.

## Verdict
**Supported** exactly as predicted. An unpredicted side effect: the intuitionistic proofs are about 20× faster than the truth-table proofs, because natural-deduction proofs are linear in the argument, while truth tables are exponential in the atoms. Consequence for the design: reports now separate "needs classical logic" from "valid", and the classical fallback is used only when needed.

Open subtlety: premise minimization runs classically before the intuitionistic attempt. If an argument needs premise P only for an *intuitionistic* proof, while the classical proof can do without P, the minimized set loses P, the intuitionistic attempt fails, and the report says "classical logic, without P". Both reports are correct, but they are different trade-offs. Surfacing both is future work.
