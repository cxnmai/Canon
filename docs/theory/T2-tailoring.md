# T2. Tailoring: the universalizability test cannot be both exhaustive and description-proof

- Date: 2026-12-01
- Status: **proofs on paper; checked by the untrusted prototype `crates/lab` (module `t2`, tests in `crates/lab/tests/t2.rs`, generated tables in [T2-results.md](T2-results.md)). Not kernel-checked.**
- Builds on [T1](T1-characterizing-the-ci.md). Premise types follow [ADR 0009](../decisions/0009-premise-justification.md).

## 0. Results at a glance

| # | Claim | Status |
|---|---|---|
| T2.1 | **Impossibility.** No principle satisfies Exhaustion, the Hypothetical-imperative bridge (the two T1 axioms that carry the derivation), and Redescription invariance, over structures where practices collapse once their misuse is widespread enough. | proof + lab |
| T2.2 | **Characterization of the repair.** Restrict Exhaustion and the bridge to *canonical* descriptions, and keep Redescription invariance. Exactly one principle satisfies all three: the practical-contradiction test evaluated on the canonical description. | proof + lab |
| T2.3 | **Cost of the repair.** Under the canonical (means-end) description, a maxim's verdict depends only on its act and end. The circumstances clause of a maxim then does no work. | proof |

Each axiom set's members are pairwise jointly satisfiable, so T2.1 is tight: PCI satisfies Exh + Hi, PassAll satisfies Exh + Ri, FailAll satisfies Hi + Ri ([T2-results.md](T2-results.md) §2).

## 1. The problem

The tailoring objection is a standard one (survey 05 §7: "maxims made specific to a time and person"). The agent describes the maxim so narrowly that its universalization changes nothing: "when *I* need money *on this date*, make a false promise". Few people are ever in that circumstance, so promising survives universal adoption of the narrow maxim, and the practical test passes. T1 assumed one fixed description per maxim, so it could not see this. T2 makes descriptions explicit.

## 2. Model

- **Atoms** are fine-grained circumstances `s`, each with a weight `w(s) > 0` (how often it occurs). A **maxim** `m = (C, a, e)` covers a nonempty set of atoms `C`: "in any circumstance in `C`, do `a` in order to `e`". A narrower `C' ⊆ C` (same act and end) is a **redescription** of the act tokens in `C'`.
- **Well-formed:** `a` realizes `e` in every atom of `C` in the actual world `W0` (as in T1).
- **Universalization with practices** (*modeling* premise; `empirical` in each instance): some acts are *practices* with a threshold `θ`. Promising is one. In `W_m`, a practice act stops realizing anything once `w(C) ≥ θ`. Universal misuse that covers enough of life destroys the practice (Kant: promising "would become impossible", 4:422). Other facts are unchanged.
- **Practical test (Pci):** `m` fails iff some atom in `C` where `a` no longer realizes `e` in `W_m`.
- **Canonical description:** `canon(C, a, e) = ({s : a realizes e in s in W0}, a, e)`. It keeps exactly the circumstances in which the agent's means-end reason applies and drops everything that makes no difference to it (who, when). *Interpretive* premise **Canon**: "the maxim to be tested is the canonical description". It is one way of making precise O'Neill's view that maxims are underlying principles, not arbitrary descriptions.

## 3. Axioms (on well-formed maxims)

| Axiom | Statement | Text / source |
|---|---|---|
| **Exh** | if acting on `m` survives `W_m`, `m` passes | T1 Exhaustion (4:420.28–4:421.03) |
| **Hi** | if it does not survive, `m` fails | T1 bridge (4:417.08, 4:421.07) |
| **Ri** | if `C' ⊆ C` (same act and end), `m` and its narrowing get the same verdict | that a test of the *will* cannot be gamed by wording (anti-tailoring; survey 05 §7) |
| **ExhCanon, HiCanon** | Exh and Hi restricted to canonical maxims | Exh/Hi + Canon |

## 4. Results

**Theorem T2.1 (impossibility).** No principle satisfies Exh, Hi and Ri on the structure *tailored promise*: atoms `me-today` (weight 1) and `others-in-need` (weight 99); one practice act FalsePromise with threshold 50; FalsePromise realizes GetMoney in both atoms in `W0`.
*Proof.* Let `M = ({me-today, others-in-need}, FalsePromise, GetMoney)` and `M' = ({me-today}, FalsePromise, GetMoney)`. Both are well-formed and `M'` narrows `M`. `w(M) = 100 ≥ 50`, so the practice collapses in `W_M`: `M` does not survive, and Hi gives fail. `w(M') = 1 < 50`, so `M'` survives, and Exh gives pass. Ri demands equal verdicts. Contradiction. ∎ (Test `tailoring_impossibility_witness`.)
*Consequence.* T1 showed that the categorical imperative's content under the practical reading is fixed by Exh and Hi. T2.1 shows that this content is **manipulable by description**: any test that satisfies both can be gamed by narrowing. The tailoring objection is not a defect of some formalization. It follows from the two premises the derivation needs.

**Theorem T2.2 (the canonical repair is unique).** On well-formed maxims, a principle satisfies ExhCanon, HiCanon and Ri iff it agrees with CanonPci (the practical test applied to `canon(m)`).
*Proof.* Let `m = (C, a, e)` be well-formed. Then `C ⊆ canon(C)`, because every atom of `C` is one where `a` realizes `e`. Also `canon(m)` is well-formed and canonical. By Ri, `P(m) = P(canon(m))`. By ExhCanon and HiCanon, `P(canon(m)) = Pci(canon(m))`. Conversely, CanonPci satisfies Ri because `canon` ignores `C`, and it equals Pci on canonical maxims. ∎ (Lab: CanonPci is the only sampled principle satisfying all three.)

**Proposition T2.3 (cost).** `canon(C, a, e)` does not depend on `C`, so CanonPci's verdict depends only on `(a, e)`.
*Consequence.* With Canon, "when in need" in the false-promise maxim is idle: the verdict is the same as for "make a false promise to get money" in any circumstance where it works. This blocks tailoring, but it also blocks every *legitimate* use of circumstances that do not change the act's efficacy. If a Kantian needs circumstances to matter morally beyond efficacy (e.g. "lie *to a murderer at the door*"), they need a different canonicalization, one that reads the agent's actual reasons. That requires an attitude model, which the means-end structure lacks (open, T4/T5).

## 5. What this changes

1. **Canon is a load-bearing premise** of any Kantian derivation that is immune to tailoring. It goes into the premise catalog (K0) as `interpretive`, with its rivals named: describe by the agent's stated reasons, describe by the agent's actual reasons, describe by the most general description the agent would accept.
2. The M6/M7 kernel statements should be stated over canonical descriptions, with Ri as an explicit target property.
3. **Regression suite:** the tailored promise is a required negative control for every reading.

## 6. Limits

- One threshold practice and a weight model of prevalence. Smooth degradation of practices, with partial compliance, is still open: under graded efficacy, Exh/Hi need a cut-off, and the cut-off is itself a premise.
- Narrowing only (`C' ⊆ C`). Overlapping redescriptions are a stronger requirement and would strengthen T2.1.
- The canonical description uses the actual world's efficacy. If the agent is mistaken about efficacy, the canonical maxim and the agent's maxim come apart (open).
