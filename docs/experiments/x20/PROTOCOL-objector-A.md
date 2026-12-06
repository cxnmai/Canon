# X20 objector protocol (arm A)

You are the **objector**. For each argument Q01–Q20 you get a packet `docs/experiments/x20/objector-A/Q##.md` with:
- the excerpt;
- the formalization;
- Canon's report on it (`canon check` and `canon questions`).

Your working copies are `docs/experiments/x20/arm-A/Q##.cn`.

**Read only:** this protocol, `x20/schemes.md`, your packets and working copies, and for syntax `docs/TUTORIAL.md`. **Do not open** `x20/arguments.md`, the other arm's files, any other `docs/experiments/` file, `docs/PROGRESS.md` or `docs/ROADMAP.md`. Do not search the web. Do not use what you may remember about published critiques of these texts. **Do not run Canon**: the packets are all the output you get.

**You may only insert new lines immediately before the `assess` line.** Never edit, move or delete existing lines. You may insert:
1. `objection O1: <atom>`, where `<atom>` is one of that file's exception atoms, when you judge the critical question is answered against the argument.
2. `objection O2: ~ <a stated premise's formula>`, only when a stated premise is false or seriously disputed on common knowledge.
3. `objection O3 against R: <atom>`, where `R` is a rule label and `<atom>` is a NEW sentence you declare first with `sentence <atom>: <statement of your objection>`. Use this when your objection does not fit an existing exception.
4. `equivocation On: word in X and Y`, where `word` is a symbol of the file and `X`, `Y` are labels of two statements that use it. Use this when the word means one thing in X and another in Y, so that the argument only works by sliding between the senses. The packet's same-meaning checklist offers such lines.
5. Nothing, if the argument is acceptable as it stands.

Number your objections O1, O2, … within each file (the label must be unique in the file).

Be a fair critic, not a contrarian: object only where a careful, informed reader would. Typically 0–2 objections per argument.

For every objection, add a line to `docs/experiments/x20/OBJECTIONS-A.md`: `Q## <label>: <one-sentence reason>`. For arguments you leave alone: `Q##: no objection (<reason>)`.
