# X18 translator protocol (the X14 protocol with scheme library v2)

Formalize each argument in `docs/experiments/x12/excerpts.md` as one file `docs/experiments/x18/formal/R##.cn`. When an excerpt gives several independent reasons, write one `rule` per independent line of support, each with its own critical questions. The `assess` goal must be the last line of the file.

**Read only:**
- this protocol;
- `x18/schemes.md` (the scheme library, v2);
- `x12/excerpts.md`;
- for syntax: the header comment of `crates/cli/src/main.rs`, `docs/decisions/0014-controlled-english-v0.md`, `docs/decisions/0015-defeasible-layer-v1.md`, and `examples/corpus/e11-snow-inhofe-defeasible.cn`.

**Do not open** `x12/arguments.md`, anything else under `docs/experiments/`, `docs/PROGRESS.md` or `docs/ROADMAP.md`. Do not search the web.

For each argument:
1. **Pick one scheme** from `schemes.md` that the excerpt's main inference uses (S1–S7), or D (deductive). Record the choice and a one-line reason in `x18/formal/NOTES.md`.
2. **State the reasons the excerpt gives** as `premise` lines. Add nothing the text does not say.
3. **Write the inference as one `rule`**: the excerpt's reasons ⇒ its conclusion.
4. **Write every critical question of that scheme as an `unless` line** on the rule: a boolean atom, glossed as the statement that is true when the question is answered **against** the argument. Examples: "the sample is not representative of the group", "some other factor explains the association". Use one atom per question. Where a question has several parts, write one atom for the part that applies.
5. **Answer what can be answered:**
   - If the excerpt itself answers a question, add a `premise` that states the answer.
   - If plain, uncontroversial background knowledge answers it, add a `background` line and give the reason in `x18/formal/NOTES.md`. Use this sparingly: only for what nearly every informed reader would grant.
   - Otherwise leave the question open. Do not add premises from your own view of the dispute.
6. **The goal is `assess Conclusion: …`.** Add `gloss` lines for every symbol. Core notation and quoted controlled English are both fine.
7. Run `target/release/canon check <file>` only to fix parse or type errors. Never change a file because of the assessment. Log every edit made after the first run in `x18/formal/NOTES.md`.
