# T1. Characterizing the categorical imperative: what the derivation actually needs

- Date: 2026-12-01
- Status: **definitions and proofs on paper; every concrete claim is checked by the untrusted prototype `crates/lab` (tests in `crates/lab/tests/t1.rs`, generated tables in [T1-results.md](T1-results.md)). Not kernel-checked.** Kernel re-proof is part of M6–M7.
- Premise types follow [ADR 0009](../decisions/0009-premise-justification.md).

## 0. Results at a glance

| # | Claim | Status |
|---|---|---|
| P1 | Formality and unconditionality, the properties the literature emphasizes, do **not** determine the categorical imperative. 13 pairwise-distinct sampled principles satisfy both, including an aggregative rule and an externality ("harm") rule. | proof + lab |
| P2 | "Formal" is relative to a vocabulary. Kant's "abstraction from all matter" is a *restriction on vocabulary*, not a consequence of formality. | proof |
| T1 | On well-formed maxims in coherent structures, three axioms, **Exhaustion**, the **Hypothetical-imperative bridge**, and the **Impossibility bridge**, characterize the practical-contradiction test (PCI) uniquely. Each is independent. Formality and unconditionality are then *implied*, so they do no work. | proof + lab |
| P3 | Under nature coherence (C), failing the logical test implies failing the practical test. Without C this is false. | proof + lab |
| P4 | Exhaustion is **inconsistent** with counting the contradiction-in-will test as part of the categorical imperative: the beneficence maxim survives its own law yet fails CW. | proof + lab |
| T2 | Exhaustion relativized to necessary ends, plus the two bridges and a necessary-end bridge, characterize PCI ∨ CW uniquely. Each axiom is independent. | proof + lab |
| P5 | Imperfect-duty verdicts are not determined by any principle that only reads the means-end facts. They require *necessary ends* in the vocabulary, which is a material element. | proof + lab |
| P6 | The reciprocity thesis (4:447.07) is not analytic. "Negatively free" (unconditional + formal) principles are not unique (P1). It holds exactly when the bridges of T2 are added, which locates the synthetic content Kant says needs a "third term" (4:447.10). | proof |
| O7 | On Kant's four examples: the practical-contradiction and contradiction-in-will tests together **pass the suicide maxim**, so Kant's verdict needs the teleological premise. An aggregative rule matches Kant on all four examples, so **the four examples cannot tell Kant's test apart from consequentialist aggregation**. Every verdict rests on named empirical facts of the encoding. | lab |

Within the six surveys ([research/](../research/)) we found no characterization theorem of this kind for the categorical imperative. Novelty beyond those surveys has not been checked.

## 1. Why a characterization theorem

Kant's Section II argument (4:420.19–4:421.07) is a *uniqueness* claim: "There is therefore but one categorical imperative" (4:421.07). Uniqueness claims about rules have a standard rigorous form. Social choice theory (May's theorem for majority rule, Arrow's theorem) fixes a space of all possible rules, states axioms, and proves which rules satisfy them. Independence of each axiom is then shown by a rule that violates only that axiom.

We apply that form to the categorical imperative. Fix a space of *all* candidate principles over finite practical structures. Translate each step of Kant's derivation into an axiom. Then ask which principles satisfy which axioms. This turns the old informal objections into decidable questions with machine-checkable answers. The objections are Hegel's emptiness charge and the "gap" between "conformity to law as such" and "can will as universal law" (survey 05 §3).

## 2. Practical structures

All sets are finite. A **practical structure** `S` consists of:

- situations `Sit`, acts `Act`, ends `End`. A **maxim** is a triple `m = (c, a, e)`: "in situation `c`, I do `a` in order to realize `e`" (the SEP's standard form; survey 05).
- the **actual world** `W0`, and for each maxim `m` the **universalized world** `Wm`, in which `m` is a universal law. A world `W` has
  - `avail_W ⊆ Sit × Act`: which acts are performable in which situations;
  - `eff_W ⊆ Sit × Act × End`: which act realizes which end in which situation.
- three sets of ends: `Nec` (ends every rational agent necessarily wills), `Nat` (natural purposes), and `Des` (contingently desired ends).

Definitions:

- **Axiom C (nature coherence):** in every world, `eff(c,a,e) ⇒ avail(c,a)`. An act realizes nothing where it can't be performed.
- **Well-formed (WF):** `m = (c,a,e)` is well-formed iff `eff_W0(c,a,e)`. The maxim is instrumentally rational in the actual world.
- **Self-profile:** `π(m) = (avail_Wm(c,a), eff_Wm(c,a,e))`. Under C, a well-formed maxim has profile `TT`, `TF` or `FF`, because `FT` is impossible.
- **Destroys:** `Wm` destroys end `n` iff for some situation `c'`, some act realizes `n` in `c'` in `W0` but none does in `Wm`.
- A **principle** is any function `P(S, m) ∈ {pass, fail}`.

**Modeling premise M-comply.** In `Wm`, everyone in `c` performs `a`, so no other act is performed in `c`. This is our reading of "universal law of nature" (4:421.18). In the encodings it shows up as disabling the alternative acts in `c`.

## 3. Principles and axioms

### Candidate principles

| Principle | Fails `m = (c,a,e)` iff | Reading |
|---|---|---|
| Lci | `¬avail_Wm(c,a)` | logical contradiction: the act is impossible under its own law |
| Pci | `¬eff_Wm(c,a,e)` | practical contradiction (Korsgaard): the act no longer achieves the end under its own law |
| Cw | `Wm` destroys some `n ∈ Nec` | contradiction in will |
| Tci | `Wm` destroys some `n ∈ Nat` | teleological contradiction |
| PciCw, PciCwTci | disjunctions of the above | combined Kantian tests |
| FailIfTf | `avail_Wm(c,a) ∧ ¬eff_Wm(c,a,e)` | Pci without the impossibility clause |
| Harm | some other `m' ∈ eff_W0` is not in `eff_Wm` | externalities |
| Agg | `|eff_Wm| < |eff_W0|` | aggregate efficacy loss (a crude consequentialism) |
| PassAll, FailAll | never / always | trivial |
| Heteronomy | `e ∉ Des` | conditioned on desire |

### Axioms, and what in the text each one renders

Quantified over all coherent `S` and all well-formed `m`.

| Axiom | Statement | Text rendered | Catalog | Premise type |
|---|---|---|---|---|
| **Uc** (unconditionality) | `P(S,m)` does not change when `Des` changes | a categorical imperative has no condition (4:414.12–23, 4:420.19–4:421.03) | 05 P5, P10 | textual |
| **Form** (formality) | `P` is invariant under relabelling situations, acts and ends | the commentators' "abstraction from all matter"; Ak anchor to be fixed in K0 | (05b P8, part) | interpretive |
| **Exh** (exhaustion) | `π(m) = TT ⇒ pass` | an imperative contains only the law and the necessity of the maxim's conformity to it; "nothing remains but" conformity (4:420.28–4:421.03) | 05 P10 = 05b P8 | textual + interpretive |
| **Hi** (hypothetical-imperative bridge) | `π(m) = TF ⇒ fail` | "can *will*" (4:421.07) read through "whoever wills the end wills the means" (4:417.08). Willing `Wm` while acting on `m` wills `e` and wills a world in which `a` does not achieve `e`. | 05 P6, P12 | textual + interpretive |
| **Imp** (impossibility bridge) | `π(m) = FF ⇒ fail` | a maxim that "cannot … even be conceived" as universal law (4:424.04) | 05 P18 | textual + interpretive |
| **ExhN** | `π(m) = TT ∧ Wm destroys no necessary end ⇒ pass` | exhaustion relativized to necessary ends | (new) | interpretive |
| **HiN** (necessary-end bridge) | `Wm` destroys some `n ∈ Nec ⇒ fail` | rational beings necessarily will happiness (4:415.32) and the development of their capacities (4:423), and will the means (4:417.08) | 05 P6, P7 | textual |
| **C**, **WF**, **M-comply** | as in §2 | — / Singh 2022 needed WF (survey 06) / FLN 4:421.18 | 05 P17 | modeling |

## 4. Results

**Proposition 1 (underdetermination).** Uc and Form are satisfied by PassAll, FailAll, Lci, Pci, Cw, Tci, PciCw, PciCwTci, FailIfTf, LciCw, FailIfTfCw, Harm and Agg, and these are pairwise distinct.
*Proof.* Each is defined from `avail`, `eff`, `Nec` and `Nat` without naming any particular situation, act or end. So each is invariant under relabelling and does not read `Des`. Distinctness: [T1-results.md](T1-results.md) §4 lists sampled points separating every pair (test `sampled_axiom_matrix_…`). ∎
*Consequence.* "The CI abstracts from all ends and binds unconditionally", the core of the 4:420–421 argument as usually stated, does not yield FUL under any reading. An aggregative rule passes the same filter. This is the emptiness/gap objection stated as a theorem.

**Proposition 2 (formality is vocabulary-relative).** Extend the vocabulary with a predicate `Pleasant ⊆ End`. The hedonist principle "fail iff `e ∉ Pleasant`" is then invariant under every relabelling that preserves the structure (isomorphisms must preserve `Pleasant`), and it does not read `Des`.
*Proof.* Immediate from the definitions. ∎
*Consequence.* Form cannot express "abstraction from matter". What excludes hedonism is the premise that the categorical imperative may consult *only* the practical-form vocabulary (`avail`, `eff`, and possibly `Nec`/`Nat`). Call it **Voc**. Voc is a separate premise, and P5 shows Kant's own tests violate its strictest version.

**Theorem 1 (characterization of the practical-contradiction test).** On well-formed maxims of coherent structures, a principle satisfies Exh, Hi and Imp iff it agrees with Pci.
*Proof.* By C, a well-formed maxim has profile TT, TF or FF. Exh fixes TT ↦ pass, Hi fixes TF ↦ fail, Imp fixes FF ↦ fail, which is exactly Pci. Conversely, Pci satisfies all three. ∎
*Independence.* Drop Exh: FailAll satisfies the rest. Drop Hi: Lci does. Drop Imp: FailIfTf does. Drop C: profile FT appears and is left open (test `lci_without_axiom_c_…`). Drop WF: verdicts on ill-formed maxims are unconstrained.
*Corollary.* Exh + Hi + Imp imply Uc and Form, since Pci reads only the self-profile, which is invariant and ignores `Des`. **The premises the derivation is usually summarized by (unconditionality, formality) are redundant. The load-bearing premises are Exh (survey 05 P10) and the bridge Hi (05 P6 + P12).** In other words, the content of the CI under this reading comes from the principle of instrumental rationality (4:417.08), applied to the universalized world.

**Proposition 3.** Under C, `Lci(m) = fail ⇒ Pci(m) = fail`. Without C there is a structure where Lci fails and Pci passes.
*Proof.* `¬avail ⇒ ¬eff` by C. The countermodel is in test `lci_without_axiom_c_…`. ∎ This states Korsgaard's claim that the practical reading subsumes the logical one, and shows it depends on C.

**Proposition 4 (exhaustion vs contradiction in will).** No principle satisfies Exh and fails every maxim that Cw fails.
*Proof.* In the beneficence encoding, the maxim (OtherInNeed, Ignore, SaveEffort) has profile TT, so Exh demands pass. But `Wm` destroys the necessary end Helped, so Cw fails it (test `exhaustion_is_inconsistent_…`). ∎
*Consequence.* If 4:420–421 is read with Exh, the derived imperative contains only the contradiction-in-conception test, and the imperfect duties (examples 3–4, 4:423–424) do not follow from it. Keeping them requires weakening Exh to ExhN.

**Theorem 2 (characterization of the combined test).** On well-formed maxims of coherent structures, ExhN, Hi, Imp and HiN characterize PciCw.
*Proof.* If `Wm` destroys a necessary end, HiN gives fail. Otherwise, Theorem 1's case analysis applies with ExhN in place of Exh. Both cases agree with PciCw. ∎
*Independence:* drop ExhN → FailAll; drop Hi → LciCw (Lci ∨ Cw); drop Imp → FailIfTfCw (FailIfTf ∨ Cw); drop HiN → Pci. Each satisfies exactly the other three (lab: test `sampled_axiom_matrix_…`). PciCw is the only one of the 14 sampled principles satisfying all four.

**Proposition 5 (imperfect duties need necessary ends in the vocabulary).** There are coherent structures `S`, `S'` that agree on `W0` and on every `Wm` and differ only in `Nec`, such that PciCw fails the talents and beneficence maxims in `S` and passes them in `S'`.
*Proof.* Empty `Nec` in the talents and beneficence encodings (test `imperfect_duty_verdicts_…`). Every principle that ignores `Nec` gives the same verdict on `S` and `S'`. ∎
*Consequence.* The contradiction-in-will test is not "formal" in the strict Voc sense. It consults a material element: ends that rational agents necessarily have (happiness, 4:415.32). Kant's two tests therefore rest on different vocabularies. This is a precise version of a known tension.

**Proposition 6 (the reciprocity thesis inherits the bridges).** Read "negatively free" as Uc ∧ Form (independence from contingent determining grounds, 4:446.07–10), and the reciprocity thesis as "every negatively free principle is the moral law" (4:447.07). Then the thesis is **false** over all principles (by P1, Agg is negatively free). It is **true** over principles that also satisfy ExhN, Hi, Imp and HiN (by T2).
*Consequence.* Allison treats the reciprocity thesis as analytic. Here it is analytic only *relative to the same bridge premises* that carry the Section II derivation. Groundwork II and III share one weakest link. This fits Kant's own remark that the principle of a good will is synthetic and needs a "third term" (4:447.10): the third term must supply Exh/ExhN and the bridges.

**Observation 7 (the examples).** See [T1-results.md](T1-results.md) §1–2.
- Kant's verdicts on all four examples are reproduced by PciCwTci. Suicide fails only through Tci, so it needs the teleological premise "life-preservation is a natural purpose" (4:422).
- Agg (and Harm) also fail all four. **Kant's examples are not diagnostic** between his tests and aggregative or externality rules. The constructed loud-music case separates them: Agg fails it while every Kantian test passes it.
- Tennis: Pci fails the maxim purely because of a congestion fact ("if everyone plays at that time, courts are full"). This is the known coordination problem, and the sensitivity analysis names the single fact it rests on.
- False promise: Pci's verdict rests on one empirical fact (universal false promising makes promises ineffective). Lci's verdict rests instead on whether promising stays *performable*. Which test applies is decided by an empirical question about collapsing practices, not by logic.

## 5. Consequences for the plan

1. The "five readings" of the contradiction test (ADR 0008) are better modelled as a **parameter space**: which ends are protected (the maxim's own end / necessary ends / natural purposes) × what counts as failure (performability vs efficacy). Kleingeld's volitional and Wolf's causal readings still have to be located in it (T2).
2. M6's FUL derivation should target Theorem 1/2 as its kernel statement, with premises Exh/ExhN, Hi, Imp, HiN, C, WF and M-comply. Its countermodels are the independence witnesses above.
3. The regression suite must include **discriminating cases** (loud music and the like), not only Kant's four examples.

## 6. Limits and threats to validity

- **The theorems are short because the modeling does the work.** Once maxims are triples and universalization is a single world `Wm`, Theorem 1 is a case split. Its value is that it moves the whole weight of the derivation onto *named* premises (C, WF, M-comply, Exh, Hi, Imp). Each of those can be attacked separately. An objection to Kant's derivation now has to say which one it rejects.
- Simplifications: agents are implicit and ends are not indexed by agent; universalization is one step with total compliance; structures are finite; the lab's principle space is a finite list. The theorems quantify over *all* principles (proofs on paper). The lab only checks instances.
- Sensitivity is single-fact. Redundantly supported verdicts show no critical fact. Proper minimal premise sets come with M3 (MUS search).
- Ak anchors come from survey 05, which checked them against korpora.org. The Form row still needs an anchor (K0).

## 7. Next (theory track)

See the roadmap, track T: T2 the readings as parameters, agent-indexed ends, and maxim individuation; T3 the Formula of Humanity and the class of structures on which it coincides with FUL; T4 the reciprocity thesis and the 4:450 circle with agents and desires; T5 a will logic (replacing survey 03's KD proposal); T6 the search for impossibility theorems.
