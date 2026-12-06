# X19. Same-meaning presumptions: does a mechanical check catch equivocation?

- Date: 2026-12-04 (registered before any X19 data was collected or code written)
- Owner: main agent
- Data: 20 **fresh** real arguments (`x19/arguments.md`), none from X12–X18 or the corpus:
  - 10 term-shift items, where a published critic by a different author diagnoses a word or phrase shifting meaning between the places the argument uses it;
  - 10 controls, where the published critique is of another kind (false premise, gap, causal, statistical).
  - Collected by a separate agent that does not formalize or object.

## Background
X18 caught 0 of its 5 equivocation and ambiguity items: no critical question targets a shifting term, and the objector raised none. Walton (2000) states the presumption that a repeated term means the same thing (Rule 5, p. 268), and diagnoses equivocation as the case where each premise is plausible only under a different sense (pp. 264–265).

## Hypothesis
Canon can find mechanically where an argument depends on that presumption. A **pivot term** is a symbol such that renaming it in one premise (or in the claim), and nowhere else, stops the claim from following. Listing pivot terms as questions ("is there one sense of T in which every premise using it is true?") gives an objector what X18 lacked.

## Method (fixed now)
- **Code:** `canon check` reports the pivot terms of every proved claim and of every line of support of a defeasible goal that is not rejected. `canon questions` lists them. Scheme library v3 (`x19/schemes.md`) adds S9 (verbal classification) and E (same meaning).
- **Translator** (fresh agent; sees excerpts only, not critiques): formalizes each item with scheme library v3, as in the X18 protocol. Like any reader under Walton's Rule 5, it uses one symbol for one word unless the text itself distinguishes senses. That instruction is given explicitly and disclosed here.
- **Objectors** (two fresh agents; see the excerpts and formalizations, not the critiques):
  - **A** also gets Canon's output including the same-meaning questions.
  - **B** gets Canon's output with the same-meaning section removed.
  - Each inserts objections as in X18. B's syntax is checked by the harness, not by running Canon.
- **Judge** (fresh agent; blind to the arm and the category): for each item and arm, given the critic's diagnosis and the objections in English, it answers `yes` / `partly` / `no`: does some objection state the critic's point? It also answers whether the term the critic says shifts is among Canon's listed pivot terms. I score P1 myself first, then compare.

## Predictions
1. **Mechanical recall:** on the 10 term-shift items, the critic's shifting term is among Canon's pivot terms in **≥ 7/10**. Refuted if ≤ 4/10. A translation that does not prove the claim at all counts as a miss.
2. **Burden:** the median number of pivot terms per argument over all 20 items is **≤ 4**. Refuted if > 7.
3. **Objection stage, arm A:** on the term-shift items, judge `yes`/`partly` **≥ 5/10** and `yes` ≥ 3/10. Refuted if `yes`/`partly` ≤ 2/10.
4. **The check is what helps:** arm A's `yes`/`partly` count on term-shift items exceeds arm B's by **≥ 2**. Refuted if A ≤ B.
5. **Exploratory:** on controls, how often each arm raises a same-meaning objection, and the judge's match on the control critic's point in each arm. A cost of the check would show as arm A losing matches on controls.

### Scoring clarification (2026-12-04, before any data was collected or any item formalized)
Translators often write a whole clause as one sentence symbol, so the critic's word can sit inside a listed pivot rather than be one (in X18 R03, "ban" is inside the atom "section 441b is a ban on corporate speech"). For P1, a hit is a listed pivot whose word or phrase (its gloss, or its name if it has none) contains the critic's term. P2 counts pivots as listed, whatever their size.

## Caveats known in advance
- The same model family plays every role.
- 10 items per group: one item is 10 points.
- Selection: the collector chooses term-shift items whose critic names the term, which makes the target unambiguous but may favour single-word shifts over structural ambiguity (X18 R26, a pronoun's referent, is the kind expected to be missed).

## Data collection (2026-12-05, before translation)
- `x19/arguments.md`: 20 items collected by a separate agent, Q numbers shuffled with seed 19042. There are 10 term-shift items (terms: tax, consciousness, representatives, capital, established by the State, public use, personal, theory, selfish, human) and 10 controls (statistical 3, false premise 2, gap 2, alternative 2, causal 1).
- **Deviation:** the collector's `excerpts.md` titles quoted the disputed word, and some source lines named the critique (Block 1995, a retraction, FactCheck.org, Kitzmiller). I rewrote `excerpts.md` with neutral titles and author-and-work-only sources before any translation. The excerpts themselves are unchanged.
- **Collector's caveats:**
  - Q05, Q18 and Q20 are looser fits for term-shift. Q05's critique is an abstract naming "the confusion of … capital and wealth", Q18 is Midgley on personifying genes, and Q20 is Warren on the "traditional argument".
  - Q01, Q17 and Q19 are speakers quoted on fact-check pages.
