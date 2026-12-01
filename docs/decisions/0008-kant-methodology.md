# 0008. Kant formalization methodology

- Status: Accepted
- Date: 2026-12-01

## Context
Surveys [05](../research/05-kant-categorical-imperative.md), [05b](../research/05b-kant-categorical-imperative-second-survey.md) and [06](../research/06-prior-formalizations.md) found the following:
- Nobody has *derived* FUL. Singh (2022) and Olson (2026) axiomatize it.
- No published formalization covers equivalence of the formulas or Groundwork III.
- The literature has at least five live readings of the contradiction test.
- Kant holds that the categorical imperative is synthetic a priori, not a logical truth.
- A proved target theorem is weak evidence on its own (Rushby, Garbacz).

## Decision
1. **A family of formalizations, not one.** Interpretive choices are named options: the reading of the contradiction test (logical, teleological, practical, volitional, causal), the maxim description level, the ought-implies-can reading, and the equivalence mode. Theorems are stated per option, and each option's premises are separate catalog entries. A weakened or altered premise gets a new id.
2. **Maxims are structured data.** A record `Maxim { agent-kind, act, circumstance, end }` defined in the library through HOL's type-definition principle (ADR 0005), with `universalize` a defined function. Universalization builds a *theory extension*: the maxim is added as a law of nature to an explicit, named background theory of nature, which is itself made of premises.
3. **Separate modalities.** Conceivability in a system of nature, rational willing, ability/choice, and practical ought are distinct operators. Conflating them is the most likely route to a spurious "proof" (survey 03).
4. **Four-part verdict for every headline result:**
   1. *validity*: a kernel theorem and its premise set;
   2. *consistency*: a kernel-checked witness (ADR 0006);
   3. *minimality*: a countermodel for each premise, or "not shown necessary";
   4. *fidelity*: what the formal conclusion does and does not capture, with the citations and fidelity tag of each premise.
5. **Required negative controls:**
   - FUL is *not* derivable from logic plus definitions alone (Kant's synthetic a priori claim), shown by a countermodel.
   - Tailored-maxim and parody adversaries must fail the tests under each reading.
   - Benchmarks with known truth values from survey 06 (Gödel original: inconsistent; Scott's variant: consistent; Chisholm's paradox: behaves as in the literature; Singh's property tests).
6. **Sources:** cite Kant by Akademie pagination, with page.line where possible (korpora.org). Quote the public-domain Abbott translation, with our own Ak concordance, since Abbott has no Ak numbers. A premise may support a headline result only after its Ak citation has been checked against a text (survey 05b marks unchecked ones `[m]`).
7. **LLMs propose and the kernel decides.** AI may draft formalizations and English renderings. Fidelity judgments are made by humans and recorded in `docs/kant/interpretations.md`.

## Consequences
- More results to state and maintain, one per option. In exchange, the project can answer "under which reading does Kant's verdict on example X hold, and what does it rest on?", which is the user's actual question.
- Goal (a) is genuinely new ground. The derivation from 4:420–421 depends on an "exhaustion" premise and a contested "conformity → universalizability" bridge (survey 05 P10–P12 = 05b P7–P9), which must be tested for necessity first.
