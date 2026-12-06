# X21 translator protocol (deductive formalization)

Formalize each argument in `docs/experiments/x19/excerpts.md` and `docs/experiments/x20/excerpts.md` as one file: `docs/experiments/x21/formal/X19-Q##.cn` or `X20-Q##.cn` (40 files).

**Read only:** this protocol, the two excerpt files, and for syntax `docs/language/spec.md` and `docs/TUTORIAL.md`. **Do not open** anything else under `docs/experiments/`, `docs/PROGRESS.md` or `docs/ROADMAP.md`. Do not search the web. Do not use what you may remember about critiques of these texts.

For each argument:
1. **Vocabulary:** declare each word with `kind`, `individual`, `property`, `relation` or `sentence`. Use one symbol per word or phrase of the text.
2. **Premises:** state the reasons the excerpt gives as `premise` lines, as close to the text as you can. Write them in quoted controlled English where the fragment allows, otherwise in core notation. Use quantifiers and conditionals where the text uses general statements ("every", "any", "if", "only").
3. **Goal:** `question Conclusion: …`, the excerpt's conclusion. No `rule`, `objection`, `unless`, `background` or readings `[R]`.
4. Add nothing the text does not say. Do not add premises to make the conclusion follow.
5. Run `target/release/canon check <file>` only to fix parse errors (exit code 2). Never change a file because of its verdict or its AUTO-READINGS. Log every edit made after the first run in `x21/formal/NOTES.md`.
