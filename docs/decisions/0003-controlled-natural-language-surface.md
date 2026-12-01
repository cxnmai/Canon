# 0003. Controlled-natural-language surface syntax

- Status: Accepted
- Date: 2026-12-01

## Context
The user requires the syntax to be "simple, close to natural language, readable". The readers include philosophers who will not learn Lean-style notation. Free natural language is ambiguous, and an LLM-based reading would put nondeterminism into the meaning of arguments.

## Decision
- The surface language is a **controlled natural language (CNL)**: a fragment of English with a precise, deterministic grammar, in the tradition of ForTheL/Naproche, Attempto Controlled English, and Isar/Mizar-style declarative proofs. The details depend on `docs/research/02-controlled-natural-language.md`.
- Each document declares its own vocabulary (nouns, verbs, adjectives, and their argument patterns), so the grammar stays small while the lexicon grows.
- Every sentence elaborates to exactly one kernel formula. **Ambiguity is a compile error** that lists the readings it found. The system never silently picks one.
- Every formula can be pretty-printed back into the CNL. That round trip lets a human confirm that the formal statement says what they meant.
- The CNL is untrusted. It sits outside the kernel, and a parser bug can only produce a wrong *statement*, never an unsound *proof*. The round trip and the audit output are how we catch wrong statements.

## Consequences
- Grammar design is a major workstream, and writing the grammar spec is part of milestone M3.
- Some formulas will be awkward to express. We may need an escape hatch (explicit symbolic notation) for library internals, while keeping argument files in the CNL.
