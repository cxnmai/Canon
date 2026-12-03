# Prior art for certified argument audit (R8)

- Date: 2026-12-03
- Question: Canon claims one output that distinguishes it. For a claim derived from declared premises it reports (a) which premises the proof used and which are idle, (b) a consistency witness, (c) per-premise necessity with countermodels, (d) minimality of the premise set, and (e) natural-language input where ambiguity is an error. Model-theoretic evidence is kernel-certified. Which pieces already exist elsewhere, and what is left?
- Method: every external claim below carries a bracketed source number `[Sn]` that points to a URL I opened on 2026-12-03 (list in §9). Claims about what a tool does *not* do mean "not observed in the pages I opened", not "does not exist". `[INFERENCE]` marks my reading, `unverified` marks things I could not confirm.
- Canon state read from the repo: `README.md`, ADR 0013, `docs/ROADMAP.md`, `crates/audit/src/lib.rs`. Controlled English (M5), automation, and the CLI are not built yet (ROADMAP, unchecked boxes).

Terms. *Premise set* Γ, *claim* C. A **justification** (OWL term) is a subset-minimal Γ' ⊆ Γ with Γ' ⊨ C. A **MUS** (SAT term) is a subset-minimal unsatisfiable subset, so Γ' ⊨ C is the case "Γ' ∪ {¬C} is a MUS (or contains one)". The two notions are the same object under the standard reduction, and the OWL authors use it explicitly [S1].

## 1. Per-system findings

For each system: what it reports, whether a trusted kernel certifies it, input language, limits.

### 1.1 OWL / description-logic justifications

**Kalyanpur, Parsia, Horridge, Sirin (ISWC 2007)** [S1]. A justification is a minimal set of axioms from which an entailment follows (Definition 1: O′ ⊨ α and no proper subset entails it). Entailment of any axiom reduces to unsatisfiability of a class, so the algorithm only handles that case. *Single* justification: black-box "expand then shrink" (add axioms until the class is unsatisfiable, then drop axioms one at a time, with a sliding-window pruning optimisation), or glass-box tableau tracing. *All* justifications: Reiter's hitting-set tree over repeated single-justification calls, with early path termination and justification reuse. Correctness theorem is stated for the algorithm. Evaluated on 14 ontologies. Table 3 reports mean number of justifications per entailment up to 9.86 (max 26 for one ontology) and mean justification size up to 7.99 (max 40 on another) [S1]. Takeaway: **single justifications are not the norm in real knowledge bases**, so a report that names one minimal set can mislead.

- Reports: all minimal axiom sets for an entailment; also usable for inconsistent ontologies (footnote 7) [S1].
- Certified: no. The black-box approach relies on "a sound and complete reasoner" as an oracle [S1]. Minimality is established by repeated reasoner calls, not by a checkable witness.
- Input: OWL-DL (SHOIN(D)) [S1].
- Limits: DL only; needs a complete reasoner; Definition 1 assumes a consistent ontology; no model or countermodel output [S1].

**Horridge, Parsia, Sattler, "Laconic and Precise Justifications in OWL" (ISWC 2008)**, slides [S2]. A regular justification can contain *superfluous parts* of axioms, and the slides list four problems: superfluous parts, internal masking, external masking, shared cores. Laconic justifications contain no superfluous parts and every part is as weak as possible; precise justifications additionally make each axiom a minimal repair. Computation goes through a structural transformation δ and a weakening step [S2]. Takeaway for Canon: **minimality at the granularity of whole premises is not minimality at the granularity of content**. A premise "A and B" where only A is needed is reported as used, and nothing flags the idle conjunct.

**OWL Explanation Workbench (Horridge, Parsia, Sattler)** [S3]. Library plus Protégé plugin for generating and consuming justifications. The abstract does not describe certification; I found nothing claiming it. unverified beyond the abstract.

### 1.2 Attempto Controlled English and RACE

Your belief is **correct**: RACE reports minimal premise subsets.

- RACE has three modes: consistency check, prove, and answer query. By default it shows "all minimal sets of inconsistent axioms, all minimal sets of axioms to prove a theorem, or all minimal sets of axioms to answer a query" [S4]. The paper says it "keeps track of which axioms are needed to prove the theorems" and "finds all proofs, i.e. all possibilities in which subsets of a set of ACE axioms combined with the negation of a set of ACE theorems is unsatisfiable" [S5].
- Implementation: Prolog on the model generator Satchmo; forward chaining with auxiliary axioms for plurals and arithmetic that "cannot be expressed in ACE" [S5]. Not kernel-certified, and the paper makes no certificate claim (as far as I read).
- Consistency mode output is a message, "Axioms are consistent.", or the minimal inconsistent subsets [S4]. I saw no model printed in the help. Satchmo is a model generator, so a witness exists inside the engine, but the documented client does not show one. [INFERENCE]
- Failure ("Why not?") lists "parts of the theorem" that could not be proved, currently as words plus word classes [S4]. This is not a countermodel.
- **Ambiguity is not an error in ACE; it is resolved deterministically.** "Some ambiguous constructs are not part of the language... all remaining ambiguous constructs are interpreted deterministically on the basis of a small number of interpretation rules... users can either accept the assigned interpretation — shown for example in the paraphrase generated by APE — or they must rephrase" [S5]. Example from the interpretation rules: "A cat is an animal" means *there is* a cat; prepositional phrases attach to the verb, relative clauses to the nearest noun, `a` is existential [S6]. Errors arise only for unknown words, syntax violations, and unresolvable anaphora [S5]. So ACE is a counter-example to "controlled English ⇒ ambiguity error": its answer is *rule-based disambiguation plus a paraphrase echo*.
- Scale: APE claims about 100 sentences per second and a lexicon of about 100,000 content words [S5].
- Limits: first-order fragment; ACE decidability depends on the fragment [S5].

### 1.3 Naproche / ForTheL

- Checks proof texts in the controlled language ForTheL by translating to tagged first-order logic and calling an ATP (E prover by default) [S7]. Each statement gets an "ontological" check (roughly type-checking with preconditions) and, if it is a conjecture, a logical check [S7]. Definitions are unfolded when proofs fail [S7].
- The paper says that "from the perspective of logic, there is *no connection* of Naproche with Isabelle/Sledgehammer or any other Isabelle/HOL tools" and "no connection to Isabelle/HOL" [S7]. So results are **not** kernel-certified; the ATP is trusted.
- "We allow ambiguous parsing, since it better fits natural language" [S7]. This is the opposite policy to Canon's. How an ambiguous parse is finally resolved is not stated on the pages I read (unverified).
- Hidden inconsistencies: the paper's Euclid example contains a deactivated "Contradiction" lemma, "a left-over of a typical check for hidden inconsistencies in the axiomatic setup" [S7]. So the consistency check is a user convention, not a built-in report.
- I observed no used/unused-premise report in [S7] (unverified for the wider system).

### 1.4 Argdown

- A markup for argument maps and premise–conclusion reconstructions. Statements are "non-repeatable string occurrences"; equivalence between statements is *declared* by giving them the same title, and "Argdown can not and will not check if the members of an equivalence class really are logically and semantically equivalent" [S8].
- So Argdown has no logic, no certificate, no consistency or necessity check. It is a notation and visualiser.
- Relevant adjacent work: Betz's Argunauts project aims to teach LLMs to write Argdown and also "write Z3 code for formalization and validity checks" [S32]. That is planned tooling around Argdown, not Argdown itself.

### 1.5 Carneades

- Formal model of argument graphs with premise types (ordinary premises, assumptions, exceptions), statement status (stated, questioned, accepted, rejected), proof standards and burden of proof, applied statement by statement [S9]. Arguments are defeasible and "Carneades does not depend on a particular logical language" [S9].
- It evaluates *acceptability under a dialogue state*, not deductive validity. There is no consistency witness, no countermodel, no minimality, no kernel. [INFERENCE from the abstract and introduction; I did not read the evaluation section.]
- Its value for Canon is the later argumentation layer (M10): burden allocation and exception premises. It is not prior art for (a)–(d).

### 1.6 LogiKEy and computational hermeneutics (Benzmüller et al.)

- **LogiKEy** [S11]: framework and methodology on semantical embeddings of logics in classical HOL inside Isabelle/HOL; "off-the-shelf theorem provers and model finders" assist. The case study on Chisholm's paradox runs three queries: consistency of the knowledge base (answered by Nitpick), derivability of falsum (provers via Sledgehammer), and whether an obligation follows. With the revised encoding "Nitpick tells us that the knowledge base has a model" while the provers time out [S11 html].
- **Computational hermeneutics** [S10]: iteratively adjusts candidate formalizations of natural-language arguments, scoring them by the logical correctness of the whole argument. A footnote defines logical correctness as including "validity... axioms/premises consistency and lack of circularity (no petitio principii) as well as avoiding idle premises", restricted to "the ones that can be efficiently computed with today's automated reasoning technology" [S10]. This is the **closest conceptual precedent** to Canon's (a)+(b): it names idle premises and consistency as correctness criteria. In the Lowe case study a Nitpick countermodel marks a non-valid formalization, and a Nitpick model for the axiom set "indicat[es] their consistency" (captions of Figures 6 and 7) [S10]. I found no automated idle-premise or per-premise necessity report in [S10]; the footnote states a criterion, not a tool (unverified for later work).
- **Gödel's ontological argument** [S12]: the inconsistency of Gödel's axioms was found by Leo-II (2013), then reconstructed in Isabelle with Metis ("Metis, unlike external provers... constructs proofs in Isabelle's highly trusted kernel calculus"); with Scott's extra conjunct, "Nitpick confirms consistency" [S12]. This is the C3 corpus item. It shows both halves of the workflow, a kernel-checked refutation and an uncertified model, but as a hand-run methodology, not a report.
- Input: Isabelle/HOL (embedded logics), formalized by hand with human in the loop [S10]. No controlled English.
- Certified: refutations and proofs yes (Metis/kernel), models no (Nitpick/Kodkod, see §1.8).

### 1.7 Lean and Rocq: assumption tracking

- **Lean** `#print axioms` "displays all the axioms that a definition transitively relies on" and detects `sorry` (`sorryAx`); Lean "automatically tracks the axioms that each proof depends on so that they can be audited"; `native_decide` creates a dedicated axiom per invocation [S13]. Lean "cannot check whether new axioms are consistent" [S13]. So (b) is explicitly *not* provided.
- **Unused hypotheses**: the Batteries `unusedArguments` linter checks for unused arguments (skipping declarations containing `sorry`) and there is a linter for unused term-mode `have`s [S14]. This is (a) at the level of *the particular term*. It says nothing about whether a different proof avoids the argument.
- **Counterexamples**: `plausible` does random testing with shrinking; "If no counter-examples are found, `plausible` behaves like `admit`" [S15]. A found counterexample is evidence, not a kernel certificate; success is not a proof.
- **Rocq** `Print Assumptions` "displays all the assumptions (axioms, parameters and variables) one or more theorems or definitions depends on", and also reports reliance on disabled typing flags; "Closed under the global context" means none [S16]. Variables are included, so it covers hypotheses, which makes it the exact analogue of Canon's `used`/`undeclared`.
- Input: formal. Certified: yes for proofs (kernel); the dependency listing is a traversal of the certified term.
- Limits: neither reports minimality, necessity, or consistency.

### 1.8 Isabelle: Sledgehammer, Nitpick, Nunchaku

- **Sledgehammer** [S17, S18]: relevance-filter facts, translate (unsoundly) to first-order, run ATPs/SMT in parallel, then **reconstruct in the LCF kernel** via Metis (or replay Z3 proofs); "all oracle inferences are tracked" [S17]. **Minimization**: "takes a set of facts returned by a prover and repeatedly calls it with subsets of the facts to find a minimal set", with a naive linear and a binary-bisection algorithm [S17]; on by default [S18]. For SMT, the used facts are the unsat core, and for CVC3 and Yices the authors had to rely on the black-box minimizer because the cores were unusable or unavailable [S17]. So "minimal" here means *minimal under the prover's success within time limits*; a failed subset is a prover failure, not a witness of non-entailment. [INFERENCE from the algorithm description.]
- **Nitpick** [S19, S20]: a finite model finder on Kodkod (SAT) for Isabelle/HOL. The manual documents the consistency use directly: "lemma False nitpick" after a locale's `begin`: "To falsify False, Nitpick must find a model for the axioms. If it finds no model, we have an indication that the axioms might be unsatisfiable" [S19]. Result vocabulary is honest: **genuine**, **quasi genuine** ("genuine unless it contradicts a missing axiom or a dangerous option was used"), **potential** (potentially spurious), because infinite types are approximated by finite subsets [S19]. Nothing in the pages I read says Nitpick models are certified by the Isabelle kernel; the manual's own spurious/quasi-genuine categories suggest they are not.
- **Nunchaku** [S21]: counter-example finder for higher-order logic "designed to be used from various proof assistants", "a spiritual successor to Nitpick", with backends CVC4/cvc5, Paradox, Kodkod, smbc; options include timeouts that return "unknown". No certification claim in the README.
- Input: Isabelle/HOL. Limits: model finders are bounded and uncertified; minimization is per-fact, not per-premise-necessity with countermodel.

### 1.9 Prover9 / Mace4 (and Ivy)

- **Mace4** searches for *unsorted* finite structures (domain 0..n−1, starting at size 2 by default; size 1 supported from LADR-2026-8A); "if the statement is the denial of some conjecture, any structures found by Mace4 are counterexamples" and it "can also be used to help debug input clauses" [S22]. So it provides (b) and (c) as uncertified model output for a *given* query. Running it once per deleted premise gives per-premise necessity, but the tool does not do that itself. [INFERENCE]
- **Ivy** checks Prover9 proofs with a checker written in ACL2 with "several soundness properties proved"; the page recommends it for important proofs, and warns that translation between languages "can change the meaning of the theorem" [S23]. The hosted checker page said it was broken at fetch time [S23]. This is the **de Bruijn** pattern for *proofs*. I found no analogous checker for Mace4 models (unverified).
- Input: first-order clauses/formulas. Limit: no sorts; no premise reporting beyond the proof.

### 1.10 MUS/MCS, unsat cores in SAT/SMT, and Alloy

- **MUS/MCS enumeration**: CAMUS computes all minimal correction sets and minimal unsatisfiable subsets of constraint systems; MARCO is the newer enumerator with SAT and SMT versions [S24]. These are (d) in full generality, including *all* minimal sets. Not certified; domain-independent.
- **SMT unsat cores**: `get-unsat-core` returns "a subset of the assertions that is already unsatisfiable"; "The unsat core is not guaranteed to be minimal"; "a proof can serve as a certificate of the result and be used to independently validate the solver's response" (`get-proof`) [S25]. So cores are (a)-like, minimality is a separate (and expensive) step, and the certificate is of unsatisfiability only.
- **Alloy** [S26, S27]: finite-scope model finder. A failing `run` can be diagnosed by an unsat core ("detect potential inconsistencies in a specification"); for `check`, a core shows whether an assertion "holds vacuously true". The "Slow" strategy gives a *local minimum* ("if any constraint is removed from this core, the resulting set of constraints is satisfiable") [S26]. Granularity is configurable (top-level conjuncts down to expanded quantifiers) [S26], which is the laconic idea applied to Alloy. Torlak, Chang, Jackson [S27] frame it as **coverage analysis**: constraints in the model *or in the asserted theorem* that were not used in the proof expose over-constraint, too-weak assertions, or too-small scope; the extraction algorithm RCE is claimed sound and minimal, and "the absence of a counterexample... does not necessarily constitute a proof of validity" within a bounded scope [S27]. Alloy also shows counterexamples and instances. **Alloy is the closest existing tool to Canon's (a)–(d) with bounded finite models** (not certified by a kernel, no natural-language input).
- **Step-wise explanation from certifying solvers** (Bleukx et al., AAAI 2026) [S34]: converts proofs from certifying constraint solvers into step-wise explanation sequences. Shows the trend of using solver certificates as the *basis* for explanations. I read only the abstract.

### 1.11 Answer-set programming

- Fandinno & Schulz survey approaches to answering "why" in ASP: off-line justifications, causal graphs, argumentative explanations, why-not provenance, and methods "explaining why a set of literals is *not* an answer set or why no solution exists at all" [S28]. A 2023 AIJ paper "ASP and subset minimality: Enumeration, cautious reasoning and MUSes" appeared in my search results (https://doi.org/10.1016/j.artint.2023.103931); I did not open it, so its content is unverified.
- Not certified (solver-level), not natural-language, and aimed at explaining *solutions*, not auditing a derivation's premise dependence. Relevant only as evidence that MUS-style explanation is standard there too.

### 1.12 LLM-era systems that target formal validity

- **Amazon Bedrock Guardrails, Automated Reasoning checks** [S29] (documentation page; a product, not a paper). Pipeline: natural language is translated to logic by LLMs ("it may *contain errors*"); validation by SMT solvers "is mathematically sound — if the translation is correct". Findings are typed: `VALID` (with `supportingRules` and a `claimsTrueScenario`), `INVALID` (`contradictingRules`), `SATISFIABLE` (both a true-scenario and a false-scenario, i.e. witness and countermodel for the claim under the premises), `IMPOSSIBLE` (premises or rules contradictory: vacuity), `TRANSLATION_AMBIGUOUS`, `TOO_COMPLEX`. **Ambiguity is a first-class worst-severity result** (severity order: TRANSLATION_AMBIGUOUS worst), produced by *disagreement among redundant LLM translations* with a confidence threshold, not by grammar ambiguity. A fidelity report links rules to source statements with coverage and accuracy scores. A `VALID` result "covers only the parts of the input captured through policy variables"; untranslated premises/claims are surfaced [S29]. No kernel certificate, no per-premise necessity, no minimality. The doc itself says log supporting rules and scenarios "for audit purposes".
- **DeepA2** (Betz, Richardson, 2021) [S30]: a T5 model that "reconstructs argumentative texts... as valid arguments" by inserting premises and formalizing inferences. The abstract gives no validity-checking mechanism (unverified).
- **Betz, Voigt, Richardson (2020)** [S31]: synthetic corpus of deductively valid arguments for training language models; not an audit tool.
- **Argunauts** (Betz, 2025) [S32]: LLMs trained for Argdown reconstruction with external tools; states that reconstruction quality has two dimensions, **exegetic adequacy** (faithful to source) and **systematic adequacy** (logically correct and plausible), that "there is no gold standard", and that the two "typically pull in opposite directions" [S32]. This independently matches Canon's validity ≠ fidelity split (README principle 4).
- **Ryu et al. (arXiv 2603.17432)** describe AAR, an engine in which an LLM reconstructs an argument as premise–conclusion structure, an LLM translates it to FOL, "a SAT solver determines whether the premises deductively imply the conclusion", an LLM back-translates to check faithfulness, and feedback loops until both criteria hold [S33]. So **validity by SAT plus faithfulness by back-translation** is existing practice; it has neither a kernel certificate nor minimality/necessity.

## 2. Comparison across (a)–(e) and certification

Legend: **yes** = provided as a first-class output; **part** = partially, indirectly, or only by manual use; **no** = not observed; **?** = unverified.

| System | (a) used / idle premises | (b) consistency witness | (c) per-premise necessity + countermodel | (d) minimality | (e) NL input, ambiguity = error | Certified by trusted kernel |
|---|---|---|---|---|---|---|
| OWL justifications / Workbench [S1,S3] | yes (justification = responsible axioms; idle = complement, not itself printed) | no (consistent O assumed; no model output) | no | **yes, all minimal sets** (HST) | no | no (reasoner as oracle) |
| Laconic / precise justifications [S2] | yes, at sub-axiom granularity | no | no | **yes, sub-axiom** | no | no |
| ACE + RACE [S4,S5,S6] | yes (needed axioms) | part (verdict; minimal inconsistent subsets on failure; no model shown) | no ("why not" = untranslated words) | **yes, all minimal sets** | part (controlled input, but ambiguity *resolved by rule* + paraphrase) | no |
| Naproche / ForTheL [S7] | ? | part (hand-written "Contradiction" check) | no | no | no (ambiguous parsing allowed) | no (ATP) |
| Argdown [S8] | no | no | no | no | no (equivalence declared, not checked) | no |
| Carneades [S9] | no | no | no | no | no | no |
| LogiKEy / comp. hermeneutics [S10,S11,S12] | part (idle premises named as criterion; no tool seen) | part (Nitpick model, manual) | part (Nitpick countermodel for the conclusion, manual) | no | no (hand formalization) | part (proofs yes via Metis; models no) |
| Lean [S13,S14,S15] | **yes** (`#print axioms`, unused-argument lint) | no (stated impossible) | part (`plausible` random testing, uncertified) | no | no | **yes for proofs and axiom list** |
| Rocq [S16] | **yes** (`Print Assumptions`) | no | no | no | no | yes for proofs |
| Isabelle Sledgehammer + Nitpick [S17,S18,S19] | yes (facts used) | part (`lemma False nitpick`) | part (counterexample to goal, not per premise) | yes (fact minimizer, relative to prover) | no | proofs yes (Metis/Z3 replay, oracles tracked); models no |
| Nunchaku [S21] | no | part | part | no | no | no |
| Prover9 / Mace4 (+Ivy) [S22,S23] | ? | part (Mace4 model) | part (Mace4 per query; manual loop) | no | no | proofs via Ivy yes; models ? |
| MUS/MCS, unsat cores [S24,S25] | yes | no (n/a) | no | **yes, all MUSes (CAMUS/MARCO)**; SMT cores not guaranteed minimal | no | proofs optional (SMT `get-proof`); minimality no |
| Alloy [S26,S27] | **yes** (core/coverage, incl. assertion side) | yes (instance for `run`) | part (counterexample per `check`) | yes (local minimum, "Slow") | no (formal) | no (SAT) |
| ASP explanation [S28] | part | part | part | part (MUS in ASP, unverified) | no | no |
| AWS Automated Reasoning checks [S29] | part (`supportingRules`) | part (`claimsTrueScenario`; `IMPOSSIBLE` flags contradiction) | part (`SATISFIABLE` gives true- and false-scenario) | no | **part (`TRANSLATION_AMBIGUOUS`, from LLM disagreement)** | no |
| AAR / DeepA2 / Argunauts [S30,S32,S33] | no | no | no | no | part (LLM, faithfulness by back-translation) | no |
| **Canon, implemented 2026-12-03** | **yes** (kernel-exact hypotheses; undeclared; postulates) | **yes, certified** (used premises only, finite) | **yes, certified** (used premises only, finite) | yes for the *used set*, via (c) | no (M5 not built) | **yes for (b),(c); (a) kernel-exact** |
| Canon, designed | same | mandatory per premise set | same | search over all subsets (M3 open) | **yes (ADR 0003)** | same |

Reading the table: every column except the last two has a tool that does it better than Canon today in its own domain. No row combines (a)–(d) with a trusted-kernel certificate on the model-theoretic parts. That is the entire gap Canon claims.

## 3. What is actually new in Canon

Honest answer: **mostly the combination, plus kernel-certified finite model evidence, plus one design commitment that is not yet implemented.** Per component:

| Component | Verdict |
|---|---|
| (a) used/idle/undeclared premises, postulates | **Not new.** Lean `#print axioms` and `unusedArguments` [S13,S14], Rocq `Print Assumptions` [S16], Isabelle oracle tracking [S17] do this. Canon's variant is exact by construction (LCF `hyps`) and per-labelled-premise, which is neat but standard in spirit. |
| (b) consistency witness | **Not new** as an idea: Nitpick `lemma False nitpick` [S19], Mace4 [S22], Alloy [S26], Scott's axioms in [S12]. **Possibly new**: the witness is checked by the same kernel that checks proofs (no second trusted evaluator). Lean/Rocq could probably do this by evaluation of finite structures, which I did not survey (unverified), so treat it as new *packaging* rather than a new idea. |
| (c) per-premise necessity with countermodel | **Not new** per query: any model finder gives a countermodel for Γ∖{P} ⊭ C. **New in combination**: automatic per-premise loop and certified countermodels with a short soundness argument (instantiate, discharge premises with certificates, contradict `⊢ ~Cθ`; `crates/audit/src/lib.rs` header). |
| (d) minimality | **Not new**: this is the justification/MUS notion [S1,S24], with much better algorithms (all justifications, laconic, enumeration). **Different**: Canon reaches minimality of the used set *from* the necessity certificates, so minimality carries a witness per deleted premise. MUS tools and OWL reasoners establish it by oracle calls [S1,S17]. I found no tool that attaches a kernel-checked witness to each deletion. |
| (e) NL input with ambiguity as error | **Not implemented** in Canon (M5). As design it is the *opposite* of ACE (deterministic resolution + paraphrase [S5,S6]) and Naproche (ambiguous parsing allowed [S7]). The only system I found that surfaces ambiguity as a blocking finding is AWS's `TRANSLATION_AMBIGUOUS` [S29], which detects it by LLM disagreement rather than by parsing. Whether any other controlled language rejects ambiguous input outright: unverified. |
| Kernel-certified model evidence | **Closest prior art does not do it**: Nitpick/Nunchaku/Mace4 models are not kernel-checked in what I read [S19,S21,S22]; Ivy certifies Prover9 *proofs* [S23]; cvc5 can emit proofs of *unsat* [S25]. Certifying *satisfiability* in an LCF kernel is the distinctive engineering choice. |
| Validity ≠ fidelity as a first-class separation | Not new as a philosophy: Betz's exegetic vs systematic adequacy [S32] and Fuenmayor–Benzmüller's "every formalization is an interpretation" [S10]. Not new as a product feature: AWS fidelity report [S29], AAR back-translation [S33]. |

Net claim Canon can defend: *no single tool among those I opened reports used/idle, a model witness, per-premise necessity, and minimality in one run, with the model-theoretic parts checked by the same small kernel that checks proofs.* It should not be phrased as "first" for any individual item.

## 4. Where Canon is behind

Concrete things the surveyed tools do that Canon cannot yet do, tied to the code where possible.

1. **Only one justification, and "needed" is relative to the used set.** `report` (`crates/audit/src/lib.rs`, lines 563–590) computes `used` from the theorem's hypotheses, then calls `necessity` on those `used` statements only. If an *unused* declared premise Q could replace P, the report still says P is needed and the used set minimal. OWL and RACE enumerate *all* minimal sets precisely because real entailments have several (mean up to 9.86, max 26 in [S1]; "all minimal sets" in [S4]). Canon cannot say "P is replaceable by Q" or "this claim has two independent supports".
2. **Consistency covers the used premises only.** `consistency` is called on `used` (same function). A declared-but-idle premise that contradicts a used one goes unflagged. RACE reports minimal inconsistent subsets [S4]; the Gödel original (C3) is an inconsistent *declared* set [S12], and Chisholm (C4) is inconsistent or redundant depending on formalization (ROADMAP) [S11 discusses the SDL encoding].
3. **No sub-premise granularity.** A premise is one `Term`. Laconic justifications show that superfluous parts of an axiom, and masking, are routine [S2]; Alloy exposes granularity as a setting [S26]. A conjunctive premise is reported "used" and "needed" even if only one conjunct is.
4. **Finite, brute-force countermodels.** Same domain size for every sort, no functions into a sort, 2^22 assignment cap per size, "No countermodel found" is bounded evidence (lib.rs header and ROADMAP M3). Mace4 handles functions over a domain [S22]; Nitpick/Kodkod and Nunchaku use SAT/SMT backends [S19,S21]; Alloy scales via SAT [S26]. A premise whose necessity needs an infinite or large countermodel is permanently "not shown necessary". Because every reported model is a real finite model, Canon's *positive* results are sound; the loss is completeness. (Nitpick's trouble with infinite types [S19] does not arise because Canon never claims anything about infinite types.)
5. **No proof automation.** Users write proofs rule by rule (ROADMAP M2 open). Sledgehammer [S17], RACE [S5], Naproche [S7] find proofs. Without it, per-argument cost is high and entailment cannot be used as an oracle for enumerating justifications.
6. **No natural-language front end.** ACE has a parser at about 100 sentences/second, a 100,000-entry lexicon, paraphrase and a predictive editor [S5]; Naproche checks real mathematical texts [S7]. Canon has the design (ADR 0003, M5) only.
7. **No independent replay of certificates.** The proof-trace/OpenTheory item is open (ROADMAP M1). Ivy-style independent checking of proofs [S23] and SMT proof certificates [S25] are available elsewhere. Survey 01 already argues this gives diversity, not proof, so the gap is smaller than it looks.
8. **No coverage on the conclusion side.** Alloy/Torlak coverage analysis reports unused parts of the *asserted theorem* as well as the model, and ties the result to scope [S27]. Canon reports only premise usage.
9. **No dialectical layer.** Carneades models burden of proof, exceptions, and proof standards [S9]; Canon's M10 is unbuilt.
10. **No logic library beyond bool.** LogiKEy provides modal and deontic embeddings and a workbench of case studies [S11]; Canon's M4 is unbuilt (fatalism is hand-encoded worlds).

## 5. Methodological observations worth borrowing

- **Result vocabulary.** Nitpick's genuine / quasi genuine / potential [S19] and Alloy's explicit scope [S27] are honest ways to say "bounded". Canon's "needed (certified)" vs "not shown necessary (bounded to domain size n)" is the same idea; keep the bound in every report line.
- **Vacuity as a first-class finding.** Alloy flags assertions that hold vacuously [S26]; AWS has `IMPOSSIBLE` [S29]; the Gödel paper notes the routine step "check the consistency of the axioms first" [S12]. Canon's roadmap item C5 targets this; the report should refuse to call a claim "supported" when the used premises are inconsistent.
- **Layer separation.** AWS: translation is untrusted and "may contain errors", validation is sound given the translation [S29]; AAR separates validity (SAT) from faithfulness (back-translation) [S33]. Canon's kernel/untrusted split is stronger because validity is kernel-checked; the translation layer is where Canon's real risk sits (survey 00 risk R-9).
- **Redundant translation as an ambiguity signal.** AWS uses several independent LLM translations and a threshold [S29]. For Canon this could be an *untrusted detector* feeding the same "ambiguity = error" path, in addition to grammar ambiguity from the parser. [Speculation, not tested.]

## 6. Implications for Canon

Ranked by value over cost; each is concrete and testable on the corpus (track C).

1. **Make necessity and minimality hold relative to the *declared* set, and enumerate alternative justifications.** Run necessity against all declared premises (not just `used`); report for each used premise whether some other declared premise can substitute; then enumerate all minimal sets with a hitting-set loop (Reiter, as in [S1]; MARCO/CAMUS-style [S24]). Each subset gets one of three outcomes: a kernel proof of entailment, a certified countermodel, or "unknown (bounded)". This needs M2 automation for the "entails" side; until then, countermodel-only deletion tests already catch the substitution case for premises that are *provably* replaceable by hand. Add a test: premises {P, Q} both entail C, proof uses P: today's report says "P needed, minimal"; target says "P or Q suffices; two minimal supports".
2. **Check consistency of the full declared set, and on failure report minimal inconsistent subsets with a kernel proof of `F`.** Matches RACE [S4], Alloy cores [S26], Gödel/Chisholm corpus items [S12,S11]. Cheap: the function exists; change its input. Also flag "claim is vacuously supported" when the used premises are inconsistent.
3. **Handle premise granularity.** At minimum split top-level conjunctions of premises into separately labelled conjuncts at declaration time (`label.1`, `label.2`) so `used`/`needed` report at that grain; document that finer (laconic [S2]) weakening is not attempted. Add a test with an "A ∧ B" premise where only A is used.
4. **Keep the three-valued honesty and surface the bound in every line.** Adopt a Nitpick-like vocabulary for the report's necessity and consistency fields (certified / bounded / unknown) and print the domain size and assignment budget with each result [S19,S27]. Never present "not shown necessary" as "idle".
5. **Use existing model finders as untrusted proposers and Mace4/Nitpick as differential oracles.** The `SatBackend` item (M3) can propose instantiations; separately, cross-check small corpus items against Mace4 [S22] and, for FO-expressible ones, RACE [S4] to catch search bugs and to compare minimal sets. Gödel original (inconsistent) vs Scott (consistent) [S12] is the natural first differential test for C3.
6. **Decide and document the ambiguity policy against ACE's.** ADR 0003's "ambiguity is an error" is a deliberate departure from ACE's deterministic rules plus paraphrase [S5,S6] and Naproche's ambiguous parsing [S7]. Record why (an audit tool must not guess; every silent resolution is a hidden premise, cf. ADR 0009) and what it costs (more rejected input; ACE-style fallbacks are available as an *explicit* "reading" the author picks). Keep the paraphrase echo from ACE regardless. Consider an LLM-redundancy ambiguity detector as an additional untrusted check [S29] but never as a substitute for parser ambiguity.
7. **Report conclusion-side coverage.** Per [S27], also flag when the claim is entailed by the *empty* premise set or by a strict subset of the claim's own structure (trivial claims), so an audit of a tautology does not read as a supported argument.
8. **Do not market individual items as new.** Phrase the contribution as the combination with kernel-certified witnesses (§3). In README/docs, cite Lean/Rocq for (a), Nitpick/Mace4/Alloy for (b),(c), justifications/MUS for (d), ACE for (e), so the claim survives review by someone from those communities.
9. **Defer** (low value now): SAT proofs of "no model up to size n" via DRAT/LRAT [not opened; unverified], argumentation-layer features from Carneades [S9] (M10 already scoped), and enumerating laconic justifications in general [S2].

## 7. Open questions this survey did not settle

- Whether any tool certifies *satisfiability* of a finite model inside an LCF/CIC kernel as a routine report (Lean `decide`, Rocq reflection would be the first places to look). Not surveyed.
- Whether Naproche has a used-premise report beyond what [S7] describes.
- Whether the Lowe/hermeneutics line has automated idle-premise detection after [S10] (the footnote names the criterion only).
- Whether ASP MUS work [AIJ 2023, unopened] gives certified minimality.
- Exact semantics of RACE's model-generation internals for exposing a consistency witness (only the help page and the 2008 paper were read).

## 8. Differences from earlier surveys

Survey 03 already cites Nitpick, Nunchaku, selector literals and LogiKEy reasoning tasks; survey 01 covers Lean `#print axioms`. This survey adds: justifications and laconic justifications [S1,S2], RACE's minimal-subset output [S4], ACE's *non*-error ambiguity policy [S5,S6], Alloy coverage analysis [S26,S27], AWS Automated Reasoning checks as an industrial analogue of (b),(c),(e) [S29], and the LLM argument-reconstruction line [S30–S33]. It also records two weaknesses in Canon's own report found by reading `report` (§4 items 1–2).

## 9. Sources

All opened on 2026-12-03 unless noted. "Grep" = searched with a pattern rather than read in full.

- S1 Kalyanpur, Parsia, Horridge, Sirin, *Finding all Justifications of OWL DL Entailments*, ISWC 2007. http://iswc2007.semanticweb.org/papers/267.pdf
- S2 Horridge, Parsia, Sattler, *Laconic and Precise Justifications in OWL* (ISWC 2008; slides). https://pdfs.semanticscholar.org/24a0/72ffcedf7f256992a587b882b549c128d128.pdf
- S3 Horridge, Parsia, Sattler, *The OWL Explanation Workbench* (abstract and reviews). https://www.semantic-web-journal.net/content/owl-explanation-workbench-toolkit-working-justifications-entailments-owl-ontologies
- S4 RACE Web Client Help. https://attempto.ifi.uzh.ch/site/docs/race_webclient_help.html
- S5 Fuchs, Kaljurand, Kuhn, *Attempto Controlled English for Knowledge Representation*, Reasoning Web 2008. https://attempto.ifi.uzh.ch/site/pubs/papers/reasoningweb2008_fuchs.pdf
- S6 ACE 6.7 Interpretation Rules (first 300 lines read). https://attempto.ifi.uzh.ch/site/docs/ace_interpretationrules.html
- S7 De Lon et al., *The Isabelle/Naproche Natural Language Proof Assistant*, CADE 2021. https://adelon.net/share/2021_IsabelleNaproche.pdf
- S8 Argdown syntax (first 300 lines read). https://argdown.org/syntax/
- S9 Gordon, Prakken, Walton, *The Carneades Model of Argument and Burden of Proof* (first 60 lines). https://webspace.science.uu.nl/~prakk101/pubs/GordonPrakkenWalton2007a.pdf
- S10 Fuenmayor, Benzmüller, *A Computational-Hermeneutic Approach for Conceptual Explicitation* (first half read, grep for the rest). https://arxiv.org/html/1906.06582v2
- S11 Benzmüller, Parent, van der Torre, *LogiKEy* (abstract; grep of HTML for consistency queries). https://arxiv.org/abs/1903.10187 and https://arxiv.org/html/1903.10187v6
- S12 Benzmüller, Woltzenlogel Paleo, *The Inconsistency in Gödel's Ontological Argument*, IJCAI 2016. https://ijcai.org/proceedings/2016/137
- S13 Lean reference manual, Axioms. https://lean-lang.org/doc/reference/latest/Axioms/
- S14 Batteries `Lint/Misc` (grep). https://lean4.party/docs/Batteries/Tactic/Lint/Misc.html
- S15 Plausible tactic docs. https://leanprover-community.github.io/mathlib4_docs/Plausible/Tactic.html
- S16 Rocq 9.3 Commands (`Print Assumptions`). https://rocq-prover.org/refman/proof-engine/vernacular-commands.html
- S17 Blanchette, Böhme, Paulson, *Extending Sledgehammer with SMT Solvers*, CADE 2011. https://www.tcs.ifi.lmu.de/staff/jasmin-blanchette/cade2011-sledge-smt.pdf
- S18 Sledgehammer user guide "Hammering Away" (grep). https://isabelle.in.tum.de/doc/sledgehammer.pdf
- S19 Blanchette, *Picking Nits* (Nitpick manual; first 120 lines and grep). https://isabelle.in.tum.de/doc/nitpick.pdf
- S20 Blanchette, Nipkow, *Nitpick*, ITP 2010 (abstract page). https://isabelle.in.tum.de/~nipkow/pubs/itp10.html
- S21 Nunchaku README. https://github.com/nunchaku-inria/nunchaku/blob/master/README.adoc
- S22 Prover9 manual, Mace4. https://prover9.org/manual-2026/mace4.html
- S23 Checking Prover9 Proofs with Ivy. https://www.cs.unm.edu/~mccune/ivy_check_prover9/
- S24 CAMUS (Liffiton). https://markliffiton.com/camus/
- S25 cvc5 tutorial, SMT solver outputs (grep). https://cvc5.github.io/tutorials/beginners/outputs.html
- S26 Alloy quick guide, unsatisfiable core. https://alloytools.org/quickguide/unsat.html
- S27 Torlak, Chang, Jackson, *Finding Minimal Unsatisfiable Cores of Declarative Specifications* (first 40 lines). https://groups.csail.mit.edu/sdg/pubs/2008/mincore-fm08.pdf
- S28 Fandinno, Schulz, *Answering the "why" in answer set programming* (abstract via CrossRef). https://doi.org/10.1017/s1471068418000534
- S29 Amazon Bedrock, Automated Reasoning checks concepts. https://docs.aws.amazon.com/bedrock/latest/userguide/automated-reasoning-checks-concepts.html
- S30 Betz, Richardson, *DeepA2* (abstract). https://arxiv.org/abs/2110.01509
- S31 Betz, Voigt, Richardson, *Critical Thinking for Language Models* (abstract). https://arxiv.org/abs/2009.07185
- S32 Betz, *Argunauts: Open LLMs that Master Argument Analysis with Argdown*, 2025-02-14. https://huggingface.co/blog/ggbetz/argunauts-intro
- S33 Ryu et al., *Argument Reconstruction as Supervision for Critical Thinking in LLMs*, arXiv 2603.17432 (abstract, and §3.1 description of AAR). https://arxiv.org/abs/2603.17432 and https://arxiv.org/html/2603.17432v4
- S34 Bleukx et al., *Using Certifying Constraint Solvers for Generating Step-wise Explanations* (abstract). https://arxiv.org/abs/2511.10428

Seen in search results only, not opened (treat as unverified): ASP MUS paper https://doi.org/10.1016/j.artint.2023.103931; Mace4 reference manual https://www.cs.unm.edu/~mccune/prover9/mace4.pdf; MARCO page https://markliffiton.com/marco/ (named in [S24]).
