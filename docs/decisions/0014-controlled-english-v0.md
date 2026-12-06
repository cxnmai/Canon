# 0014. Controlled English v0: one lexicon, both directions, ambiguity is an error

- Status: Accepted
- Date: 2026-12-03

## Context
Users cannot read or write core notation (`! x : 'p. detainee x ==> ~ lawful x`). The user asked what Canon's output meant three times in one session. Milestone M5 plans controlled English, and experiment X2 gave design data:
- surface-order scope is one reading, but loses the second reading in 12 of 13 literature sentences;
- clauses with at most 2 scope bearers stay within 3 readings;
- free choice should be an explicit option.

X6–X9 showed that silent interpretive choices are the main fidelity failure.

Research 03 and prior systems (ACE, GF) show that the parser itself is engineering. The open questions are which fragment to support and how the author resolves ambiguity.

## Decision
1. **One lexicon drives both directions.** A `.cn` file declares glosses next to its vocabulary:
   ```
   var detainee lawful pow : 'p -> bool
   gloss detainee: is a detainee
   gloss lawful: is a lawful combatant
   gloss pow: deserves POW status
   gloss dana: Dana
   ```
   A gloss is a third-person singular verb phrase for a predicate, `x <gloss> y` for a relation, a name for an individual, and a whole sentence for a boolean atom.
   - The verbalizer prints from it ("Every detainee deserves POW status").
   - The parser reads with it. A gloss of the form `is a N` / `is an N` also introduces the noun `N` for quantified noun phrases.
   - The negated verb phrase is derived: `is X` gives `is not X`; `has X` gives `does not have X`; any other `Vs X` gives `does not V X`.
2. **English premises and claims are quoted**, so they are never confused with formulas: `premise NotLawful: "No detainee is a lawful combatant."`. Canon prints the formula it understood, and the English it prints back, under every English statement.
3. **v0 fragment** (singular only):
   - `Every N VP.`, `No N VP.`, `Some N VP.`, and `Name VP.`;
   - VP may be negated;
   - `N that VP` restrictive relative clauses, one level deep;
   - `If S, then S.`, `S and S`, `either S or S`, `it is not the case that S`;
   - boolean-atom sentences as glossed.
4. **Ambiguity is an error.** A sentence with more than one reading under the X2 enumeration is rejected. The error lists every reading as formula plus English, and asks the author to rewrite (e.g. `it is not the case that every …`) or to declare readings with `premise L [R]`. Surface order is never applied silently. Free choice is out of v0.
5. **Untrusted and outside the kernel.** The parser lives in its own crate (`canon-english`) and produces ordinary terms. The kernel and audit are unchanged. Everything downstream (proofs, countermodels, bridges, automatic readings) works on the parsed formula.

## Consequences
- Non-logicians can write premises and read results. The formula is always shown, so the translation is auditable.
- Fidelity is not solved. The author still chooses the reading, but explicitly, and Canon's automatic readings and bridges then work on that choice.
- Glosses are a second, informal description of each symbol. A wrong gloss misleads silently, the same way a misnamed variable does. Printing the formula next to the English limits the damage.
- Plurals, tense, modals and generics are out of v0. Modals come with the M4 `def` library.

## Amendment (2026-12-05): fragment additions
**Added since v0:**
- the forms `both S and S`, `all of S, S, and S`, `at least one of S, S, or S`;
- `There is a N [that VP]`, and reflexive objects;
- `S exactly when S`, which closes the round-trip gap where the verbalizer printed biconditionals it could not read back.

**Rules for `exactly when`:** the left operand is one unit (parenthesized if compound, as the verbalizer prints it), and the right operand may be a conjunction.

The plain declarations (`kind`, `individual`, `property`, `relation`, `sentence`) are glosses with their declarations. The full list is in `docs/language/spec.md`, and its examples are checked in CI.
