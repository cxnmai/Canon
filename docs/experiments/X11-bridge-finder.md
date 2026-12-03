# X11. Finding the hidden assumption: certified bridge premises for arguments that do not follow

- Date: 2026-12-03
- Owner: main agent

## Hypothesis
When a claim does not follow, a bounded search over simple candidate premises can propose the hidden assumption the argument relies on. Candidates are universal implications between the predicates in the argument (`!x. P x ==> Q x`, with negations), ground facts (`P c`, `~P c`, boolean atoms), and pairs of these. A candidate qualifies when the kernel proves the claim from the premises plus the candidate, the candidate alone does not give the claim, and the premises plus candidate are consistent (certified model). On enthymemes and closed-world cases it proposes the assumption the literature names.

## Prediction (registered before implementation)
On the blind X9 translations of the three arguments that are invalid *as stated* because of a missing assumption (9 files):
1. **A2 (enthymeme):** the sourced hidden premise "everyone who deserves POW treatment is a lawful combatant", or its contrapositive, is among the top 3 suggestions in at least 2 of 3 files.
2. **A6 (exception):** the closed-world half "anyone excluded satisfies P" (`!x. excluded x ==> p x`), or the ground fact `~excluded dana`, is in the top 3 in at least 2 of 3 files.
3. **A1 (Duhem–Quine):** the auxiliaries (the seven-planets assumption *and* reliable instruments, as a pair) are proposed in at least 2 of 3 files. This is the diagnosis: refuting N needs the auxiliaries.
4. **No vacuous bridges:** no proposed bridge makes the premises inconsistent (checked by certified model).
5. **Cost:** under 3 s per file, median.

Refutation: the hypothesis is refuted if (1)–(3) together succeed in fewer than 4 of 9 files.

## Method
`crates/audit/src/bridges.rs`, v1 (written before any run). Candidates are tried in a fixed order: universal rules over pairs of same-sort predicates (four forms per pair), then propositional rules, then ground facts. Pairs of facts are tried only if no single candidate qualifies. The first 3 that qualify are shown. `canon check` prints them after a certified countermodel.

## Result (v1, as registered)
| File | Top 3 suggestions | Registered target in top 3? |
|---|---|---|
| T1/A1 | `newton ==> orbit_observed` | no (target: the auxiliaries as a pair) |
| T2/A1 | `newton ==> observed` | no |
| T3/A1 | `newton ==> orbit` | no |
| T1/A2 | `!x. pow x ==> lawful x` | **yes** |
| T2/A2 | `!x. pow x ==> lawful x` | **yes** |
| T3/A2 | `!x. pow x ==> lawful x` | **yes** |
| T1/A6 | `abode ==> british`; `abode ==> ~excl`; `~british ==> condP` | no |
| T2/A6 | `abode ==> british`; `abode ==> ~excl`; `excl ==> british` | no |
| T3/A6 | `abode ==> british`; `abode ==> ~excluded`; `~british ==> cond_p` | no |

- (1)–(3): **3/9**, under the threshold of 4.
- (4): holds by construction. Every bridge has a kernel-certified model of premises plus bridge.
- (5): holds. 0.01–0.15 s per file.

## Verdict (v1)
**Refuted as registered.** The diagnosis:
- **A1 is arguably a target error, not a finder error.** Given the premises, `newton ==> observed` is logically *weaker* than assuming both auxiliaries, and it states the Duhem–Quine point directly: the argument treats the theory alone as predicting the observation. The registered target was the conventional textbook gloss, not the weakest sufficient assumption.
- **A6 shows the real defect: ranking.** The first bridge, `!x. abode x ==> british x`, makes the claim follow by *bypassing* the stated rule. It replaces the argument instead of completing it. The ground fact and the closed-world half were never reached because rules are listed first.
- Weakest-first ranking would not fix this. `abode ==> british` is weaker than `abode ==> ~excl` given the rule, and the weakest sufficient assumption is always the argument's corresponding conditional, which is uninformative.

## X11b (registered 2026-12-03, after the v1 result, before implementation)
**Change (v2):**
- Collect *all* qualifying candidates, including pairs of facts (always tried).
- Rank by (a) the number of stated premises the kernel proof uses, descending: a hidden assumption should complete the argument, not replace it; then (b) fewer assumptions; then (c) the v1 order.

**Held-out data:** the v1 failures were diagnosed on X9 files, so v2 is scored on files it was not designed against:
- `x6/translations/{A1,A2,A6}.cn` and `x8/translations/{A1,A2,A6}.cn` (for X8, each reading under which the claim fails counts separately; the file scores if every failing reading's top 3 contains its target);
- the corpus files `e1a-duhem-quine.cn`, `e2-enthymeme-pow.cn`, `e6a-statute-exception.cn`.

**Targets:** unchanged from X11. A1: the auxiliaries (as a pair, or any bridge that uses the auxiliary premise structure: the main conditional and the failed observation). A2: the sourced bridge or its contrapositive. A6: the closed-world half or `~excluded dana`.

**Predictions:** (1) at least 6 of the 9 files score; (2) on the X9 files, v2 puts the closed-world half first in A6 in at least 2 of 3 (diagnostic, not part of the held-out claim); (3) median under 3 s per file. X11b is refuted if fewer than 5 of 9 score.

## X11b result
| File | Top suggestion(s), v2 | Scores |
|---|---|---|
| x6/A1 | `newton ==> orbit_observed`; `newton ==> ~predicts_orbit` | no: this translation never links the prediction to the observation, so the auxiliaries alone cannot suffice |
| x6/A2 | `!x. deserves_pow x ==> lawful_combatant x` | yes |
| x6/A6 | `!x. excluded x ==> cond_p x` first | yes |
| x8/A1 | pair `planets7` and `telescopes` first in the `observable` and `implicit` readings; only `newton ==> obs` in `occurrence` (no link premise) | no (registered: every failing reading) |
| x8/A2 | `!x. pow x ==> lawful x` (reading `stated`; `implicit` is proved) | yes |
| x8/A6 | `!x. excl x ==> p x` first (reading `sufficient`; `exact` is proved) | yes |
| e1a | pair `a1` and `a2` first | yes |
| e2 | `!x. pow x ==> lawful x` | yes |
| e6a | not applicable: the claim follows | no (counted as a miss) |

- (1): **6/9**. Predicted ≥ 6: **holds**.
- (2), diagnostic: on the X9 files, v2 puts the closed-world half first in A6 in 3/3, and the auxiliary pair first in A1 in 3/3.
- (3): median 0.05 s, max 0.24 s: **holds**.

## Verdict (X11b)
**Supported** on held-out files. Ranking by "uses more of the stated premises" (complete, don't replace) gives the sourced hidden assumption first wherever the formalization makes it reachable.

The two A1 misses are translations that dropped the link between prediction and observation. The bridge finder cannot repair a formalization that lost structure (compare X8/A4).

**Known weakness:** irrelevant but certified bridges rank high when the vocabulary has distractor predicates. Examples: `!x. excl x ==> ~tall x` (tall is a distractor) ranks second in every A6 file. Relevance is not a logical property; this needs either user vocabulary hints or a plausibility layer outside the trusted path.

