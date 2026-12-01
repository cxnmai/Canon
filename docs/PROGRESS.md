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
