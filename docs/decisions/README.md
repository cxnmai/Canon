# Architecture Decision Records

One file per decision: `NNNN-kebab-title.md`. Never edit the substance of an accepted ADR. To change a decision, write a new ADR that supersedes the old one, and set the old one's status to `Superseded by NNNN`.

| ADR | Title | Status |
|---|---|---|
| [0001](0001-repository-as-memory.md) | Repository is the project memory | Accepted |
| [0002](0002-lcf-kernel-in-rust.md) | Standalone language with an LCF-style kernel in Rust | Accepted |
| [0003](0003-controlled-natural-language-surface.md) | Controlled-natural-language surface syntax | Accepted |
| [0004](0004-layered-logic.md) | Layered logic: deductive core, defeasible layer later | Accepted |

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
