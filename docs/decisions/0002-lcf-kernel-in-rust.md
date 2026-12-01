# 0002. Standalone language with an LCF-style kernel in Rust

- Status: Accepted
- Date: 2026-12-01

## Context
The alternatives were (a) a DSL embedded in Lean 4, (b) a standalone language with its own kernel, and (c) a hybrid of the two. The user chose (b) in Rust. That gives us full control over the syntax and the logics, and we accept the soundness burden and a longer path to the first ethics results.

## Decision
- Implement the language in Rust as a cargo workspace.
- Follow the LCF architecture. An abstract `Thm` type can only be constructed by a small set of primitive inference rules in `crates/kernel`. All other components build theorems by calling those rules, so they cannot introduce unsoundness. At worst they fail to find a proof.
- Each `Thm` records its hypotheses and the set of declared premises/axioms it transitively depends on. This set powers the assumption audit.
- The kernel logic is still to be confirmed by research (see `docs/research/01-trusted-kernels.md`). The working assumption is classical higher-order logic (simple type theory) in the style of HOL Light, with modal and deontic logics added as *definitions* on top (shallow semantic embedding), not as kernel extensions.
- Mitigate owning soundness by (1) keeping the kernel small (target: under 2,000 lines of Rust, no `unsafe`, no dependencies), (2) adversarial test suites, and (3) later, exporting proofs to a format an existing independent checker can verify (e.g. OpenTheory or Dedukti).

## Consequences
- Months of infrastructure work before any ethics is formalized. Philosophy work (the Kant premise catalog) can proceed in parallel, in prose.
- There is no existing library ecosystem, so we must build the logic library ourselves.
- We get full freedom over syntax, error messages, and audit and countermodel tooling.
