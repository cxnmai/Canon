# X21. Precision of automatic readings on fresh arguments

- Date: 2026-12-05 (registered before any X21 translation or run)
- Owner: main agent
- Data: the 40 excerpts of X19 and X20 (`x19/excerpts.md`, `x20/excerpts.md`). These are real published arguments that X10's generators and its post-hoc converse filter never saw.

## Background
X10 found that Canon's automatic readings recover closed-world and scope diagnoses that blind translators miss. It then dropped converse readings on proved claims, a filter chosen *after* seeing the data, and noted: "A fresh test set is needed to estimate precision." Every flag a reader has to check costs attention, so precision decides whether `AUTO-READINGS` earns its place in the default report.

## Hypothesis
On fresh deductive formalizations of real arguments, most readings Canon flags (variants of one premise that change a certified verdict) are readings a careful reader could take the source sentence to have.

## Method (fixed now)
- **Translator** (fresh agent; sees the excerpts only): formalizes each of the 40 excerpts **deductively**, following `x21/PROTOCOL-translator.md`:
  - premises are the reasons the text gives;
  - the goal is `question Conclusion: …` (no rules, objections or `background`);
  - one file per item, `x21/formal/{X19,X20}-Q##.cn`.
- **Canon** runs `canon check` on each file, unchanged. Every `AUTO-READINGS` entry is one flag.
- **Decoys:** for each flagged premise, the harness also builds one wrong reading. If the premise is a quantified or plain conditional, the decoy negates its consequent; otherwise it negates the whole premise. Its English comes from Canon's verbalizer, as for real flags.
- **Judge** (fresh agent; blind to which items are flags and which are decoys; shuffled with seed 21): for each item it gets the excerpt, the premise as the translator wrote it (English), and one alternative reading (English). It answers `yes` if a careful reader could reasonably take the source sentence to mean the alternative, or the text leaves the difference open; otherwise `no`.
- **Scoring:** `x21/harness.py score`.

## Predictions
1. **Precision:** judge `yes` on **≥ 60%** of flags. Refuted if < 40%.
2. **Judge validity:** judge `yes` on ≤ 20% of decoys. If it is above 20%, P1 is reported as uninterpretable, not as supported or refuted.
3. **Burden:** at most **half** the files (≤ 20/40) carry any flag; the median number of flags per flagged file is ≤ 2.
4. **By generator (exploratory):** precision of two-way, converse (on refuted claims), scope and quantifier-order flags, reported separately.

## Caveats known in advance
- The same model family plays every role.
- The excerpts were chosen for defeasible arguments (and term shifts), not for conditional or scope structure, so few flags may occur. If fewer than 10 flags occur in total, the precision estimate is reported as underpowered.
