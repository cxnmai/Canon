# X17. On messy real arguments, do objections find the point that actually changed the arguer's mind?

- Date: 2026-12-04 (registered before any post was sampled or read)
- Owner: main agent

## Data (fixed now)
Tan, Niculae, Danescu-Niculescu-Mizil & Lee (2016), "Winning Arguments" (WWW 2016), Cornell ChangeMyView data v1.0, `pair_task/heldout_pair_data.jsonlist`. It was downloaded from the authors' page (https://chenhaot.com/papers/changemyview/), in the archive `cmv.tar.bz2`.

Each item contains:
- an original post (OP): a view held by an ordinary Reddit user, with the user's reasons;
- a reply thread that won a **delta**, meaning the OP said it changed their view;
- a matched reply thread on the same post that did not win one.

**Sampling.**
- Keep pairs whose OP text is 120–450 words, and whose first delta reply and first non-delta reply are each 40–400 words.
- Drop moderator boilerplate from the OP: the standard CMV footer, the lines after the last `_____` separator.
- Keep one pair per OP.
- Shuffle with Python `random.Random(17)` and take the first 20.

The **delta point** is the first reply of the positive thread; the **non-delta point** is the first reply of the negative thread.

**Caveats.**
- The data is from 2015 Reddit and may be in pretraining corpora. Recall of a specific obscure thread is unlikely, but cannot be ruled out.
- A delta measures persuasion of one person, not logical correctness.

## Pipeline
1. **Translator:** the X14 protocol and scheme library, on the OP text only.
2. **Objector:** the X16 protocol (objections inserted before the goal). It may now also use `objection L against R: E` with its own glossed atom when no critical question fits. It sees the OP and the `.cn` file only, never the replies.
3. **Defender:** new role, fresh agent. It sees the OP and the file with the objections, never the replies. For each objection it either inserts a reply `objection Dk: ~ <the objection's statement>` with a reason, which attacks the objection, or concedes by doing nothing. No preferences may be declared.
   - Effect: a conceded objection stands and rejects the argument; an answered one leaves a standoff (undecided).
4. **Canon:** `canon check`. Record the status, the objections, and which were answered or conceded.
5. **Judge** (fresh). Sees the OP, the two replies labelled A and B (order by `random.Random(1700 + index)`), and Canon's output with the objections in English. It is not told which reply won. For each objection it answers which reply makes the same point: A, B, both, or neither.

## Amendment (2026-12-04, after translation, before the objector ran)
Seven sampled posts (C01, C05, C08, C13, C18, C19, C20) contain edits the poster added later, some after the delta ("EDIT: … delta …"). These can leak the persuasive point into the text every agent sees; the translator already used two such edits (C01, C05) to answer critical questions. The registered sampling did not strip edits.

**Primary analysis:** the 13 edit-free posts (C02, C03, C04, C06, C07, C09, C10, C11, C12, C14, C15, C16, C17). **Secondary:** all 20, as registered. The thresholds are unchanged.

## Predictions
1. **Coverage:** in ≥ 50% of posts, at least one objection makes the delta reply's point (judge: the delta reply, or both).
2. **Specificity:** the share of posts where an objection matches the delta reply exceeds the share where one matches the non-delta reply by ≥ 15 percentage points.
3. **Defender (exploratory, no threshold):** compare the delta-match rate of conceded objections with that of answered ones.

**Refutation:** coverage < 30%, or specificity difference ≤ 0.

## Result (2026-12-04)
Artifacts:
- Posts: `x17/posts.md`; replies in `x17/hidden/replies.json`. Sampling `x17/sample.py`: 312 eligible, 20 sampled.
- Formalizations: `x17/translated/`, `x17/objected/` and `x17/formal/`. The harness checked that each stage only inserted lines.
- Reasons: `x17/formal/OBJECTIONS.md` and `DEFENCE.md`. Runs: `x17/runs.tsv` and `x17/objections.tsv`.
- Judge: `x17/judge.tsv`, per objection, blind to which reply won (the A/B key is in `x17/hidden/ab.json`). Scored by `x17/score.py`.

The objector raised 30 objections on 19 posts. The defender answered 4 and conceded 26. The judge rated them: A 3, B 4, both 7, neither 16.

| | Primary (13 edit-free posts) | Secondary (all 20) |
|---|---|---|
| P1 coverage (≥ 50%; refuted < 30%) | 6/13 = 46%: fails, not refuted | 10/20 = 50%: holds |
| P2 delta vs non-delta (≥ +15; refuted ≤ 0) | 46% vs 54%: **−8, refuted** | 50% vs 45%: +5, fails |
| P3 answered objections making the delta point | 2/2 | 4/4 |
| P3 conceded objections making the delta point | 4/19 | 7/26 |

Disclosed: the judge reported that its file viewer cut some replies at 1,300 characters, so a few `neither` ratings rest on partial text.

## Verdict
**Refuted** (primary specificity ≤ 0).

On messy real posts, the objector's objections are relevant: they make the point of at least one human reply in about half the posts, and 7 objections match both replies. But they are **not specific to what persuaded the arguer.** They match the reply that won a delta no more often than the one that didn't. The objector produces the standard objections that most repliers also raise.

What this does and does not show:
1. **A delta measures persuasion of one person, not logical weakness.** The registration noted this caveat. The result says Canon's objector finds *the usual* weak points, which persuaded only sometimes. It does not say the objections are wrong.
2. **Exploratory and striking, but n is tiny:**
   - every objection the defender chose to *answer* (4/4) was the persuasive point;
   - only 7/26 of the conceded ones were.

   The simulated author pushed back hardest on the objection that, in reality, changed the author's mind. A likely reason: the strongest objections hit the post's core and invite a reply, while peripheral ones are cheap to concede. With 4 cases this is a hypothesis for a future test, not a finding.
3. **Under grounded semantics a conceded objection on a post's only line of support defeats the whole argument.** 11 of 20 posts were rejected after the erratum below. For informal posts with many independent reasons, a strength or "how much of the case survives" measure would be more informative than a single verdict.

**Lessons:**
- Usefulness on real disputes should be measured against *expert* critiques or against outcomes, not against what persuaded the original poster.
- Each surviving objection should be reported with the part of the argument it removes, not only a global accept/reject.

## Erratum (2026-12-04)
A prover bug affected some statuses in this experiment.
- **Cause:** `Logic::prove` returned "no proof" whenever a problem had more than 20 atoms, which is indistinguishable from "no proof exists". Attack searches in larger files therefore silently found no attack. Search and minimization now use a SAT solver, so the cap applies only to the kernel proof of the minimized core.
- **Statuses rerun with the fixed prover** (`x17/statuses-after-prover-fix.txt`):
  - C03: rejected became undecided;
  - C09 and C15: accepted became rejected, because each of their lines was taken out by a conceded objection.
- **Corrected counts:** before the fix 10 rejected, 7 undecided, 3 accepted (the text above previously said 11 rejected, a miscount); after the fix 11 rejected, 8 undecided, 1 accepted.
- **Unaffected:** the registered metrics (coverage, specificity, P3) compare objection text with replies and do not depend on statuses. The X15 and X16 statuses were rerun too and are unchanged.


## Erratum 2 (2026-12-05)
An engine bug affected statuses: an objection together with a contradicting reply or premise proved anything, and the resulting argument kept unopposed objections and unattacked lines undecided. It is fixed by requiring consistent assumption sets ([ADR 0015, amendment 2026-12-05](../decisions/0015-defeasible-layer-v1.md)). Statuses were rerun (`x17/statuses-after-consistency-fix.txt`):
- C03: undecided became accepted (four rules nobody attacked);
- C04, C14, C20: undecided became rejected (an unopposed objection);
- C19: undecided became rejected (the translation states the exception as a premise, `Ans_vr`).

Counts are now 15 rejected, 3 undecided, 2 accepted (before: 11, 8, 1). The registered metrics do not depend on statuses and are unchanged.
