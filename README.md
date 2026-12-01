# Canon

**Canon** is a programming language for **formalizing argumentative reason**, doing for philosophical argument what Lean does for mathematics. You write arguments in `.cn` files in a readable, controlled form of English. A small trusted kernel checks them. Every conclusion reports exactly which premises it depends on.

The name comes from Kant: a *canon* is "the sum total of the a priori principles of the correct use" of a faculty of cognition (A796/B824). Logic, he says, is a canon, not an organon: it judges whether reasoning is correct, but does not by itself produce new knowledge. That is this tool's job: it checks arguments rather than supplying conclusions. See [ADR 0010](docs/decisions/0010-name-canon.md).

**First milestone:** formalize Kant's categorical imperative and machine-check it. That means deriving it from explicit premises, stating which assumptions are required, and producing countermodels that show those assumptions cannot be dropped.

> Status: **kernel under construction (M1); first theory results in [`docs/theory/`](docs/theory/).** See [`docs/ROADMAP.md`](docs/ROADMAP.md) for where we are and [`docs/PROGRESS.md`](docs/PROGRESS.md) for the log.

## Principles

1. **Small trusted kernel.** Only the kernel, written in Rust in the LCF style, can create theorems. Everything else is untrusted: the parser, the elaborator, tactics, automation, model finders, and LLM assistants. See [ADR 0002](docs/decisions/0002-lcf-kernel-in-rust.md).
2. **Readable surface.** Source files read like careful English prose. The grammar is deterministic, and ambiguity is an error, never a guess. See [ADR 0003](docs/decisions/0003-controlled-natural-language-surface.md).
3. **Assumptions are first-class.** Every theorem carries the exact set of premises and axioms it uses. "Is the categorical imperative valid?" turns into "valid *relative to which premises*, and which of those can be dropped?"
4. **Validity ≠ fidelity.** The machine checks validity. Whether a formalization faithfully says what Kant says is an interpretive question. We handle it with citations, alternative readings, and human review, and we track it separately.
5. **Layered reason.** The core is deductive (higher-order logic, then modal and deontic logic on top). A defeasible layer for objections, rebuttals, and argumentation semantics comes later. See [ADR 0004](docs/decisions/0004-layered-logic.md).

## Repository map

| Path | Purpose |
|---|---|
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
| `crates/lab` | `canon-lab`: the untrusted prototype used by the theory track |
