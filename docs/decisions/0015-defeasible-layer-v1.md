# 0015. Defeasible layer v1: flat ABA over kernel theorems, grounded semantics

- Status: Accepted
- Date: 2026-12-04

## Context
X13 and X13b showed that most good real arguments are defeasible. Snow's natural experiment is a strong inductive argument whose deductive step a careful reader rightly contests ("does not logically exclude other differences"). No filter over deductive bridges can tell it apart from Inhofe's snowball. The raters' reasons were critical questions in Walton's sense:
- are the groups otherwise comparable?
- is the sample representative?

ADR 0004 reserved a defeasible layer (L3) outside the kernel. Research 04 recommends:
- ASPIC+-style structure with strict inferences as kernel theorems;
- attacks computed, never stipulated;
- grounded semantics by default;
- reasoning over assumptions, not enumerated arguments (Lehtonen et al.);
- critical questions as exceptions (Carneades).

## Decision
1. **Encoding (flat ABA).** Every attackable item `a` gets a fresh boolean assumption atom `ok(a)`:
   - an ordinary **premise** or **objection** `P` becomes the strict gate `ok(a) ==> P`;
   - a defeasible **rule** `R: φ` (typically `!x. A x ==> C x`) becomes the strict gate `ok(R) ==> φ`;
   - an **exception** `unless R: E` becomes the strict, unattackable clause `E ==> ~ok(R)` (an undercutter);
   - **background** statements (ADR: X13) are axioms: strict and unattackable.

   Rebuttal and undermining need no extra clauses. In classical logic an argument for `~C c` from `A c` contraposes through the gate to `~ok(R)`, and one for `~P` to `~ok(P)`.
2. **Arguments are kernel theorems.** An argument for `φ` is a theorem `Γ ⊢ φ` where `Γ` is strict statements plus a set `S` of `ok` atoms, minimal with respect to `S`. An argument **attacks** another if it proves `~ok(a)` for some `a` in the other's `S`. Every argument and every attack edge is backed by a kernel theorem. Only the semantics computation is untrusted.
3. **Semantics: grounded.**
   - The engine builds the arguments for the claim, then the attackers of every assumption they use, recursively. The result is a small AF.
   - It labels the AF IN/OUT/UNDEC as a least fixpoint.
   - The claim is **accepted** if some argument for it is IN, **rejected** if every argument for it is OUT (or there is none), and **undecided** otherwise.
   - There are no preferences in v1, so a mutual rebuttal leaves both sides undecided, and the report says so.
4. **Standing exceptions.** For each rule used by an accepted argument, the report lists the rule's exceptions that are neither proved nor refuted by anything stated. They are presumed absent, and the report shows that presumption. This is the Carneades *exception* (the burden is on the objector).
5. **Surface (`canon check`):**
   - new statements `rule L: φ`, `unless L: E`, and `objection L: φ`;
   - goals `defend L: φ` (expects accepted; exit 1 otherwise) and `assess L: φ` (no expectation);
   - deductive goals (`claim`/`refute`/`question`) keep their meaning and **ignore** rules, exceptions and objections, so a deductive report never rests on defeasible material;
   - `defend`/`assess` use `background` as axioms and `premise`/`objection`/`rule` as attackable items;
   - v1 rejects readings (`[R]`) and `from` on defeasible goals.
6. **Untrusted, outside the kernel**, in a new crate `canon-argue`. Before assessing, the engine checks with a certified model that the background is consistent. If it is not, it refuses.

## Consequences
- Canon can state and check "presumably C because A, unless E", with every inference step and attack certified by the kernel.
- Snow versus Inhofe becomes representable as a scheme whose critical questions are answered (Snow) or open and defeated (Inhofe), not as a rater's verdict.
- Known v1 limits:
  - applicability is per rule, not per instance (an exception defeats every instance of a universal rule);
  - there are no preferences or priorities;
  - argument search is complete only relative to the prover and a call budget;
  - the grounded labelling is not separately certified (research 04 §12: a checker can come later).
- A scheme library with sourced critical questions (Walton, Reed & Macagno 2008) is the next step, and its test (X14) must use critical-question lists taken from the literature, not tuned on X12.

## Amendment (2026-12-04, X16)
- **Undercutting objections.** `objection L against R: E` adds `L` as an attackable objection with statement `E`, and `E` as an exception to `R`. Since `E` is gated by `ok(L)`, the undercut stands or falls with the objection: the ASPIC+ undercutter as an attackable argument. X16 showed that objectors need vocabulary beyond the translator's critical-question slots. This sugar needs no engine change.
- **Argument search** passes only the exception clauses that can matter (none for claims; the attacked rule's own for attacks). Passing all of them exceeded `Logic::prove`'s atom cap (X16/U10).
- **Preferences (ABA+, Čyras & Toni, KR 2016).**
  - `prefer A over B` declares item `A` strictly stronger than `B` (transitive closure; cycles and unknown labels are errors).
  - An attack from argument X on item b is reversed (the argument containing b attacks X) iff some assumption in X's minimal set is strictly weaker than b.
  - No other preference rule is used: an engine draft added one, and it was reverted because it is not part of ABA+.
  - Facts that should not be attackable belong in `background`; attackable facts with no ranking correctly stay undecided.


## Amendment (2026-12-04): arguments need consistent assumptions
**Change:** an argument's assumption set (its items, plus the background) must be consistent. Sets that prove falsity are dropped after the hitting-set search, like the contraposed-undercutter sets above. This is the support condition of Besnard and Hunter's deductive argumentation and of the classical-logic instantiation of ASPIC+ (Modgil and Prakken 2013, "A general account of argumentation with preferences", *Artificial Intelligence* 195, §6).

**Why:** observed while formalizing a debate file (topicality, `T Framework.docx`). An objection and its reply (`O: e`, `D: ~ e`), or an objection that denies a premise, prove anything together. Plain ABA over classical logic counts that as an argument attacking every item. Under grounded semantics the stand-off left that argument undecided, which made *every* other item undecided too:
- an unopposed objection could not defeat its rule;
- an unattacked second line of support could not be accepted;
- a premise answering a critical question was not credited.

**Completeness:** every consistent minimal argument is still found. Any subset of a consistent set is consistent, so each such argument is a minimal support that the Reiter tree enumerates.

**Effect on recorded results:** 6 of 80 stored verdicts changed, each a correction of the pattern above.
- X18 R15: undecided became rejected.
- X17: C03 undecided became accepted; C04, C14, C19 and C20 undecided became rejected.
- No scored metric changed. X17 scores objection text only. R15 is a false-premise item, and P4 counts rejected and undecided alike. X15 and X16 are unchanged.

**Also:** standing and answered exceptions are now reported for undecided claim arguments, not only accepted ones, so `canon questions` lists the open questions of an undecided argument. An exception that a live (IN or UNDEC) argument establishes is contested, not open, and is not listed as standing.

## Amendment (2026-12-05): equivocation objections
**Change:** `equivocation O: word in A and B` is an objection that `word` means one thing in statement `A` and another in `B`. It is a source-level transformation into existing ABA items, so the engine is unchanged.
- `word` in `B` becomes its own symbol, `word_in_B`.
- A rule `Same(word)`, `! xs. word_in_B xs = word xs`, links the two senses.
- An exception `Same(word)#1` and the objection `O` both state `shift_word`, glossed "*word* means one thing in A and another in B".

Deductive goals are unaffected. The author replies with `objection D: ~ shift_word` and preferences settle the clash as usual.

**Why:** in X19 an objector shown the same-meaning questions had no line they could write to raise one (the suggested fix, renaming and rewriting, is not an insertion). The same-meaning checklist now offers the `equivocation` line. **Limit (v1):** one equivocation per word, between two named statements. A shift between a premise and the claim is not expressible yet.
