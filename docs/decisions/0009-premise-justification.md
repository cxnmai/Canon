# 0009. Premise justification types: no appeal to intuition

- Status: Accepted
- Date: 2026-12-01
- Refines: [0006](0006-premises-consistency-countermodels.md), [0008](0008-kant-methodology.md)

## Context
The user rejects intuitions as justification. In ethics formalization, intuitions usually enter in two ways that are hard to see. (1) Verdicts on examples ("false promising is wrong") are used as data that a principle must reproduce. (2) Premises are defended because they "seem plausible". Both hide unargued commitments. ADR 0006 already makes every premise explicit; this ADR says what may *justify* one.

## Decision
1. Every premise in a catalog or source file carries exactly one **justification type**:
   - `textual`: the source asserts it (citation required). It encodes "Kant holds P", nothing stronger.
   - `interpretive`: a choice among readings of a text. It must name the rival readings it rejects.
   - `empirical`: a claim about the world (nature, psychology, institutions). It must state what observation would refute it.
   - `modeling`: a representation choice (e.g. maxims are triples). It must state what the representation cannot express.
   - `stipulation`: anything else. Every result depending on a stipulation is reported as conditional on it, and the report lists it first.
2. **No `intuitive` type exists.** A premise defended only by "seems right" is a `stipulation`.
3. **Verdicts on examples are outputs, never inputs.** "Kant says example X is forbidden" is textual data that a formalization may be *compared* against. Agreement or disagreement is reported. It is never used to select or tune a principle without being reported as a fitting step.
4. A `textual` or `interpretive` premise that is also a substantive claim about the world is split in two: the textual attribution, and an `empirical` or `stipulation` premise. That way a result can say which of its supports are about Kant and which are about the world.
5. Lemmas proved from other premises are not premises. Definitions are not premises (ADR 0006).

## Consequences
- The premise catalog (K0) needs a `type` column, and its rows will have to be split where the surveys conflate attribution with assertion.
- Result reports become longer, but every conclusion reads "valid given {these textual readings, these empirical claims, these stipulations}". That is the honest form of an answer to "is the categorical imperative valid?".
- Interpretive fidelity cannot be made intuition-free. Whether a formula captures a sentence is a judgment. It is made explicit and argued from the text (rival readings named), never left implicit.
