# 0007. Surface syntax: core notation plus a bidirectional controlled English

- Status: Accepted
- Date: 2026-12-01
- Refines: [0003](0003-controlled-natural-language-surface.md)

## Context
ADR 0003 committed to a controlled-English surface. Survey [02](../research/02-controlled-natural-language.md) studied ForTheL/Naproche, ACE, Logical English, Catala, Mizar/Isar, GF and Inform 7. The lessons:
- PEG and combinator parsers can't *report* ambiguity.
- Naproche moved to an Earley parser for that reason.
- ACE succeeds by publishing a short list of interpretation rules.
- Inform 7 and ACE show the harm of guessing unknown words.
- Formal → English is total, while English → formal is partial.

Survey [01](../research/01-trusted-kernels.md) adds that the printer is part of the trusted path, since a misread statement misleads as badly as a kernel bug.

## Decision
- **Three syntax layers** (named so they don't collide with the logic layers L0–L3 of ADR 0004):
  1. **Kernel terms:** Rust data, never written by users.
  2. **Core notation:** explicit quantifiers and infix connectives in ASCII or Unicode, fully unambiguous, parsed with a Pratt parser and printed exactly. It's for library internals, debugging, and echoes, and it's the target of elaboration.
  3. **Controlled English:** the language argument files are written in. It's a bidirectional layer over core notation: each surface pattern is declared once as a template that yields both a parse rule and a print rule.
- **Unique parse or error.** Zero parses gives an "expected …" error. Two or more parses gives an ambiguity report that shows each reading in bracketed English. Unknown words are errors and are never guessed.
- **Published interpretation rules** (ACE style), as a one-page table in `docs/language/`, with a test for each rule. Quantifier and modal scope follow textual order. Premises and definitions use explicit `for every …,` and `there is … such that` forms. There are no pronouns; `the N` is legal only when exactly one N is in scope. Bare *can/cannot/must/may* are allowed only when the lexicon fixes their modality, and the canonical forms are `it is obligatory/permitted/forbidden/necessary/possible that …`.
- **Typed vocabulary declarations:** nouns, adjectives, verb/relation patterns, and function nouns, each with argument sorts, morphology, and a kernel symbol. Definitions that introduce `the …` terms carry existence and uniqueness obligations (Mizar's `correctness`).
- **Parser stack:** a hand-written tokenizer, a hand-written block parser (fixed keywords), and an Earley chart parser for sentences, with the grammar generated from the lexicon (try the `earlgrey` crate first, replace if diagnostics need it). Elaboration goes through a DRS-lite discourse context that follows ACE's accessibility rules.
- **Echo and round trip.** `check` prints every premise and claim as core notation and as canonical English. CI runs the property test `parse(print(φ)) = φ`. The printer is total: it falls back to explicit `for every x, …` English when no template fits.
- **Provenance as syntax.** A premise carries its source citation (`Groundwork 4:421`), the quoted original text, and a fidelity tag: `literal | interpretive | bridging`.
- **Proofs:** Mizar/Isar skeleton steps in English (`Assume`, `Let`, `Consider … such that`, `Take`, `Suppose`/cases, `Hence`, `Thus`, `This proves the claim.`). Every `by …` names a premise, lemma, definition, kernel rule, or bounded kernel-producing automation, never an external prover's bare "yes".
- The draft syntax sketch in survey 02 is **input, not a spec**. The spec is a deliverable of milestone M5.

## Consequences
- Two concrete syntaxes have to be maintained. In return we get an exact debugging view, a precise place to state what controlled English means, and an escape hatch.
- The controlled English will feel stricter than prose. Survey 02 (Diproche) warns that growing the language doesn't make it feel more natural, so the spec target is about 10 pages.
