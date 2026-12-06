# X20 translator protocol (the X19 protocol, one addition in step 5)

Formalize each argument in `docs/experiments/x20/excerpts.md` as one file `docs/experiments/x20/formal/Q##.cn`. When an excerpt gives several independent reasons, write one `rule` per independent line of support, each with its own critical questions. The `assess` goal must be the last line of the file.

**Read only:**
- this protocol;
- `x20/schemes.md` (the scheme library, v3);
- `x20/excerpts.md`;
- for syntax: `docs/TUTORIAL.md`, `docs/decisions/0015-defeasible-layer-v1.md`, and `examples/corpus/e11-snow-inhofe-defeasible.cn`.

**Do not open** `x20/arguments.md`, anything else under `docs/experiments/`, `docs/PROGRESS.md` or `docs/ROADMAP.md`. Do not search the web. Do not use what you may remember about published critiques of these texts.

For each argument:
1. **Pick one scheme** from `schemes.md` that the excerpt's main inference uses (S1–S9), or D (deductive). Record the choice and a one-line reason in `x20/formal/NOTES.md`.
2. **State the reasons the excerpt gives** as `premise` lines. Add nothing the text does not say. A claim the excerpt argues for is not a premise: make it the conclusion of a `rule`.
3. **Write the inference as one `rule`**: the excerpt's reasons ⇒ its conclusion.
4. **Write every critical question of that scheme as an `unless` line** on the rule: a boolean atom, glossed as the statement that is true when the question is answered **against** the argument. Use one atom per question. (Question E, same meaning, is asked by Canon itself; do not write it as an `unless` line.)
5. **Words:** use one symbol for one word or phrase of the text. When the same word or phrase occurs in two places, use the same symbol, unless the text itself says it is used in two senses (a reader presumes a repeated term means the same; Walton 2000, Rule 5). Where the argument applies a general statement or definition to a particular case, prefer `kind`, `individual` and `property` declarations over whole-sentence atoms. **The word a definition, statute or criterion classifies by must be declared as its own `property` or `individual`, not hidden inside a sentence symbol.**
6. **Answer what can be answered:**
   - If the excerpt itself answers a question, add a `premise` that states the answer.
   - If plain, uncontroversial background knowledge answers it, add a `background` line and give the reason in `NOTES.md`. Use this sparingly.
   - Otherwise leave the question open. Do not add premises from your own view of the dispute.
7. **The goal is `assess Conclusion: …`.** Give every symbol a gloss (plain declarations do this). Core notation and quoted controlled English are both fine.
8. Run `target/release/canon check <file>` only to fix parse or type errors and to confirm the rule can apply (no `TRANSLATION:` line). Never change a file because of the verdict. Log every edit made after the first run in `NOTES.md`.
