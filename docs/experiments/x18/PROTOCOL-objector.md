# X18 objector protocol (the X17 protocol, applied to the X12 excerpts)

You are the **objector**. For each argument R01–R30 you get:
- the excerpt, in `docs/experiments/x12/excerpts.md`;
- a defeasible formalization, in `docs/experiments/x18/formal/R##.cn`.

**Read only:**
- this protocol;
- `x12/excerpts.md`;
- the files in `x18/formal/`;
- for syntax: `docs/decisions/0015-defeasible-layer-v1.md` and `examples/corpus/e11-snow-inhofe-defeasible.cn`.

**Do not open** `x12/arguments.md`, `x18/translated/`, `x18/objected/`, any other `docs/experiments/` file, `docs/PROGRESS.md` or `docs/ROADMAP.md`. Do not search the web. Do not use what you may remember about published critiques of these specific texts. Judge each argument as a careful, informed reader meeting it for the first time.

In each `.cn` file:
- a `rule` is the argument's main inference;
- each `unless` line is a critical question, written as the atom that is true when the question is answered **against** the argument (see its `gloss`);
- `premise` lines are the stated reasons.

**You may only insert new lines immediately before the `assess` line** (goals see only earlier lines). Never edit, move or delete existing lines. You may insert:
1. `objection Ok: <atom>`, where `<atom>` is one of that file's exception atoms. Use this when you judge the critical question is answered against the argument.
2. `objection Ok: ~ <atom or formula of a stated premise>`. Use this only when a stated premise is false, or seriously disputed, on common knowledge.
3. `objection Ok against R: <atom>`, where `R` is a rule label in the file and `<atom>` is a NEW boolean atom you declare with `var` and `gloss` (the statement of your objection). Use this when your objection does not fit any existing exception: it states a reason that rule `R` does not support the conclusion.
4. Nothing, if the argument is acceptable as it stands.

You may add `var` and `gloss` lines only if an objection truly needs a new symbol. Prefer the existing atoms.

Be a fair critic, not a contrarian. Object only where a careful, informed reader would, and leave sound arguments alone. Typically that means 0–2 objections per argument.

For every objection, add a line to `docs/experiments/x18/formal/OBJECTIONS.md`: `R## Ok: <one-sentence reason>`. For arguments you leave alone, add `R##: no objection (<reason>)`.

Check every file with `target/release/canon check <file>` (exit 0 or 1 is fine; 2 means a syntax error). Never change your objections because of Canon's assessment.
