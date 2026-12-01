# Research synthesis (R7)

- Date: 2026-12-01
- Inputs: surveys [01](01-trusted-kernels.md) kernels · [02](02-controlled-natural-language.md) controlled English · [03](03-modal-deontic-logics.md) modal/deontic logic · [04](04-argumentation-theory.md) argumentation · [05](05-kant-categorical-imperative.md) + [05b](05b-kant-categorical-imperative-second-survey.md) Kant scholarship (two independent surveys) · [06](06-prior-formalizations.md) prior formalizations
- Outputs: ADRs [0005](../decisions/0005-hol-kernel.md), [0006](../decisions/0006-premises-consistency-countermodels.md), [0007](../decisions/0007-surface-syntax-layers.md), [0008](../decisions/0008-kant-methodology.md), and the revised [roadmap](../ROADMAP.md).

## 1. Where the surveys agree

The six surveys were written independently, and they agree on the architecture:

| Decision | Supported by | ADR |
|---|---|---|
| Kernel logic is classical HOL with HOL Light's 10 primitive rules and 2 definitional principles. No inductive types or computation in the kernel. | 01, 03, 06 | 0005 |
| Locally nameless terms. Overflow-safe cached data. `Thm` lives in its own crate with private fields. | 01 | 0005 |
| Modal, deontic, agency and volition logics are *shallow embeddings* (definitions over a type of worlds). Frame conditions and bridge principles are named assumptions, never axioms. | 01, 03, 06 | 0005, 0006 |
| Premises are first-class. Every theorem reports exactly the premises it used, computed by the kernel and not by after-the-fact tooling. | 01, 03, 05, 06 | 0006 |
| "Used" ≠ "needed". Minimality requires a countermodel for each premise. Every premise set needs a consistency witness. | 01, 03, 05, 06 | 0006 |
| Countermodels must be checkable, not just a solver's say-so. | 01, 03, 06 | 0006 |
| The controlled English is untrusted. It is a bidirectional layer over an unambiguous core notation. Unique parse or error, and every statement is echoed back. | 01, 02, 06 | 0007 |
| A maxim is structured data (agent, act, circumstance, end), and universalization is a defined function. | 03, 05, 06 | 0008 |
| The contradiction test is a *family* of named readings (logical, teleological, practical, volitional, causal), not one definition. | 05, 06 | 0008 |
| Every result reports four things: validity, consistency, minimality, and a fidelity statement. | 06 | 0008 |
| The defeasible layer is ASPIC+ over an assumptions representation, with grounded semantics and last-link preferences by default. Strict rules are kernel theorems, and attacks are computed. | 04 | roadmap M10 (ADR when work starts) |

## 2. Tensions between surveys, and how they are resolved

1. **A `Maxim` datatype "in the kernel" (06, option B) vs no datatypes in the kernel (01).** *Resolved:* `Maxim` is a record type introduced in the *library* through HOL's type-definition principle. This gets 06's benefit, a cheap and trustworthy definitional `universalize`, without growing the kernel. 06's "kernel-level" wording means "definitional, not axiomatic", and the type definition provides that.
2. **A "small trusted evaluator" for countermodels (03) vs kernel-certified countermodels (01, 06).** *Resolved in favor of the kernel.* A separate evaluator would be a second trusted base. Instead, a countermodel is an *instantiation* of the premise parameters with concrete definitions over finite types. The kernel proves the premises and the negated conclusion under that instantiation. The SAT model finder only proposes instantiations. See ADR 0006.
3. **Naming collision.** ADR 0004 calls the *logic* layers L0–L3, and survey 02 calls the *syntax* layers L0–L2. *Resolved:* the syntax layers are named **kernel terms / core notation / controlled English** (ADR 0007), and "L0–L3" keeps its ADR 0004 meaning.
4. **"Plan for two independent checkers" (01, first draft).** This was weakened by the 2026 Lean/nanoda incident, in which the independent checker missed the same bug. *Resolved:* exporting to OpenTheory is a cheap *diversity* measure, not proof. The main defenses are a small kernel and adversarial tests. Survey 01 now cites both 2026 Rocq bug waves against primary sources: Stérin with Claude Opus 4.6, then the later `critical-bugs.md` entries.
5. **ASPIC+ needs a consequence relation closed under contraposition (04).** Classical HOL has this. But *contrariness declarations* between embedded deontic formulas must be kernel-checked lemmas (`⊢ ¬(a ∧ b)`), not assertions. This is recorded for M10.
6. **"cannot will" (02 ↔ 05).** The contradiction-in-will test turns on `¬◇ will φ` vs `◇ will ¬φ`. The controlled English must refuse bare *can/cannot* unless the lexicon fixes which modality is meant (02, takeaway 4).

## 3. Risk register

| # | Risk | Source | Mitigation / where tracked |
|---|---|---|---|
| R-1 | The contradiction-in-conception test may need a *causal or teleological theory of nature*, not only Kripke accessibility. Most of the assumption inventory will live in that background theory. | 03, 05 | Model the universalized world as a *theory extension* (add the maxim as a law of nature, then check consistency and whether the end is defeated). The nature theory consists of named assumptions. M4/M7. |
| R-2 | Maxim individuation (the "relevant description" problem) drives most false positives and negatives. The equivalence results may be sensitive to it. | 03, 05, 06 | Fix a description level explicitly, as an interpretive option. Include tailored-maxim adversaries as negative controls. M7. |
| R-3 | Kant holds the CI is synthetic a priori, so a faithful encoding must *fail* to derive FUL from logic alone. | 05 | Negative regression test: FUL has a countermodel with no Kant premises. ADR 0008. |
| R-4 | Hidden premises in the 4:420–421 derivation: "exhaustion" (an imperative contains only law + necessity of conformity) and the contested "conformity → can will as universal law" bridge (Hegel, Hill). | 05, 05b | Survey 05 P10–P12 (= 05b P7–P9), made explicit and tested for necessity first. M6. |
| R-5 | Singh (2022) found FUL inconsistent for ill-formed maxims. | 06 | Well-formedness is a named premise or definition with its own consistency witness. M6. |
| R-6 | Which ought-implies-can reading Kant holds is open (10 readings in van Berkel & Lyon). | 03 | Each reading is a named bridge. The GW III results report which ones they need. M9. |
| R-7 | Many Ak citations in survey 05b are marked `[m]` (from memory). Survey 05's page.line anchors were checked against korpora.org. | 05, 05b | Parallel track K0: verify before any premise is used in a headline result. |
| R-8 | Rust SAT crate maintenance (`cadical` binding has few users; `splr` lost incremental mode; `varisat` cadence unknown). | 03 | `SatBackend` trait; vendor if needed. The solver is untrusted anyway. M3. |
| R-9 | A misread statement is as harmful as a kernel bug. | 01, 02 | Pollack-consistent printer, an echo of every premise, and round-trip property tests. ADR 0007. |
| R-10 | Subagent model rate limits (one survey hit a 429 after writing its file). | session log | Agents write reports to disk incrementally. |

## 4. Open items carried forward

- **Equivalence modes:** meaning, interderivability, and extensional equivalence each need separate bridging premises (05). This becomes M8's structure.
- **GW III:** a dependency graph with a known failure point (the 4:450 circle) and the two-standpoints patch (05). M9 shows the argument goes through *only* with the standpoint premises.
- **Gensler's "don't-combine" form** is a candidate judgment form for contradiction in will (06). Evaluate it in M7.
- **Public-domain translation:** Abbott's translation (Project Gutenberg ebook #5682). Which edition and year to cite (1873 first edition vs later printings) is unconfirmed, because Gutenberg was down on 2026-12-01. Abbott has no Ak numbers, so we need our own concordance (K0).
- **Unverified sources:** each survey lists its `[unverified]` items in its Sources section. Anything a headline result relies on must be verified first.

## 5. Critical evaluation: where the surveys are wrong or too weak

Added after the user's directive to treat research as a starting point and go beyond it. Results are in [`../theory/`](../theory/).

1. **"Will as a KD modal operator" (03, takeaway 8; 05 takeaway 4) is wrong for Kant.** A normal operator is closed under logical consequence (axiom K plus necessitation), so willing an act would mean willing every foreseen side effect (the side-effect problem). Kant's principle (4:417.08) licenses closure only under *necessary means in one's power*. The T1 bridges (Hi, HiN) use exactly that restricted closure. A will logic built from it is theory task T5.
2. **The "five readings" of the contradiction test (05, 06, ADR 0008) are not five unrelated options.** T1 shows that the logical, practical, will and teleological tests are one coherence schema with two parameters: which ends are protected (the maxim's own, necessary, natural) and what counts as failure (performability vs efficacy). Where Kleingeld's volitional and Wolf's causal readings sit in this space is open (T2).
3. **The surveys put the weight of the FUL derivation on formality and unconditionality (05 P8/P10 narrative, 05b P8).** T1 (Proposition 1, Theorem 1 corollary) shows those premises do no work for uniqueness. The load-bearing premises are exhaustion and the hypothetical-imperative bridge.
4. **"Validate the formalization against Kant's four examples" (05, 06 benchmarks) is insufficient.** An aggregative rule reproduces all four verdicts (T1, O7). The regression suite needs discriminating cases.
5. **The reciprocity thesis is treated as analytic, following Allison (05 §9).** T1 Proposition 6 shows it inherits the Section II bridges, so it is analytic only relative to them.
6. **The ontological-argument benchmarks (06) have little relevance to the Kant goal.** They stay useful only as kernel and model-finder regression tests.
