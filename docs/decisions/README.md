# Architecture Decision Records

One file per decision: `NNNN-kebab-title.md`. Never edit the substance of an accepted ADR. To change a decision, write a new ADR that supersedes the old one, and set the old one's status to `Superseded by NNNN`.

| ADR | Title | Status |
|---|---|---|
| [0001](0001-repository-as-memory.md) | Repository is the project memory | Accepted |
| [0002](0002-lcf-kernel-in-rust.md) | Standalone language with an LCF-style kernel in Rust | Accepted |
| [0003](0003-controlled-natural-language-surface.md) | Controlled-natural-language surface syntax | Accepted |
| [0004](0004-layered-logic.md) | Layered logic: deductive core, defeasible layer later | Accepted |
| [0005](0005-hol-kernel.md) | Kernel logic: classical HOL with HOL Light's rule set | Accepted |
| [0006](0006-premises-consistency-countermodels.md) | Premises, consistency witnesses, and kernel-checked countermodels | Accepted |
| [0007](0007-surface-syntax-layers.md) | Surface syntax: core notation plus a bidirectional controlled English | Accepted |
| [0008](0008-kant-methodology.md) | Kant formalization methodology | Accepted |
| [0009](0009-premise-justification.md) | Premise justification types: no appeal to intuition | Accepted |
| [0010](0010-name-canon.md) | The language is called Canon; source files use `.cn` | Accepted |
| [0011](0011-kernel-recursion-bound.md) | Kernel traversals: bounded recursion and memoization instead of explicit stacks | Accepted (supersedes one clause of 0005) |
| [0012](0012-excluded-middle-postulate.md) | Classical logic enters as the named postulate `EXCLUDED_MIDDLE` | Accepted (supersedes the derivation route of 0005) |
| [0013](0013-scope-general-argument-audit.md) | Scope: a general language for auditing arguments; Kant becomes a case study | Accepted (supersedes the Kant-first goal) |

## Template

```markdown
# NNNN. Title

- Status: Proposed | Accepted | Superseded by NNNN
- Date: YYYY-MM-DD

## Context
What forces are at play; link research in docs/research/.

## Decision
What we will do.

## Consequences
What becomes easier, what becomes harder, what risks we accept.
```
