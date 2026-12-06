# Experiments

Research in this project includes testing hypotheses about the system we are building, not only reviewing literature. Each experiment is a file `XN-kebab-title.md` here, written in this order:

1. **Hypothesis**: one falsifiable claim about Canon (or a prototype of a planned part).
2. **Prediction**: written down *before* running, with a number or a yes/no outcome and the threshold that would refute it.
3. **Method**: the exact code (path in the repo) and command, the inputs, and the machine.
4. **Result**: what was observed, with raw numbers. Never edit the prediction afterwards.
5. **Verdict**: supported, refuted, or inconclusive, and what it changes in the ROADMAP or an ADR.

Rules:
- Refuted hypotheses are results. Record them as carefully as supported ones.
- Experiment code is untrusted and lives outside the kernel (`crates/lab`, `examples/`, or a prototype module). It must build and pass CI.
- Measurements state the build profile and the hardware.

| # | Hypothesis | Status |
|---|---|---|
| X1 | Brute-force finite countermodel search plus kernel certification stays practical (under 1 s) for short arguments | **refuted narrowly** (79/80 under 1 s, max 1.16 s; certification dominates; cap hit with 2 relations at size 3) |
| X2 | A small scope-enumerating grammar yields few readings (≤ 4) per corpus sentence and includes the readings the literature identifies | **supported** for ≤ 2 scope bearers (controls 13/13 single reading; 3 bearers give 6–8) |
| X3 | Ground instantiation + kernel tautology proving finds proofs for most short first-order corpus arguments within 1 s | **supported** (12/12, median 17.8 ms) |
| X4 | Intuitionistic-first proving removes spurious "needs classical logic" reports | **supported** (V1–V11 postulate-free, V12 classical; median 0.8 ms) |
| X5 | Canon's reports match the pre-registered predictions of the argument corpus (research 08) | **supported** (47/51 = 92%; after existential elimination 51/51) |
| X6 | A blind LLM translator plus Canon reproduces sourced diagnoses; misses cluster on interpretive traps | **partially supported** (4/8 at run time, 5/8 after a prover fix; 3 misses were silent interpretive choices) |
| X7 | SAT-backed model search finds what brute force missed and stays under 1 s | **supported** (12/12 missed countermodels found; 103/103 under 1 s; 0 cap hits in 213 cases) |
| X8 | Declaring readings recovers the interpretive misses of X6 | **supported** (A6, A7 recovered; A2's hidden premise surfaced; A3 flagged for a different ambiguity; 1 regression) |
| X9 | Verdict disagreement among independent blind translations signals fidelity failures | **refuted** (3 same-model translations agree everywhere, incl. 3 unanimous misses: correlated interpretive bias) |
| X10 | Canon generates the standard alternative readings itself and flags verdict changes | **supported** (A6, A7 recovered 6/6 where all X9 translators missed them; spurious 4/12, all converse-on-proved, now suppressed post hoc) |
| X11 | Certified bridge premises recover hidden assumptions | v1 **refuted** (3/9: ranking); X11b v2 **supported** on held-out files (6/9) |
| X12 | On 30 real arguments with published critiques, Canon's output points at the critic's weak point | **supported with qualifications** (gap categories 60% judge / 47% main hit-or-partial; controls quiet only 25%; readings fired 0/30; 80% of bridges are premise ⇒ conclusion) |
| X13 | A blind rater labels certified bridges granted/contested, so sound real arguments go quiet | **refuted** (bridges: controls quiet 25%, 37/40 contested); X13b (rate the whole step) **refuted** (33%): good real arguments are defeasible, so their deductive step is rightly contested |
| X14 | Defeasible formalization with sourced critical questions accepts good real arguments and catches bad ones | **refuted** (controls accepted 12/12, but gap hits 22%, 0 defeats: nobody answers the critical questions, so all are presumed favourable) |
| X15 | An explicit objector (answers critical questions as attackable objections) makes the defeasible layer discriminate | **supported with caveats** (sound 5/5 accepted, others 76% rejected/undecided; gap match 50–61%, outright 22–39%; likely recall bias on famous arguments; goal-order deviation disclosed) |
| X16 | The objector pipeline works on arguments that cannot be in training data (recall test for X15) | **supported** (24 new synthetic arguments: sound 8/8 accepted, flawed 14/16 down, planted weakness named 10/16 judge, 14/16 main; X15 not mainly recall; caveat: planted flaws, same model family) |
| X17 | On messy real posts (r/changemyview), objections find the point that actually changed the arguer's mind | **refuted** (specificity: delta 46% vs non-delta 54% on edit-free posts; objections are standard and relevant, not specific to persuasion; exploratory: the defender answered exactly the persuasive points, 4/4) |
| X18 | Full pipeline (scheme library v2 with derived statistical CQs, objector, defender, per-objection reports) on the 30 expert-critiqued arguments | **supported** (judge: gap 67% yes/partly, 33% yes; statistical items 3/4 yes, X15 1/4; sound 4/5, the miss a formalization failure; equivocation and ambiguity still 0/5) |
| X19 | Listing the words an argument needs to mean the same (same-meaning presumptions, Walton 2000 rule 5) helps an objector catch equivocation | **mechanical part supported, objection part refuted** (critic's term among pivots 9/10, strictly 5/10; median 4 pivots; objector with the list 4/10 = without it 4/10; matches came from the S9 definition questions in both arms) |
| X20 | An attackable equivocation objection, offered by the same-meaning checklist, lets an objector catch a shifting word | **refuted on the comparison** (arm A 6/10 = arm B 6/10 on term-shift items; form used on 2/20, no false alarms; strict recall 5/10; catches come from S9 definition questions in both arms) |
| X21 | Most automatic readings Canon flags on fresh real arguments are readings a careful reader could take (precision of X10's generators) | **underpowered** (0 flags on 40 fresh deductive translations: the generators stay silent on ordinary arguments; by-product: prover now handles quantifiers in a goal's antecedent) |
