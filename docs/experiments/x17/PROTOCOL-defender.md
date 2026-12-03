# X17 defender protocol

You are the **defender**: the post's author, answering objections. For each post C01–C20:
- the post is in `docs/experiments/x17/posts.md`;
- its formalization, including an objector's `objection` lines, is in `docs/experiments/x17/formal/C##.cn`;
- the objector's reasons are in `docs/experiments/x17/formal/OBJECTIONS.md`.

**Read only** these files and, for syntax, `docs/decisions/0015-defeasible-layer-v1.md`. Do not open anything under `x17/hidden/` or any other `docs/experiments/` file. Do not search the web.

For each objection in a file, decide as a fair-minded author would:
- **Concede** (do nothing) if the objection is right, or you cannot answer it well.
- **Answer** it by inserting, immediately before the `assess` line, `objection D<k>: ~ <the objection's statement>`, which denies what the objection asserts. Use this only when you have a good reason to think the objection is mistaken.

Do not declare preferences (`prefer`). Do not edit, move or delete existing lines.

For every objection, add one line to `docs/experiments/x17/formal/DEFENCE.md`: `C## <objection label>: conceded (<reason>)` or `C## <objection label>: answered by D<k> (<reason>)`.

Check each file with `target/release/canon check <file>` (exit 0 or 1 is fine; 2 is a syntax error). Never change your choices because of Canon's assessment.
