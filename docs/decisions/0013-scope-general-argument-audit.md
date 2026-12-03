# 0013. Scope: a general language for auditing arguments; Kant becomes a case study

- Status: Accepted
- Date: 2026-12-03
- Supersedes: the "first milestone: formalize Kant's categorical imperative" goal in the README and the M6–M9 ordering in the ROADMAP. ADRs 0008 (Kant methodology) and 0009 (no intuition premises) stay in force for the Kant case study. 0009 also applies to every argument.

## Context
The project was organized around one target, proving Kant's categorical imperative. On 2026-12-03 the user asked to stop focusing on Kant and to work on formalizing reasoning broadly.

Almost everything built so far is already domain-general. That includes the kernel, premise tracking, core notation, the bool library with tracked classical logic, finite types, and the certified audit (countermodels, consistency witnesses, the premise report with minimality). The Kant-specific parts are the theory track (T1, T2, T6), `docs/kant/`, and milestones M6–M9.

A first non-Kant example, theological fatalism (`crates/audit/examples/fatalism.rs`), shows the general value. Its two scope readings get different verdicts: one is refuted by a kernel-certified 2-world countermodel, and the other is valid but rests on exactly the contested premise. No change to the kernel or the audit was needed, apart from listing unused premises in the report.

## Decision
- Canon's goal is **auditing arguments in general**. A user writes premises and claims, and Canon reports what each claim rests on: unused premises, undeclared assumptions, postulates, a consistency witness, and whether each premise is needed. Every countermodel and witness is checked by the kernel.
- Milestone order: **automation** (so that users don't write proofs rule by rule), then the **`canon check` CLI**, then the **modal/deontic library** (M4), then **controlled English** (M5), then the **argumentation layer** (M10).
- A **corpus track (C)** of short, diverse arguments replaces the single Kant target as the driver and the regression suite. Kant (M6–M9, K0, T1–T6) is one entry in it and is parked.

## Consequences
- Progress is measured by how many corpus arguments `canon check` handles end to end, not by Kant milestones.
- The theory track is parked. Its results stay in `docs/theory/`, and CI keeps checking that the generated T1/T2 tables are current.
- `examples/showcase.cn` keeps its Kant content for now as one worked example. Making it domain-neutral is a corpus task.
