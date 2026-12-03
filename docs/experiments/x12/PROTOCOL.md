# X12 translator protocol

You formalize each argument in `excerpts.md` into one `.cn` file in `x12/formal/` (`R01.cn`, …). `excerpts.md` holds only the excerpts. Do **not** open `arguments.md` (it contains the critiques), any `X*` experiment write-up, or anything outside this protocol and the format notes below.

Rules:
1. State only what the text states. Do not add premises the text does not say, even obvious ones. Implicit premises are exactly what is being tested.
2. One `premise` per stated reason. The conclusion is `claim Conclusion: …`.
3. Write formulas in core notation. Declare every symbol with `var`, and give each symbol a `gloss` (a third-person singular verb phrase for predicates, a name for individuals, a whole sentence for true/false atoms). You may instead write premises in the quoted controlled English described in `docs/decisions/0014-controlled-english-v0.md`, if it fits.
4. No readings (`[R]`). When a sentence is ambiguous, choose the reading you think the author meant and note the choice in `x12/formal/NOTES.md`.
5. You may run `canon check` (`target/release/canon check file.cn`) only to fix parse or type errors. Never change a file because of a verdict. Log every edit you make after the first run in `NOTES.md`.
6. If an argument cannot be expressed (probability, tense, plurals beyond the fragment), write the closest file you can, and note what was lost.

Format reference: the header of `crates/cli/src/main.rs` and `examples/corpus/*.cn`.
