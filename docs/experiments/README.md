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
