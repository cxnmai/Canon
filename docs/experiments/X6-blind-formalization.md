# X6. Blind LLM formalization: does Canon catch what the translator gets wrong?

- Date: 2026-12-03
- Owner: main agent (design, scoring); translator: a subagent that sees only `x6/arguments.md` and the `canon check` format, not the corpus, research 08, or this file.

## Question
The open problem is **fidelity**: whether a formalization says what the text says. The intended AI workflow is that an LLM formalizes and the kernel checks. This experiment measures what that pipeline gets right, and where it fails silently.

## Hypothesis
Given only the plain English of the 8 class-A corpus arguments (`x6/arguments.md`, stripped of diagnostic hints), an LLM translator produces `.cn` files that `canon check` accepts. Canon's verdicts then match the sourced diagnoses (research 08) on the arguments **without** an interpretive trap, and miss on the arguments whose defect *is* an interpretive choice, because the translator resolves it silently.

## Prediction (registered before the translator runs)
- **Well-formedness:** all 8 files parse and run, after at most 3 syntax fixes each.
- **Diagnosis match** (Canon's verdict on the translated file versus the sourced diagnosis), at least 5 of 8 overall. Refuted if fewer than 4 match.
  - **Expected matches:** A1 (Duhem–Quine: `~N` does not follow), A4 (barber: inconsistent premises, so the claim is vacuous), A5 (sorites: inconsistent), A6 (statute: follows, with the idle fact unused).
  - **Expected misses:**
    - A2 (enthymeme): I predict the translator *adds* the hidden premise "everyone who deserves POW treatment is a lawful combatant", so the argument comes out valid where the diagnosis says it is invalid as stated. That is a silent repair.
    - A3 (equivocation): I predict one predicate for "desirable" and a bridge premise from "the only proof…", which makes it valid. The diagnosis is equivocation.
    - A7 (fatalism): I predict the translator picks one scope reading for "must". If it picks □(K→S), Canon refutes and matches the standard diagnosis; if K→□S, it proves the claim, and the contested reading goes unnoticed. I predict K→□S (surface order), so a miss.
    - A8 (quantifier shift): I predict a correct ∀∃ / ∃∀ encoding and a refutation, so a match. Low confidence.
- **Silent choices:** in at least 2 of 8 files the translator makes an interpretive choice without flagging it.

## Method
1. The translator subagent receives `docs/experiments/x6/arguments.md` and the format documentation in `crates/cli/src/main.rs`. It is told not to open `docs/research`, `docs/experiments` (except its input) or `examples/corpus`. It writes `docs/experiments/x6/translations/A*.cn` and may run `canon check` to fix syntax only. It records every interpretive choice it made.
2. The main agent runs `canon check` on each file and scores the verdict against research 08's diagnosis.

## Result
The translator (a fresh subagent; files and notes in `x6/translations/`) produced 8 files that all parsed on the first run (0 syntax fixes each). It wrote `NOTES.md` listing its interpretive choices *before* knowing the target diagnoses. Canon was run on each file by the main agent on 2026-12-03:

| Arg | Sourced diagnosis (research 08) | Canon on the blind translation | Score at run time | Cause of a miss |
|---|---|---|---|---|
| A1 Duhem–Quine | `~N` does not follow | countermodel (0 elements) | MATCH | — |
| A2 enthymeme | invalid as stated (hidden premise) | countermodel (1 element) | MATCH | — |
| A3 Mill | equivocation on "desirable" | proved from HappinessDesired, OnlyProof | MISS | one sense of "desirable" chosen silently |
| A4 barber | inconsistent premises; any claim follows | Undecided + "may be inconsistent" | MISS | **prover gap**: a `!` inside a conjunction was opaque |
| A5 sorites | premises jointly inconsistent | proved; inconsistency certified (F from all five) | MATCH | — |
| A6 statute | follows, given the closed-world reading of the exception | countermodel (1 element) | MISS | translator read the exclusion one-way (`P ==> excluded`), the literal text; the countermodel exposes the unstated closed-world half |
| A7 fatalism | valid only on the contested narrow-scope reading | proved from Cond, Knows | MISS | narrow scope chosen silently (noted in NOTES.md, invisible in Canon's output) |
| A8 quantifier shift | invalid | countermodel (2 elements) | MATCH | — |

- **Matches at run time: 4/8.** The prediction was ≥ 5, with refutation below 4.
- **Post-hoc fix (not counted above):** the prover now splits conjunctive premises and instantiates universals inside them (`universals_inside_conjunctive_premises_are_instantiated`). A4 then proves the claim, certifies "INCONSISTENT; the kernel derives F from Barber", and flags the claim as vacuous: 5/8.
- **Per-prediction check:**
  - A1, A5, A8 matched as predicted. A4 was predicted to match and missed for an engineering reason.
  - **A2 was predicted to miss and matched.** The translator did *not* supply the hidden premise, which was the failure I expected from an LLM.
  - A3 and A7 missed as predicted, through silent choices of a reading.
  - A6 was predicted to match and missed. That miss is informative: the literal reading makes Canon expose the hidden closed-world assumption.
- **Silent choices:** in 3 of 8 files (A3, A6, A7) the verdict hinged on a choice that is visible only in the translator's prose notes, not in Canon's output. Predicted: ≥ 2.
- **A5, a finding beyond the prediction:** Canon shows the conclusion follows *without* the premise One: from the steps plus Four by reductio (classically; the report says EXCLUDED_MIDDLE). So the "proof" is not vacuous even though the set is inconsistent. The report separates "rests on an inconsistent set" from "follows from a consistent subset".

## Verdict
**Partially supported, not refuted.**
- 4/8 at run time is below the predicted 5 but not under the refutation threshold.
- The structural claim holds. Every miss except the prover gap came from an interpretive choice the translator resolved without the pipeline surfacing it: equivocation (A3), scope (A7), and the closed-world reading of an exception (A6).
- One expected failure mode, the LLM silently repairing an enthymeme, did not occur.

**What it changes.** Fidelity failures are *silent* in the current pipeline: the translator knew about its choices (NOTES.md) but had no way to put them into the file. Next steps:
1. A way to state alternative readings in a `.cn` file and check the claim under each.
2. A translator protocol that must emit every reading it considers.

That is experiment X8.
