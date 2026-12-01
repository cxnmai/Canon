# Kant formalization

The plan and interpretive record for milestones K0 and M6–M9 (see [`../ROADMAP.md`](../ROADMAP.md)). Methodology: [ADR 0008](../decisions/0008-kant-methodology.md). Scholarship and draft premise catalogs: surveys [05](../research/05-kant-categorical-imperative.md) and [05b](../research/05b-kant-categorical-imperative-second-survey.md). Prior work and benchmarks: [survey 06](../research/06-prior-formalizations.md).

## Targets

1. **FUL derivation.** Derive the Formula of Universal Law ("act only on that maxim whereby thou canst at the same time will that it should become a universal law", Ak 4:421, Abbott) from the concept of a categorical imperative (4:420–421).
2. **Contradiction tests.** Contradiction in conception and contradiction in will (4:424), with Kant's four examples (4:421–423) run under each named reading.
3. **Equivalence of the formulas.** Universal Law / Law of Nature, Humanity (4:429), Autonomy (4:431), and Kingdom of Ends (4:433), which are "so many formulae of the very same law" (4:436). Each is treated in three modes: meaning, interderivability, and extensional.
4. **Groundwork III.** Freedom and autonomy, the reciprocity thesis (4:446–447), the alleged circle (4:450), and the two standpoints.
5. **Assumption audit.** For each result: the premises used, a consistency witness, and a countermodel for each premise or "not shown necessary".

## Conventions

- Cite Kant in Akademie pagination (`Ak 4:421`). Quote Abbott's public-domain translation (Project Gutenberg ebook #5682; edition and year still to confirm, see K0). Abbott has no Ak numbers, so `concordance.md` maps each quoted sentence to its Ak page.
- A citation marked `[m]` in survey 05b has not been checked against a text. It may not support a headline result until it has been verified.
- Each premise records: its id, the Ak citation, the quote, a plain-English statement, the reading it encodes, the targets that use it, and a fidelity tag (`literal | interpretive | bridging`).
- Alternative interpretations are separate premise entries, not edits to an existing one. A weakened premise gets a new id.

## Files (to be created in K0)

- `premises.md`: the premise catalog
- `concordance.md`: Abbott ↔ Ak mapping
- `interpretations.md`: the named interpretive options and the reasons for each
- `results.md`: each headline result with its four-part verdict (from M6 on)
