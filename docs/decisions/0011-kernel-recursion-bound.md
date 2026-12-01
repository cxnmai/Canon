# 0011. Kernel traversals: bounded recursion and memoization instead of explicit stacks

- Status: Accepted
- Date: 2026-12-01
- Supersedes: the clause "Traversals use explicit stacks with a bounded term depth" of [ADR 0005](0005-hol-kernel.md) (the rest of 0005 stands)

## Context
ADR 0005 asked for explicit-stack traversals. The first kernel used recursion bounded by a term-depth limit. The independent review of 2026-12-01 ([`../kernel/reviews/2026-12-01.md`](../kernel/reviews/2026-12-01.md)) found three problems:
- **R1:** the depth bound did not count type nesting, so comparing two admissible terms could overflow a 2 MiB debug stack.
- **R2:** types had no bound at all, so even dropping one could overflow.
- **R3:** traversals were exponential on shared subterms.

Explicit stacks would fix R1 and R2 but not R3. They would also roughly double the size of every traversal in the trusted base.

## Decision
- Keep recursive traversals. They are short and easy to audit.
- Make the bound cover everything a traversal recurses into. Every `Type` is at most `MAX_DEPTH` deep (constructors refuse deeper types). A term node's depth is `1 + max(children, its type)`.
- Memoize every traversal on node identity (`Arc` pointer): visited sets for checks, memo maps for rebuilds, and sets of known-equal pointer pairs for comparison. All of this is `std`-only.
- Regression tests in `crates/kernel/tests/review_2026_12_01.rs` run the worst admissible case on a 2 MiB stack in a debug build, and 2⁴⁰-node trees in milliseconds.

## Consequences
- The trusted base stays recursive and small: 893 lines after the change, within the 2,000 budget.
- `MAX_DEPTH` now limits terms and their types together. Realistic arguments are nowhere near it.
- If a future platform has a smaller stack, lower `MAX_DEPTH` and re-run the R1 test.
