# T6. The axiomatic landscape of universalization tests (exploratory, parked)

- Date: 2026-12-03
- Status: **lab, exploratory.** Engine `crates/lab/src/t6.rs`, driver `cargo run --release -p canon-lab --bin t6_explore [small|ends2|atoms3] [Axiom,…]`. Not kernel-checked. Parked by [ADR 0013](../decisions/0013-scope-general-argument-audit.md).

## Method

This follows the computer-aided method for social-choice impossibility theorems: Tang & Lin (2009), Geist & Endriss (2011), Brandt & Geist (2016), surveyed in [Geist & Peters, "Computer-aided methods for social choice theory"](https://dominik-peters.de/publications/sat-chapter.pdf). As far as we found, it has not been applied to universalization tests before.

- **Search space.** A *principle* is an arbitrary pass/fail assignment to every well-formed maxim of every structure in a finite universe, with one SAT variable per (structure, maxim). This quantifies over **all** principles, not the 14 hand-picked ones of T1.
- **Model.** Structures combine T1 and T2. Atoms carry weights. Practices collapse at a threshold, as in T2. Under M-comply, a law crowds out the other acts in its circumstances, as in T1. Some ends are necessary.
- **Axioms.** Each axiom compiles to clauses guarded by selector literals, one per axiom and one per structure the clause mentions. The search then enumerates every inclusion-minimal unsatisfiable axiom set. For each one, deletion over the structure selectors finds a minimal *base case*. The axioms are universally quantified over structures, so each impossibility holds on every class of structures that contains its base case.

## Findings (universe `small`: 2,464 structures, 5,552 variables)

1. **21 minimal impossibilities, and every one has a base case of a single structure.** Each combines a pointwise axiom pair (Exh/WeakExh/ExhN against Hi/WeakHi/HiN) with one connector (Ri, BroadPermit or Compossible). The landscape is shallow. In this model, verdicts are pinned structure by structure, and no axiom links structures in a way that creates Arrow-style depth. This is an honest negative result about the T1/T2 modelling, and the reason the track is parked.
2. **T2.1 needs only one direction of anti-tailoring.** With only the weak axioms (WeakExh, WeakHi, Form, WorldDep, WorldDepVoc, NarrowPermit, BroadPermit, Compossible, SomeFail, SomePass), there are exactly two minimal impossibilities. One is {WeakExh, WeakHi, BroadPermit}: "pass when universal adoption changes nothing", "fail when it defeats the maxim's end everywhere", and "if a narrowing is permitted, so is the broader maxim" are already jointly unsatisfiable on a structure with a threshold practice.
3. **{WeakExh, Compossible} is unsatisfiable.** Maxims whose universal adoption *changes nothing at all* can still be jointly impossible as laws: two narrow uses of one practice, each below its threshold, together above it. So a maxim-by-maxim test (the Formula of Universal Law) cannot guarantee the harmony of permitted maxims that the kingdom-of-ends formula asks for (4:436), even for idle maxims.

## The multi-agent idea (not started)

Agents with private ends, legislating jointly, turn compossibility into an aggregation problem over an independence system. For anonymous, neutral, independent, unanimous rules with harmonious output, the admissible rules are the quota rules with quota above $n(1-1/k)$, where $k$ is the size of the largest minimal incompatible set of maxims. This is Dietrich & List's quota-rule theorem ([Dietrich & List 2007, *J. Theoretical Politics*](https://journals.sagepub.com/doi/abs/10.1177/0951629807080775)), related to Nakamura (1979). The mathematics is therefore known. What might be new is the reading: fine-grained practices make $k$ large, which forces unanimity (a veto for every agent), and 4:433's "abstraction from private ends" is the domain restriction that escapes it. That needs a literature check before any claim.
