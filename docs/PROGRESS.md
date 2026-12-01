# Progress log

Append-only. Newest entry at the **bottom**. One entry per unit of work.

Template:

```markdown
## YYYY-MM-DD: <short title>
- **Who:** human name / agent + model
- **Did:** what changed (files, features)
- **Evidence:** commands run and their results (tests, builds, checks)
- **Next:** the next concrete task
- **Blockers / risks:** anything the next person must know
```

---

## 2026-12-01: Project bootstrap and planning decisions
- **Who:** omp agent (claude-opus-5-5), with the user
- **Did:** Created the repository skeleton: `README.md`, `AGENTS.md` (the working protocol), `docs/ROADMAP.md` (draft), this log, and ADRs 0001–0004. The user made these decisions:
  - Standalone language with its own LCF-style kernel in **Rust** (not a Lean DSL).
  - Surface syntax must be simple and close to natural language (a controlled English).
  - Layered logic: deductive core first, defeasible argumentation later.
  - The Kant milestone covers all five targets: the FUL derivation, the contradiction tests on the four examples, equivalence of the formulas, Groundwork III, and countermodels/minimal premise sets.
  - Push directly to `main`.
- **Evidence:** No code yet. Toolchain check: only Python 3.11, Node 20, and gh are installed. There is no Rust toolchain, so M0 must install one via rustup.
- **Next:** Finish research surveys R1–R6 (`docs/research/`), then R7, the synthesis.
- **Blockers / risks:**
  - The first attempt at the six research surveys was lost. The dev machine has **473 MB RAM and no swap**, and the Linux OOM killer killed the whole omp process twice (`dmesg`: `Out of memory: Killed process 1835 (omp) anon-rss:326792kB`, then pid 2218), taking all six parallel subagents with it. Fixes: added a 2 GB swapfile (`/swapfile`, in `/etc/fstab`) and reduced research to two agents at a time. See the environment notes in `AGENTS.md`.
  - The `claude-fable-5-2` model returns `429 credits_required` on this account. The default model role is now `claude-opus-5-5`.

## 2026-12-01: M0 workspace & CI; session moved to a new machine
- **Who:** omp agent (claude-opus-5-5)
- **Did:** The session moved from the 473 MB box to a 31 GB machine. The research subagents did not survive the move. Of the earlier attempt, only a partial `research/01-trusted-kernels.md` (Findings §1–6) remained. All six surveys were relaunched in parallel. Meanwhile, completed M0:
  - Cargo workspace (`Cargo.toml`, edition 2024, `unsafe_code = "forbid"`) with a single crate, `crates/kernel` (`fr-kernel`, no dependencies, docs only for now).
  - `rust-toolchain.toml` pinned to `1.99.0`. Pinning `1.99` made rustup try to install 1.99.1, which collided with a partially installed `1.99` toolchain already on the machine. The exact pin avoids that.
  - `scripts/kernel-budget.sh` (2,000 code lines, overridable via `KERNEL_LINE_BUDGET`) and `.github/workflows/ci.yml`.
- **Evidence:** `cargo fmt --all --check`: ok. `cargo clippy --workspace --all-targets -- -D warnings`: ok. `cargo test --workspace`: 0 tests, ok. `bash scripts/kernel-budget.sh`: `kernel: 0 code lines (budget 2000)`. With `KERNEL_LINE_BUDGET=-1` it exits 1 as intended.
- **Next:** Land surveys R1–R6, then R7 (synthesis and the kernel-logic ADR), then M1.
- **Blockers / risks:** CI has not run on GitHub yet. Check the first Actions run after this push.

## 2026-12-01: Research R1–R6 and synthesis R7
- **Who:** omp agent (claude-opus-5-5), with 6 parallel research subagents (claude-sonnet-5-5)
- **Did:**
  - Six surveys in `docs/research/` (about 47k words total), plus `00-synthesis.md` and `README.md`.
  - ADRs 0005 (HOL kernel, HOL Light rule set), 0006 (premises as hypotheses, consistency witnesses, kernel-checked countermodels), 0007 (core notation + bidirectional controlled English), and 0008 (Kant methodology).
  - Roadmap rewritten with concrete M1–M10 tasks and a parallel docs-only track K0 (premise catalog, Ak verification).
  - Corrected survey 01's claim crediting "Claude Opus 4.6" with seven Rocq proofs of False. Rocq's `dev/doc/critical-bugs.md`, fetched 2026-12-01, credits 5 entries to OpenAI and 3 to Claude Opus 5 or Opus/Fable assisting human developers.
- **Evidence:** All six report files are complete, with sources sections. `CNLResearch-2` hit a `429 rate_limit_error` *after* writing its full report (8,657 words, all sections present), so only its summary reply was lost. Abbott's FUL wording in `docs/kant/README.md` matches survey 05's verified quote (Abbott Sec II ¶33).
- **Next:** M1, starting with `docs/kernel/spec.md`. In parallel, K0 (needs a human or a careful agent with access to an Ak-paginated text).
- **Blockers / risks:** The surveys have not been reviewed by a human. Many Ak citations in survey 05 are `[m]` (unchecked). Project Gutenberg was down, so the Abbott edition is unconfirmed. See the risk register in `research/00-synthesis.md` §3.
