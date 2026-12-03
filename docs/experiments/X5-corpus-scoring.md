# X5. Scoring Canon against the argument-corpus predictions

Date: 2026-12-03.

## Hypothesis

Canon's `canon check` reproduces, for the class-A entries (1–8) of `docs/research/08-argument-corpus.md`, the outputs that file predicted by hand from the audit code: verdict, used/unused premises, needed/replaceable, consistency, countermodel size.

## Prediction

The predictions are the "Predicted Canon output" bullets of entries 1–8, written by another agent on 2026-12-03 before any run (its §0: "None of it was run"). They are copied verbatim below. The only thing registered here, before running the entries, is the scoring rule:

- Every bullet-level claim in those blocks is one **item**. Each item gets MATCH, MISMATCH, or NOT-EXPRESSIBLE (the `canon check` file format or Canon cannot state or observe it).
- Match rate = MATCH / (MATCH + MISMATCH). NOT-EXPRESSIBLE items are excluded from the rate and counted separately.
- **Threshold (registered before running): the hypothesis is supported if match rate ≥ 80% and at most 25% of all items are NOT-EXPRESSIBLE; it is refuted if the match rate is < 60%; otherwise inconclusive.** A countermodel size counts as MATCH only if it equals the predicted number exactly.
- Timing: each file is run with a release build; a file is "practical" if it is under 1 s (X1/X3 convention).

### Entry 1

- **Predicted Canon output:**
  - (A) claim0 does not follow. Certified countermodel with **0 elements** (sort-free), e.g. `n=T, a1=F, a2=T, o=F`.
  - (B) proved by modus tollens from `{law, nobs}`, no postulate (intuitionistic, `~` is `==> F`).
  - (C) proved; used `{law, nobs, aux1, aux2}`, none unused; each of the four is "needed" with its own certified countermodel; consistency witness exists.
  - **Blame test:** claim `~ a1` from `{law, nobs, n, a2}` is also proved. The same observation licenses blaming any one member, which is the point of the diagnosis.

### Entry 2

- **Predicted Canon output:**
  - Declared `{p1, idle}`: no proof. Certified countermodel at **1 element** (`illegal=T, lawful=F, pow=T, foreign=T`).
  - Declared `{p1, p2imp, idle}`: proved from `{p1, p2imp}` by contraposition; `idle` unused; no postulate.
  - **Undeclared-assumption test:** prove the claim with `p2imp` as a kernel hypothesis but declare only `{p1, idle}`. The report must list `p2imp` as an *undeclared assumption*. This is the cleanest test of the feature ADR 0013 calls central.

### Entry 3

- **Predicted Canon output:**
  - Equivocal: claim does not follow; certified countermodel at **1 element** (`desired=T, capable=T, worthy=F`). The audit cannot say "equivocation", but the countermodel shows the two predicates are independent.
  - One sense: proved from `{d, bridgeW}`, `idle` unused, no postulate. The report shows the conclusion rests on exactly `bridgeW`, the premise SEP calls false (a fidelity judgement Canon records, not decides).

### Entry 4

- **Predicted Canon output:**
  - Consistency: **no witness** up to size 3 (`NoModel { searched_up_to: 3 }`). The kernel derives `barber ⊢ F` (instantiate `x := b`; `p = ~p ⊢ F` is intuitionistic), so the report should say the premise set is inconsistent, not merely "no model found".
  - Claim proved from `{barber}` alone, via `F ⊢ anything` (the kernel's `contr`); `men`, `some` reported **unused**; no postulate.
  - Necessity of `barber`: dropping it gives a certified countermodel at 1 element (`god_exists=F`). This is the vacuity signature: the claim follows from a premise that has no model.

### Entry 5

- **Predicted Canon output:**
  - Consistency: no witness at any size (the MP chain is valid for any identification of the `a_i`); kernel proves `⊢ F` from all five by three `mp` steps; no postulate.
  - Drop-one models (each a certified countermodel to `F`, hence a model of the other four): drop `base` → **1 element**; drop `end` → **1 element**; drop any of `t12`, `t23`, `t34` → **2 elements** (the `a_i` split into a true block and a false block).
  - Therefore the minimal inconsistent set is **all five**. The existing premise report does not search for minimal sets over subsets ("[ ] Minimal-premise-set search" in the ROADMAP), but per-premise necessity yields this directly.
  - **Fidelity trap:** the universal form `! x y. adj x y /\ nh x ==> nh y` with `adj` a free relation is **consistent** (take `adj` empty). Canon will not reproduce the paradox without an axiomatization of "adjacent in a chain", which is not first-order. A good negative control for a faithful encoding.

### Entry 6

- **Predicted Canon output:**
  - Proved from `{r1, r2, f1, f2, f3}`; `f4` **unused**; no postulate expected (no `bool` quantifier; the `=`-to-implication step is intuitionistic).
  - Necessity: `r2` is needed with a certified countermodel at **1 element** (`prevented(dana)=T`): the closed-world half is load-bearing, which is what the paper says informally. `f3` likewise.
  - **Rule blocked is not negation:** replace `f3` by `pc(dana) /\ ~ qc(dana)` and claim `~ becomes(dana)`. Expected: not provable; countermodel at **1 element** (`becomes=T`: `r1` is only sufficient). This follows from the logic; the paper does not state it.
  - Presumption clause (s.1(2) shape): encode `foundling x /\ ~ contrary_shown x ==> born_in_uk x`. Canon today proves it only when `~ contrary_shown(x)` is declared, and reports it used. That is the audit-useful reading of "unless the contrary is shown", and it makes the burden explicit. True defeasibility (retraction when `contrary_shown` is later added) is the planned layer.

### Entry 7

- **Predicted Canon output (what the repo already claims, to be scored again as a regression):**
  - Reading A: claim does not follow; certified countermodel at **2 worlds**.
  - Reading B: proved by one `mp` of `LinkB` and `Know`; used `{LinkB, Know}`; `Truth` reported **unused**; the report shows the claim rests on exactly the contested link premise.

### Entry 8

- **Predicted Canon output:**
  - Claim does not follow. Smallest certified countermodel at **2 elements** per sort: `ex` is true for (`x0`,`w0`) and (`x1`,`w1`) only, so each being misses a world but every world has a being. Size 1 is impossible (`p1` would force `~ex x0 w0`, and the claim would hold).
  - Converse proved from `{conv}`, no postulate (intuitionistic).
  - Reading the sort `'w` as times (the temporal reading) gives the same model. The Haldane defence needs a modelling of the per-se order that no entry here provides; mark **unverified** how to encode it.

## Method

- Code: none new. Inputs are the `.cn` files in `examples/corpus/` (`e<entry><letter>-*.cn`) and `docs/experiments/x5-failing/`. Premises in a `.cn` file accumulate, so a variant that changes the premise set is either a later claim after extra `premise` lines or a separate file.
- Command (release build, own target dir): `CARGO_TARGET_DIR=target/x5 cargo build --release -p canon-cli --bin canon`, then `target/x5/release/canon check FILE`. Exit status 0 iff every `claim` was proved and every `refute` got a certified countermodel.
- Before registering the scoring rule I ran only `entry.cn` (to learn the output format); no corpus entry had been run.
- Timing: mean wall time of 10 runs of the whole process (includes process start). AMD Ryzen AI 7 PRO 350, 16 threads, Linux, release profile.
- Files (all exit 0): `e1a e1b e2 e3a e3b e4b e4c e5a e5b e5-sorites-drop-{base,t12,t23,t34,end} e6a e6b e6c e7a e7b e8a e8c`. Failing, moved to `x5-failing/`: `e4a-barber.cn`, `e8b-contingent-beings-converse.cn`.
- Encoding notes: multi-binder quantifiers `! x y : 'g.` do not parse (`expected ':'`), so entry 5's universal form uses nested binders. `F` is accepted as a claim.

## Result

### Per-item score

Verdict = proved / does not follow. "Size" = certified countermodel size. All countermodels were kernel-certified (the CLI prints them only so).

| Entry | Item | Predicted | Observed | Score |
|---|---|---|---|---|
| 1 | A: `~n` from {law, nobs} | no follow | `refute A_BlameTheory`: does not follow | MATCH |
| 1 | A: size | 0 elements | `countermodel with 0 element(s)` (`n=T,a1=F,a2=F,o=F`; the entry's `e.g.` differs, still a model) | MATCH |
| 1 | B: `~(n/\a1/\a2)` proved, no postulate | proved by MT | Proved; Rests on Law, NotObserved; `Postulates: none` | MATCH |
| 1 | C: `~n` proved from all four | proved | Proved; `Rests on: Law, NotObserved, Aux1, Aux2` | MATCH |
| 1 | C: none unused | none unused | `Not used: none` | MATCH |
| 1 | C: each of 4 needed with countermodel | needed x4 | all four `needed ... certified countermodel with 0 element(s)` | MATCH |
| 1 | C: consistency witness | exists | `certified model with 0 element(s)` | MATCH |
| 1 | Blame `~a1` from {law,nobs,n,a2} | proved | Proved (`e1b`), all four needed | MATCH |
| 2 | no bridge: verdict | no proof | does not follow | MATCH |
| 2 | no bridge: size | 1 element | 1 element (`illegal=T, lawful=F, pow=T, foreign=T`, exactly the predicted model) | MATCH |
| 2 | with bridge: proved from {p1, p2imp} | proved | `Rests on: P1, Bridge` | MATCH |
| 2 | `idle` unused | unused | `Not used: Idle` | MATCH |
| 2 | no postulate | none | `Postulates: none` | MATCH |
| 2 | undeclared-assumption test | `p2imp` listed as undeclared | cannot be run: the CLI treats every file premise as declared; there is no way to prove from a hypothesis that is not declared | NOT-EXPRESSIBLE |
| 3 | equivocal: verdict | no follow | does not follow | MATCH |
| 3 | equivocal: size | 1 element, `desired=T, capable=T, worthy=F` | exactly that | MATCH |
| 3 | one sense: proved from {d, bridgeW} | proved | `Rests on: D, BridgeW` | MATCH |
| 3 | `idle` unused | unused | `Not used: Idle` | MATCH |
| 3 | no postulate | none | `Postulates: none` | MATCH |
| 4 | no consistency witness up to 3 | NoModel(3) | `Undecided: no proof found, and no countermodel with at most 3 element(s)` (a model of the premises would be a countermodel of the free `god_exists`; none exists) | MATCH |
| 4 | claim proved from {barber} alone | proved | `Undecided` (`x5-failing/e4a-barber.cn`) | MISMATCH |
| 4 | kernel derives `barber ⊢ F`, so report says inconsistent, not just "no model" | inconsistent | no proof, so no report; `Undecided` carries no inconsistency warning | MISMATCH |
| 4 | `men`, `some` reported unused | unused | no report exists | MISMATCH |
| 4 | drop barber: countermodel at 1 element | 1 element, `god_exists=F` | 1 element, `god_exists=F` (`e4b`) | MATCH |
| 5 | no consistency witness | none | `WARNING: no model of the declared premises with at most 3 element(s)` | MATCH |
| 5 | `F` proved from all five, no postulate | proved | Proved, `Postulates: none` | MATCH |
| 5 | drop `base` | 1 element | 1 | MATCH |
| 5 | drop `end` | 1 element | 1 | MATCH |
| 5 | drop `t12` / `t23` / `t34` | 2 elements each | 2 / 2 / 2 (three items) | MATCH x3 |
| 5 | minimal inconsistent set = all five | all five | `Rests on` all five, each `needed`, `Minimal: yes, and unique` | MATCH |
| 5 | universal form with free `adj` is consistent | consistent | countermodel to `F` at 2 elements, `adj` empty (`e5b`) | MATCH |
| 6 | proved from {r1,r2,f1,f2,f3} | proved | `Rests on: R1, R2, F1, F2, F3` | MATCH |
| 6 | `f4` unused | unused | `Not used: F4` | MATCH |
| 6 | no postulate | none | `Postulates: none` | MATCH |
| 6 | `r2` needed, 1 element, `prevented(dana)=T` | as stated | needed; 1 element; `prevented := \x0. x0 = dom1_0`, `pc := F` | MATCH |
| 6 | `f3` needed likewise | as stated | needed; 1 element; `prevented` true, `pc` true | MATCH |
| 6 | `pc /\ ~qc` and claim `~becomes`: not provable | no follow | does not follow (`e6b`) | MATCH |
| 6 | that countermodel: 1 element, `becomes=T` | 1 element | 1 element, `becomes := x0 = dom1_0` | MATCH |
| 6 | presumption: unprovable without `~contrary_shown` | no follow | `refute NoBurdenStated` met | MATCH |
| 6 | presumption: provable with it | proved | `claim WithBurden` proved | MATCH |
| 6 | presumption: reported used | used | `Rests on: Presumption, Found, NotShown` | MATCH |
| 7 | A: no follow | no follow | does not follow | MATCH |
| 7 | A: 2 worlds | 2 | `countermodel with 2 element(s)` (`r(w0,w1)` only; same as `fatalism.rs`) | MATCH |
| 7 | B: proved; used {LinkB, Know} | as stated | `Rests on: LinkB, Know` | MATCH |
| 7 | B: `Truth` unused | unused | `Not used: Truth` | MATCH |
| 7 | B: by one `mp` | one mp | the CLI does not show the proof term | NOT-EXPRESSIBLE |
| 8 | claim does not follow | no follow | does not follow | MATCH |
| 8 | smallest countermodel 2 per sort | 2 | 2 (`ex` true on {(0,1),(1,0)}: isomorphic to the predicted model) | MATCH |
| 8 | size 1 impossible | impossible | search is smallest-first and found 2 | MATCH |
| 8 | converse proved from {conv}, no postulate | proved | `Undecided: no proof found, and no countermodel with at most 3 element(s)` (`x5-failing/e8b-...`) | MISMATCH |
| 8 | temporal reading gives same model | same model | the sort name is the only difference; Canon has no temporal semantics to test | NOT-EXPRESSIBLE |

### Tally

| | Count |
|---|---|
| Items | 54 |
| MATCH | 47 |
| MISMATCH | 4 |
| NOT-EXPRESSIBLE | 3 |
| Match rate MATCH / (MATCH + MISMATCH) | 47 / 51 = **92.2%** |
| NOT-EXPRESSIBLE share | 3 / 54 = 5.6% |

By field: verdicts 20/22 match (barber claim, converse); used/unused 13/14 (barber); needed/replaceable 12/12; consistency 4/5 (barber); countermodel size 17/17 (every predicted size matched exactly).

### Mismatches: who is wrong

All four mismatches have one cause. Entries 4 and 8 both have an **existential premise** (`? b. ...`, `? v. ...`). Canon's prover (`crates/logic/src/auto.rs`: ground instantiation of leading universals, no existential premises) never uses it, so it ends `Undecided`.

- The **prediction is logically right**: `? b. ! x. shaves b x = ~shaves x x ⊢ F` and `? v. ! x. ~ex x v ⊢ ! x. ? v. ~ex x v` are valid. It wrongly assumed Canon's prover can do existential elimination ("the kernel derives `barber ⊢ F`" is true of the kernel, not of what `canon check` searches).
- **Canon is incomplete here**, not unsound. Evidence the fix is small: with the existential replaced by a free constant (Skolemization), both arguments run and match the prediction.
  - `e4c-barber-skolem.cn`: `Proved. Rests on: Barber. Not used: Men, Some. Postulates: none. WARNING: no model of the declared premises with at most 3 element(s)`; `Barber: needed ... certified countermodel with 1 element(s)`. This is the predicted vacuity signature.
  - `e8c-contingent-beings-converse-skolem.cn`: `Proved. Rests on: Conv. Postulates: none.`
- The barber case also shows a report gap: when a claim is `Undecided` the CLI does not warn that the premises may be inconsistent, although it has just established "no model up to 3". Only a *proved* claim carries that warning.

### Timings (release, mean of 10, whole process)

| File | ms |
|---|---|
| e1a / e1b | 19.4 / 11.3 |
| e2 | 18.8 |
| e3a / e3b | 3.0 / 14.3 |
| e4b | 4.1 |
| e4c (Skolemized barber) | 558 |
| e4a (existential barber, Undecided) | 1126 (single run) |
| e5a | 41.2 |
| e5 drop-base / drop-end | 3.3 / 2.7 |
| e5 drop-t12 / t23 / t34 | 10.1 / 10.3 / 10.8 |
| e5b | 19.1 |
| e6a / e6b / e6c | 27.7 / 8.4 / 12.8 |
| e7a / e7b | 23.3 / 21.7 |
| e8a | 106.1 |
| e8c | 6 |
| e8b (Undecided) | 42 |

Every passing file is under 1 s. The two slowest are the barber ones: `e4c` spends 0.56 s on its report (the consistency search up to size 3 has no model, and `Barber` is re-searched in its necessity check), and `e4a` takes 1.1 s to give up. Everything else is under 110 ms.

## Verdict

**Supported.** Match rate 92.2% against the registered threshold of ≥ 80%, and 5.6% NOT-EXPRESSIBLE against the ≤ 25% limit. No countermodel size was off. The corpus predictions were hand-derived without running anything, and 47 of 51 observable items came out exactly.

What it changes: 21 corpus files (plus `entry.cn`) now run as regression tests (`canon check` exits 0 on each). The corpus claim "class A is auditable today" holds for 6 of 8 entries outright and for the other two (4, 8) only in Skolemized form.

## Ranked Canon gaps found

1. **Existential premises are unusable by the prover** (entries 4 and 8; barber and converse `Undecided`). Highest impact: existential premises are ordinary in philosophical arguments ("there is a barber", "some contingent being exists"). Fix candidate: Skolemize leading existential premises with fresh constants. The existential-elimination step is sound, and the report must list the Skolem constants so the premise still reads as the user wrote it.
2. **An `Undecided` verdict says nothing about inconsistent premises.** The barber ends "no countermodel with at most 3 element(s)", the exact signature of a vacuous proof, but the "may be inconsistent" warning is attached only to proved claims. Emit it for `Undecided` too.
3. **No way to state an undeclared assumption in `canon check`** (entry 2's test, called "the cleanest test of the feature ADR 0013 calls central"). Needs a file form for a hypothesis that is used but not declared, or a CLI flag, before the feature can be scored.
4. **Premises are positional and global**: every variant needs either extra premises appended after earlier claims or a new file (21 corpus files for 8 entries; entry 5 alone takes 7). A way to choose a premise subset per claim would shrink the corpus and make "drop one" audits first-class (the report's `needed` already does this internally).
5. **`! x y : 'g. body` multi-binders do not parse** (`expected ':'`); core notation needs `! x : 'g. ! y : 'g. body`. Minor, but it surprised a hand encoding.
6. **The report does not show the proof** (entry 7's "one `mp`"). The `Rests on` list is enough for the prediction fields above; this affects only proof-shape claims.
7. **Consistency is reported only for proved claims** (a `refute` prints just the countermodel, which already implies the premises are consistent, so this is cosmetic).
8. **Search cost with existential premises**: `e4a` takes 1.1 s to answer `Undecided`, above the 1 s practicality line.

## Follow-up (2026-12-03, main agent): gap 1 fixed

The prover now opens existential premises with fresh witnesses and discharges them with `choose` (`crates/logic/src/auto.rs`, test `existential_premises_are_eliminated_with_exact_hypotheses`). Re-running the two failing files:

| File | Before | After |
|---|---|---|
| e4a-barber.cn | Undecided (1.1 s) | Proved; report certifies "the declared premises are INCONSISTENT; the kernel derives F from Barber" and flags the claim as vacuous |
| e8b-contingent-beings-converse.cn | Undecided | Proved |

Both moved into `examples/corpus/`, so `docs/experiments/x5-failing/` is empty and was removed. Re-scored: 51/51 observable items match the predictions. The fix used existential elimination rather than Skolem constants, so the report names the premise as written.
