# Canon

**Canon** is a programming language for **formalizing and auditing arguments**, doing for argument what Lean does for mathematics. You write arguments in `.cn` files in a readable, controlled form of English. A small trusted kernel checks them. Every conclusion reports exactly which premises it depends on.

The name comes from Kant: a *canon* is "the sum total of the a priori principles of the correct use" of a faculty of cognition (A796/B824). Logic, he says, is a canon, not an organon: it judges whether reasoning is correct, but does not by itself produce new knowledge. That is this tool's job: it checks arguments rather than supplying conclusions. See [ADR 0010](docs/decisions/0010-name-canon.md).

**What it does:**
- **Deductive audit.** For each claim, Canon reports what it rests on: the premises used and unused, any assumption nobody declared, the logical axioms used, a consistency witness, and whether each premise is needed.
- **When a claim does not follow,** Canon gives a certified counterexample, the unstated assumptions that would complete the argument, and alternative readings that would change the verdict.
- **Defeasible arguments** (rules with exceptions, objections, replies, preferences) are evaluated in a layer whose every step is a kernel theorem. Canon reports which objections decide the outcome and which critical questions are still open.

Kant's categorical imperative was the original target; it is now one case study ([ADR 0013](docs/decisions/0013-scope-general-argument-audit.md)).

**Start with the [tutorial](docs/TUTORIAL.md).** `cargo build --release -p canon-cli`, then `target/release/canon check examples/tutorial/01-does-it-follow.cn`.

> Status: the kernel, automation, the certified audit, controlled English (v0) and the defeasible layer work. They are tested on real arguments in [`docs/experiments/`](docs/experiments/README.md). See [`docs/ROADMAP.md`](docs/ROADMAP.md) for where we are and [`docs/PROGRESS.md`](docs/PROGRESS.md) for the log.

## Principles

1. **Small trusted kernel.** Only the kernel, written in Rust in the LCF style, can create theorems. Everything else is untrusted: the parser, the elaborator, tactics, automation, model finders, and LLM assistants. See [ADR 0002](docs/decisions/0002-lcf-kernel-in-rust.md).
2. **Readable surface.** Source files read like careful English prose. The grammar is deterministic, and ambiguity is an error, never a guess. See [ADR 0003](docs/decisions/0003-controlled-natural-language-surface.md).
3. **Assumptions are first-class.** Every theorem carries the exact set of premises and axioms it uses. "Is the categorical imperative valid?" turns into "valid *relative to which premises*, and which of those can be dropped?"
4. **Validity ≠ fidelity.** The machine checks validity. Whether a formalization faithfully says what Kant says is an interpretive question. We handle it with citations, alternative readings, and human review, and we track it separately.
5. **Layered reason.** The core is deductive (higher-order logic). On top of it sits a defeasible layer for rules with exceptions, objections and replies, with grounded semantics and ABA+ preferences. See [ADR 0004](docs/decisions/0004-layered-logic.md) and [ADR 0015](docs/decisions/0015-defeasible-layer-v1.md).
6. **Judgement is stated, not hidden.** Canon never decides whether a premise is true or an objection is right. Those enter as explicit, attackable statements, and Canon certifies what follows from them.

## Repository map

| Path | Purpose |
|---|---|
| [`docs/TUTORIAL.md`](docs/TUTORIAL.md) | **Start here** to use Canon: three short examples |
| [`docs/language/spec.md`](docs/language/spec.md) | Language reference: every statement, the English fragment, and how to read reports (examples checked in CI) |
| [`AGENTS.md`](AGENTS.md) | **Start here** if you are a contributor (human or AI agent): working protocol and rules |
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | Milestones, tasks, acceptance criteria, and current status |
| [`docs/PROGRESS.md`](docs/PROGRESS.md) | Append-only dated work log |
| [`docs/decisions/`](docs/decisions/) | Architecture Decision Records (ADRs) |
| [`docs/research/`](docs/research/) | Research surveys that back the design |
| [`docs/kant/`](docs/kant/) | The Kant formalization plan, premise catalog, and interpretive notes |
| [`docs/theory/`](docs/theory/) | Original formal results (characterization theorems, countermodels) |
| [`docs/kernel/spec.md`](docs/kernel/spec.md) | Normative specification of the trusted kernel |
| [`examples/showcase.cn`](examples/showcase.cn) | The smallest Canon file that uses every capability, each tagged as working or planned |
| `crates/kernel` | `canon-kernel`: the trusted kernel (the only code that can create theorems) |
| `crates/syntax` | `canon-syntax`: core notation, an unambiguous, exactly re-parseable notation for kernel terms (untrusted) |
| `crates/logic` | `canon-logic`: the bool theory defined from equality, plus derived rules (untrusted; produces kernel theorems) |
| `crates/audit` | `canon-audit`: certified countermodels, consistency witnesses and premise reports (untrusted search, kernel-checked results) |
| `crates/cli` | `canon`: the command line (`canon check`, `canon questions`) |
| `crates/english` | `canon-english`: controlled-English parser (untrusted; ambiguity is an error) |
| `crates/argue` | `canon-argue`: the defeasible layer (ABA over kernel theorems, grounded semantics, preferences) |
| `crates/lab` | `canon-lab`: the untrusted prototype used by the theory track |
