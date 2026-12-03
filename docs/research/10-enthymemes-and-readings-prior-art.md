# 10. Prior art: automatic enthymeme reconstruction and interpretive-ambiguity detection

Date: 2026-12-03. Produced by a read-only scout subagent for experiments X10 and X11 and saved verbatim below. Items marked "not opened" or "unverified" were not checked against their source. The novelty statements cover only what was opened.

---

I have enough verified material to answer. Key items I opened: DeepA2, Delas et al. (argumentation-scheme enthymeme reconstruction), Ben-Naim/David/Hunter (cited via the CMNA paper, not opened directly), Evee, LINC, AWS Automated Reasoning docs, Niloy et al. (CMNA'26), Sviridova et al. (FAIA 2026), and Canon's own doc 06. I did not open the Feng & Hirst 2011 paper, Ben-Naim/David/Hunter directly, or Stahl et al. directly.

# Prior-art survey: automatic enthymeme reconstruction and interpretive-ambiguity detection

## Summary

Canon's two planned features sit in well-populated neighbourhoods, but they combine pieces that exist separately.

- **Feature 1 (bridge-premise finder with kernel certification)** has close prior art in three places: DL non-entailment explanation (Evee, 2023), logic-based enthymeme decoding (Ben-Naim/David/Hunter 2024–25, cited but not opened by me), and LLM-plus-prover pipelines (LINC, 2023). None of the ones I opened searches candidate premises and certifies both entailment and consistency with a proof-checked kernel. Evee's abduction gives hypotheses, but no certificate. The mechanisation of enthymeme repair in an LCF kernel with a consistency check appears to be unexplored in what I could find.
- **Feature 2 (alternative readings checked for verdict change)** is the weaker novelty claim. Machine-level "this formalization is ambiguous" detection is productised by AWS Automated Reasoning checks (TRANSLATION_AMBIGUOUS, with multi-model disagreement), and Fuenmayor & Benzmüller's computational hermeneutics does systematic reformalization against validity feedback, albeit manually steered. The specific operations (conditional vs biconditional, modal scope, quantifier order) as a verdict-sensitivity sweep, each checked by a kernel, are not a documented feature in any source I opened.

I could not verify several frequently cited items; they are marked below.

## Findings by source

**1. DeepA2 — Betz & Richardson, "DeepA2: A Modular Framework for Deep Argument Analysis with Pretrained Neural Text2Text Language Models", *Proc. 11th *SEM / ACL 2022 (pp. 12–27).*** Opened: https://aclanthology.org/2022.starsem-1.2.pdf
- What it does: a T5 model (ArgumentAnalyst) inserts missing premises/conclusions and formalizes inferences. Validity is checked by a theorem prover (Z3 is cited) on the model's own formalizations (SYS-VAL metric).
- Machine-checked? Partly. Validity uses a prover on generated formalizations. Premise *content* is not checked; it is only scored against synthetic targets. The paper says it "generates reconstructions where ~70% are logically valid" and that "pooling" across 16 chains guarantees a valid reconstruction (a search-over-candidates strategy, close to Feature 1).
- Relevance: the paper explicitly notes that implicit premises "can neither be checked for plausibility nor for agreement with the author's broader convictions", and that underdetermination means multiple legitimate reconstructions. This is direct support for Canon's point that a bridge premise needs certification, not just a plausible guess. Its pooling over alternative reconstructions is close to the candidate-search half of Feature 1, without a consistency check.

**2. Delas, Plüss & Ruiz-Dolz, "An Argumentation Scheme-Based Framework for Automatic Reconstruction of Natural Language Enthymemes", *FAIA* 2024 (IOS Press), DOI 10.3233/faia240310.** Opened: CrossRef metadata and abstract only.
- What it does: two-module pipeline, scheme classification then enthymeme reconstruction; validity of reconstructed arguments is the evaluation criterion.
- Machine-checked? Not stated in the abstract. Evaluation is "analysing the validity of the complete reconstructed arguments" — I did not confirm the validity-checking mechanism.

**3. Niloy, Castagna, Sassoon & Bezou-Vrakatseli, "Towards a Three-Phase Pipeline for Enthymeme Analysis", CMNA'26 (Barcelona, Sept 2026 workshop).** Opened: https://cmna-workshop.github.io/cmna26/assets/papers/CMNA_paper12s.pdf
- What it does: detection → gap localisation (missing major/minor premise/conclusion) → reconstruction, using RoBERTa and Qwen2.5-7B with QLoRA. Localisation is shown to raise BLEU from 0.48 to 0.88 on a small curated set.
- Machine-checked? No. Reconstruction is scored with BLEU/ROUGE. The paper itself says a candidate should be checked for "compatibility" and "inferential link", and lists entailment checks and logic-based decoders (Ben-Naim et al.; David & Hunter) as future work. This is a useful admission that the field has not yet mechanised the check.

**4. Sviridova, Cabrio & Villata, "Better than the Gold Standard? Evaluating Human vs. LLM Enthymeme Reconstruction in Natural Language Argumentation", *FAIA* 2026, DOI 10.3233/faia260802.** Opened: CrossRef abstract only.
- What it does: a human-reconstructed benchmark and comparison of LLMs by automatic metrics, human judgment and LLM-as-judge. Finds human raters often cannot distinguish LLM reconstructions from human ones.
- Machine-checked? No; evaluation is human/LLM-judge. Useful as a statement of the gap that Canon's kernel certificate would address.

**5. Ben-Naim, David & Hunter — (a) "Understanding Enthymemes in Argument Maps" arXiv:2408.08648 (2024); (b) KR 2025 "An Axiomatic Study of a Modular Evaluation of Enthymeme Decoding…" pp. 110–120; (c) David & Hunter, IJCAI 2025 pp. 4445–4453, "A Logic-based Framework for Decoding Enthymemes in Argument Maps…".** Not opened directly; I know them only from the CMNA paper's reference list and description (default logic over argument maps, MaxSAT over support/attack relations, axiomatic criteria for choosing among valid completions). **Unverified beyond that description.** These are the closest logic-based match for Feature 1's "search candidate premises" half, and they operate on abstract argument graphs rather than on predicate-level formulas.

**6. Abduction for non-entailment in DLs — Alrabbaa, Borgwardt, Friese, Koopmann, Kotlov, "Why Not? Explaining Missing Entailments with Evee", DL 2023 (CEUR Vol-3515, paper 1); tech report arXiv:2308.07294.** Opened: https://ceur-ws.org/Vol-3515/paper-1.pdf
- What it does: for a non-entailment 𝒪 ⊭ 𝒫, provides (a) counterexamples (models) and (b) abduction — sets of axioms H such that 𝒪 ∪ H ⊨ 𝒫, via signature-based abduction (Lethe) and connection-minimal abduction (CAPI/SPASS). Users can add hypotheses to the ontology.
- Machine-checked? No. Counterexamples are models produced by tableau-style algorithms; hypotheses are computed by external tools and shown to the user. There is no kernel certificate, and the consistency of the repaired ontology is not separately certified (it is implicit in the counterexample construction for ℰℒ⊥).
- Relevance: this is the closest prior art to Feature 1's search for bridge premises, and it supplies the vocabulary-restricted search Canon would need (via a permitted-predicate list). The output is a *hypothesis set*, not a verified repair. Its counterexample generator is the analogue of Canon's planned countermodel step. It is for description logics, not first-order predicate logic with a proof kernel.

**7. LINC — Olausson et al., "LINC: A Neurosymbolic Approach for Logical Reasoning by Combining Language Models with First-Order Logic Provers", arXiv:2310.15164 (2023; EMNLP 2023 per my recollection — venue **unverified**).** Opened: https://arxiv.org/abs/2310.15164
- What it does: an LLM translates premises and conclusion into FOL, and an external prover (Prover9) decides entailment. Gains on FOLIO and ProofWriter.
- Machine-checked? The entailment verdict is by an external prover, not a kernel-checked proof. Autoformalization errors are not detected; the paper analyses complementary failure modes with CoT.
- Relevance: this is the architecture Canon's kernel would replace the trust base of. It does not search for missing premises. It is the closest *pipeline* precedent for "LLM proposes formalization, solver decides."

**8. AWS Automated Reasoning checks — documentation, https://docs.aws.amazon.com/bedrock/latest/userguide/automated-reasoning-checks-concepts.html (opened).** Also a Springer chapter "A Neurosymbolic Approach to Natural Language Formalization and Verification" (LNCS, doi 10.1007/978-3-032-32526-6_28), seen in search, **not opened**.
- What it does: translates NL to SMT-LIB-style rules; validation is by SMT solver. Translation is done by multiple LLMs; agreement across them sets a confidence score. Output includes `TRANSLATION_AMBIGUOUS` with up to two competing interpretations and `differenceScenarios` that show where readings differ in verdict. `IMPOSSIBLE` flags premises that contradict the policy; `SATISFIABLE` returns both a true and a false scenario (a countermodel-like witness for missing conditions).
- Machine-checked? Validation is solver-checked (sound "in the policy"). Translation is explicitly not checked; the docs say translation "may contain errors" and that step 2 is "mathematically sound" only if translation is right.
- Relevance: this is the closest shipped product to Feature 2 ("alternative readings whose verdicts differ"). It detects ambiguity by *cross-model disagreement* in translation and reports *verdict-differing scenarios*. It does not enumerate structured alternatives (conditional vs biconditional, modal scope, quantifier order) deliberately; the alternatives come from LLM variance. Canon's version would be deliberate and kernel-certified, which is a real difference.

**9. Fuenmayor & Benzmüller, computational hermeneutics — Fuenmayor's CEUR paper (Vol. 2204, paper 3), and Fuenmayor & Benzmüller, "A case study on computational hermeneutics: E. J. Lowe's modal ontological argument", *J. Applied Logic* 2018.** Read via the Canon research doc (06-prior-formalizations.md, which I opened) rather than the original papers.
- What it does: iterative reformalization of an argument, varying logical form and definitions, checking validity and inferential adequacy, to reflective equilibrium. Implicit premises surface as an abductive step when axioms are added to make the argument valid.
- Machine-checked? Validity is checked by automated provers (Isabelle/HOL, Leo-II, Nitpick); the choice of formalization is human-steered.
- Relevance: close to Feature 2 in spirit (varying formalization and checking verdicts), but manual, and the variation is over formalizations of single sentences rather than enumerated structural readings.

**10. Benzmüller & Woltzenlogel Paleo, Gödel's ontological argument (IJCAI 2016, pp. 936–941; arXiv:1308.4526).** Read via the Canon research doc, not the paper itself. Relevance is methodological: a failing premise was found only by independent provers, not by the default tool. This is a caution for any Canon "search" feature.

**11. Canon's own doc — `docs/research/06-prior-formalizations.md`** (opened). It already calls for: a countermodel pipeline with kernel-side re-checking of countermodels; minimal-premise ablation tables; named interpretive options; and dependency tracking of axioms. Its "Recommendations 6" and "Open question 9" anticipate both features. So the plan is consistent with the prior literature it surveys. The doc also notes that no source it found does systematic ablation of premises — which matches what I found too.

**12. Feng & Hirst, "Classifying arguments by scheme" (ACL 2011, aclanthology P11-1099).** Surfaced in search; **not opened**. From the title and my recollection only: scheme classification of arguments, not enthymeme reconstruction. Treat as unverified for this survey.

## Closest prior work per Canon feature

**Feature 1 — bridge-premise finder, certified.**
- Closest: **Evee (DL 2023)** for "find hypotheses that make a non-entailment go away, restricted to a vocabulary, with counterexamples." Differs: no kernel certificate; DL not FOL; no explicit consistency certificate for the repaired set beyond the tool's construction.
- Second: **DeepA2 (ACL SRW/*SEM 2022)** for "try candidate reconstructions and keep a valid one (pooling)." Differs: validity via prover on generated formalizations, premise plausibility unchecked, no vocabulary-restricted search.
- Third: **Ben-Naim/David/Hunter 2024–25** (abstract decoding with defaults/MaxSAT) — described, **not opened**.
- Also: **LINC (2023)** — architecture precedent, no premise search.

**Feature 2 — alternative readings with verdict sensitivity.**
- Closest: **AWS Automated Reasoning `TRANSLATION_AMBIGUOUS` + `differenceScenarios` (2025–26 product docs, opened)**. Differs: ambiguity is from LLM disagreement, not deliberately enumerated structural alternatives; no kernel certification.
- Second: **Fuenmayor & Benzmüller computational hermeneutics** (manual, via Canon doc). Differs: human-driven, not a sweep.

## What would be new

What I could not find in any opened source, and what Canon could claim:

1. **A kernel-certified repair certificate for a non-entailment**: a verified derivation of the conclusion from the premises plus a found bridge, together with a checked countermodel-free consistency witness for the bridged set. Evee and DeepA2 stop at a hypothesis or a solver's say-so. LINC has no repair step.
2. **The combination of (1) with an explicit consistency check against the premises** (not only against the bridge alone). Evee's counterexamples are for the non-entailment, not for the repaired ontology as a whole, as far as I could tell from the paper.
3. **Deliberate enumeration of structural readings** (conditional vs biconditional/closed-world, modal scope, quantifier order) with each reading kernel-checked for verdict change. AWS gets a similar output from LLM disagreement; the deliberate, checkable version is not documented.
4. **Reporting an interpretive-sensitivity verdict** ("the conclusion's status depends on reading X") as a certified object rather than a warning.

The caveats: (a) the novelty claims are relative to what I opened, plus the CMNA and Evee/DeepA2 reading; Ben-Naim/David/Hunter and Feng & Hirst are unverified for this claim; (b) LLM+prover work is moving fast (2026 papers appear in the search results), so a fuller search may find a closer match; (c) the real usefulness question is whether bridge candidates from a *predicate-level, vocabulary-restricted* search are the ones argument analysts actually need, and none of the opened sources measures that.

## Unverified / not opened

- Ben-Naim, David & Hunter (2024 arXiv:2408.08648; KR 2025; IJCAI 2025) — descriptions from the CMNA reference list only.
- Feng & Hirst 2011 — title only.
- Stahl et al. 2023 (Findings of EMNLP, "Mind the Gap") — cited via CMNA only.
- Springer LNCS "A Neurosymbolic Approach to Natural Language Formalization and Verification" (AWS-related) — title only.
- LINC's venue (EMNLP 2023) — from memory.
- Delas et al. 2024 — abstract only; validity mechanism unconfirmed.
- Sviridova et al. 2026 — abstract only.
- Fuenmayor & Benzmüller and Benzmüller & Woltzenlogel Paleo — via Canon's own doc, not the original papers.
- Mining implicit arguments survey (Sviridova, Cabrio & Villata, *Argument & Computation* 2025) — surfaced only.
