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

## 2026-12-01: Research R1 (trusted kernels) and R5 (Kant) landed
- **Who:** omp agent (claude-opus-5-5) via research subagents
- **Did:** Added `docs/research/01-trusted-kernels.md` (about 7.6k words) and `docs/research/05-kant-categorical-imperative.md` (about 12k words).
  - R1 recommends the HOL Light logic: 10 primitive rules, 2 definitional principles, and 3 axioms recorded as tracked postulates. Bound variables use de Bruijn indices. `Thm` lives in its own crate with private fields. Each theorem carries its hypotheses plus a postulate/oracle tag set, in the style of HOL4 `Tag`. Proofs are exported to OpenTheory so they can be re-checked independently. Modal and deontic logic are definitional embeddings on top. Countermodels are certified as kernel theorems `⊢ ¬(∀params. Γ∖{P} ⇒ C)`.
  - R5 maps the Groundwork with Akademie page.line anchors checked against the korpora.org Akademie text, covers the main interpretations (logical, teleological, and practical contradiction; Kleingeld; Braham and van Hees 2015), and includes a premise catalog P1–P50, 16 definitions, and counterexamples X1–X8 to use as regression tests.
- **Evidence:** Each report has Key takeaways, Findings, Recommendations, Open questions, and Sources. Sources it could only partly access are marked in the reports (Korsgaard 1985 came via secondary sources; some items are flagged `[unverified]`).
- **Next:** R2 (CNL) and R3 (deontic) are in progress. Then R4 and R6, then the R7 synthesis.
- **Blockers / risks:** None new. Research runs two agents at a time because of the memory limit.
