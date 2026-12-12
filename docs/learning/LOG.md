# Learning log

The tutor's memory for [the curriculum](README.md). Updated and committed after every level change and every few exchanges: the skill map, misconceptions, and **Next** (precise enough to resume mid-topic). Newest note at the bottom.

## Skill map

`?` = not yet placed. Levels 0–5 as defined in the README.

| # | Subskill | Level | Last checked |
|---|---|---|---|
| 1.1 | Arguments | ? | |
| 1.2 | Propositional logic | ? | |
| 1.3 | Natural deduction | ? | |
| 1.4 | First-order logic | ? | |
| 1.5 | Metatheory | ? | |
| 1.6 | Classical vs intuitionistic | ? | |
| 2.1 | Lambda calculus | ? | |
| 2.2 | Simple type theory (HOL) | ? | |
| 2.3 | LCF architecture | ? | |
| 2.4 | Definitions | ? | |
| 2.5 | Rust for reading the kernel | ? | |
| 3.1 | SAT solving | ? | |
| 3.2 | Proof search | ? | |
| 3.3 | Countermodels | ? | |
| 3.4 | Premise analysis | ? | |
| 4.1 | Nonmonotonic reasoning | ? | |
| 4.2 | Abstract argumentation | ? | |
| 4.3 | Structured argumentation | ? | |
| 4.4 | Informal logic | ? | |
| 5.1 | Modal logic | ? | |
| 5.2 | Deontic logic | ? | |
| 5.3 | Natural-language semantics | ? | |
| 5.4 | Parsing | ? | |

## Background

- Took UCSB ECE 15A, *Fundamentals of Logic Design* (Boolean algebra, logic of propositions, minterm/maxterm expansions, Karnaugh maps, Quine–McCluskey; catalog: https://catalog.ucsb.edu/courses/ECE%2015A). Expect 1.2 (truth tables, normal forms) to be strong; check the material conditional and entailment, which circuit courses do not usually cover.
- Took UCSB PHIL 4, *Introduction to Ethics* (catalog: https://catalog.ucsb.edu/courses/PHIL%204). Interested in ethics, but asked not to tilt examples toward it: pick examples on merit.
- **Preference:** not starting from zero in logical reasoning. Start questions harder and climb fast; drop to easier only after a miss.

## Misconceptions to revisit

- Gaps from diagnostic Q1, not misconceptions: has not yet stated validity as "premises true ⇒ conclusion cannot be false" in their own words; did not say that (B), being invalid, is also unsound.

## Next

Placement diagnostic, in progress: five questions, easy to hard, across U1, U2 and U4. Q1 done; Q2 raised in difficulty at the owner's request: the drinker paradox ("there is someone such that, if they drink, everyone drinks": valid in every non-empty domain?), probing quantifiers, the material conditional and case reasoning. Remaining plan: Q3 natural deduction (conditional proof / discharge), Q4 trusted kernel (why only the kernel may make theorems), Q5 Dung grounded semantics. After the diagnostic, fill in the map and start the first subskill below level 4.

## Notes

### 2026-12-11: curriculum created
- Curriculum written; placement diagnostic started.
- Q1 (validity vs soundness): verdicts all correct (A valid, unsound because "every fish can fly" is false; B invalid). Explained B's flaw unprompted as the conditional not being a biconditional, plus an alternative cause: a countermodel intuition (affirming the consequent, not named). Provisional 1.1 ≈ 3.
