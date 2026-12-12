# Contributor & Agent Protocol

This project runs for a long time, across many sessions, humans, and AI agents. Nobody carries memory between sessions. **The repository is the memory.** Follow this protocol so the next person can pick up where you stopped.

## 1. Orient (every session, before any work)

1. Read [`README.md`](README.md) for the vision and principles.
2. Read [`docs/ROADMAP.md`](docs/ROADMAP.md). The **Current focus** section names the active milestone and the next unchecked tasks.
3. Read the last 3 entries of [`docs/PROGRESS.md`](docs/PROGRESS.md) to see what just happened, what is in flight, and what is blocked.
4. Skim [`docs/decisions/`](docs/decisions/) titles. Do not contradict an accepted ADR without writing a new ADR that supersedes it.
5. Before you design something, read the relevant [`docs/research/`](docs/research/) survey.

**Tutoring sessions.** When the owner asks to be tutored or to resume learning, skip the steps above. Read [`docs/learning/README.md`](docs/learning/README.md) and [`docs/learning/LOG.md`](docs/learning/LOG.md), follow the `socratic-tutor` skill, and update `LOG.md` and commit after every level change and every few exchanges (there are no session boundaries; the owner may stop at any point).

## 2. Work

- Pick the **first unchecked task** in the current milestone, unless the user directs otherwise.
- Keep each change small enough to commit and push within one session.
- If you learn something that changes the plan, update `ROADMAP.md` in the same commit.
- If you make an architectural choice (one that is hard to reverse or affects many files), add an ADR to `docs/decisions/` using `NNNN-kebab-title.md` and the template in [`docs/decisions/README.md`](docs/decisions/README.md).
- **Keep [`examples/showcase.cn`](examples/showcase.cn) current.** It is the smallest file that uses every user-facing capability once. In the same commit that adds or changes a capability, update the file and the block's status tag (`[works]` or `[planned Mn]`). Once the parser exists (M5), CI runs `canon check` on it.

## 3. Record & push (end of every work unit)

1. Tick or update the task in `docs/ROADMAP.md`.
2. Append an entry to `docs/PROGRESS.md` using the template at the top of that file. Include what changed, the evidence (the commands you ran and their results), what comes next, and any blockers.
3. Commit with a clear subject (`area: what changed`) and **push to `origin main`**. We push directly to `main`; there are no long-lived branches.
4. Never leave work unpushed at the end of a session. If the work is incomplete, push it anyway behind a clearly marked task in the roadmap. Code must still build and tests must still pass.

## 4. Hard rules

### Kernel (trusted computing base)
- Only `crates/kernel` can construct a `Thm`. Its fields stay private, and no `unsafe` is allowed in the kernel.
- Every kernel change needs (a) tests that include adversarial cases that **must fail**, (b) a note in `PROGRESS.md`, and (c) a check that the kernel stays within its line budget (see ADR 0002).
- Never add a kernel axiom to make a proof go through. Premises belong in source files as declared premises, where they are tracked and reported.

### Library & formalizations
- Every Kant premise needs a source citation in Akademie pagination (e.g. `Ak 4:421`) and a note on which interpretation it encodes. See [`docs/kant/`](docs/kant/).
- Do not weaken a claim's statement to make it provable without recording the change in the premise catalog. A weakened claim is a different claim.
- Watch for trivial validity. If a theorem's premises are jointly inconsistent, it proves nothing. Every premise set used in a headline result needs a **consistency witness** (a model).
- Every headline result reports its **minimal premise set**, with a countermodel for each premise it needs.

### Engineering
- Rust stable, managed as a cargo workspace. Run `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test` before pushing. These are enforced in CI once milestone M0 lands.
- Tests must be deterministic.
- No LLM or other nondeterministic component may sit in the trusted path. AI may *propose* formalizations and proofs; only the kernel *accepts* them.

## 5. Writing style for docs

- Use dates in ISO format (`2026-12-01`).
- Say what was observed, not what was hoped. Mark speculation as such.
- Cite sources with URLs, and never invent citations.

## 6. Environment notes

- **Toolchain:** Rust is pinned in `rust-toolchain.toml`, and rustup installs it automatically. Before pushing, run `bash scripts/ci.sh`, which runs exactly what CI runs: fmt, clippy, tests, the kernel budget, the T1/T2 results diffs, and `canon check` on every `examples/corpus/*.cn` file. If you change `crates/lab`, regenerate the results files (`report > T1-results.md`, `report_t2 > T2-results.md`).
- **Research includes experiments.** Hypotheses about the system are tested, not just argued: follow [`docs/experiments/README.md`](docs/experiments/README.md) and write the prediction down before running anything.
- **Low-memory machines:** on 2026-12-01 the original dev box (473 MB RAM, no swap) had its agent process OOM-killed twice while running six parallel subagents. On small machines, add swap, run at most 2 subagents at a time, and avoid headless browsers. The current dev machine (31 GB RAM) has no such limit.
- Do not use the `claude-fable-5-2` model. It returns `429 credits_required` on this account.
