# 11. Argumentation schemes and critical questions: sourced lists

Date: 2026-12-04. Produced by a read-only scout subagent for the scheme library (ADR 0015) and experiment X14, and saved verbatim below.
Only sections 1 and 3.1 were verified against opened sources. Section 2 is attributed to Song et al. (2014) and is *not* Walton's wording. Section 4 is unverified and must not be cited as Walton's.

---

# Report: Critical-Question Lists for Canon's Scheme Library

## Summary

- **Primary-verified CQ text is available for only three schemes** (Position to Know, Expert Opinion, Analogy). Each is quoted verbatim from the Walton, Reed & Macagno (2008) compendium through a secondary source I opened.
- **Two more verified CQ sets exist for Sample (argument from a sample) and Causal/Policy**, from Song et al. (2014). These are *adapted* category lists from an annotation study, not Walton's own CQs; Walton's original CQ text for those schemes remains unverified.
- **The WRM (2008) compendium (pp. 309–346) is not in any open-access text I could reach.** Its CQ text for the remaining schemes (sign, cause-to-effect, correlation-to-cause, popular opinion, consequences, practical reasoning, ignorance, abduction, example, verbal classification, witness testimony) is therefore **UNVERIFIED**. The Deliberus lists are the only available CQ text for those schemes, and they are secondary-only.
- **Statistical-reasoning CQs:** Hample & Dai's "Generalizing" chapter gives ARSD-style evaluation questions for generalization-establishing arguments (surveys, experiments), which I verified. Its wording is not Walton's and is not a formal scheme CQ list.

---

## 1. Verified CQ entries (primary-quoted)

### 1.1 Position to Know
- **Premises:** Major — source *a* is in position to know about things in subject domain *S* containing *A*. Minor — *a* asserts that *A* is true (false).
- **Conclusion:** *A* is true (false).
- **CQs** (verbatim, via Lumer):
  1. Is *a* in a position to know whether *A* is true (false)?
  2. Is *a* an honest, trustworthy, reliable source?
  3. Did *a* assert that *A* is true (false)?
- **Sources:**
  - WRM (2008), p. 309, as quoted by Lumer (2016), OSSA 11, p. 5. http://www.lumer.info/wp-content/uploads/2012/04/A111.2_Lumer_Walton%E2%80%99sArgumentationSchemes_Print.pdf
  - Walton 1996, p. 61 (scheme name and page, per TOC). https://www.reasoninglab.com/patterns-of-argument/argumentation-schemes/waltons-argumentation-schemes/
  - Walton, Reed & Macagno 2016 (A Classification System), pp. 3, 5 quote the scheme premises from WRM p. 309. https://uwindsor.scholaris.ca/server/api/core/bitstreams/50ec3b99-2a04-4dbc-bbe7-05c5eaa9e9a2/content

### 1.2 Expert Opinion
- **Premises:** Major — source *E* is an expert in domain *D* containing *A*. Minor — *E* asserts that *A*.
- **Conclusion:** *A* is (may plausibly be) true.
- **CQs** (verbatim, Godden & Walton 2007 p. 12, journal p. 280):
  1. Expertise — How credible is *E* as an expert source?
  2. Field — Is *E* an expert in the field that *A* is in?
  3. Opinion — What did *E* assert that implies *A*?
  4. Trustworthiness — Is *E* personally reliable as a source?
  5. Consistency — Is *A* consistent with what other experts assert?
  6. Backup Evidence — Is *E*'s assertion based on evidence?
- **Sources:**
  - WRM (2008), p. 310, as quoted by Lumer (2016) p. 6 (same URL as above); Lumer also flags a typo (*s* for *e*) in CQ4 of the original.
  - Godden, D. & Walton, D. (2007), *Informal Logic* 27(3):267–292, PDF p. 12 / journal p. 280. https://informallogic.ca/index.php/informal_logic/article/download/485/453 · DOI https://doi.org/10.22329/il.v27i3.485

### 1.3 Analogy (argument from analogy)
- **Premises:** Base premise (C1 has property *P*/conclusion *A* in *C2*); derived similarity premise (C1 is similar to C2); conclusion (*A* in C1).
- **CQs** (verbatim, Walton 2014/2015 analogy paper, quoting WRM 2008 p. 315):
  1. Are there respects in which C1 and C2 are different that would tend to undermine the force of the similarity cited?
  2. Is *A* the right conclusion to be drawn in C1?
  3. Is there some other case C3 that is also similar to C1, but in which some conclusion other than *A* should be drawn?
- **Source:** Walton (2014/2015) analogy paper, PDF pp. 1–2. https://uwindsor.scholaris.ca/server/api/core/bitstreams/4aba3121-37eb-43ae-9d25-e1e024c77ec2/content

---

## 2. Partially verified: Song et al. (2014) annotation-based scheme categories

These are not Walton's CQs. They are study-adapted categories derived from Walton's schemes, quoted verbatim from Table 1 of the paper. The paper explicitly says Walton's causal schemes were merged and revised.

**Policy scheme** (problem, plan, goal) — CQ categories and general questions:
- Problem: Is this really a problem? Is the problem well-defined?
- Goal: How desirable is this goal? Are there specific conflicting goals we do not wish to sacrifice?
- Plan Implementation: Is it practically possible to carry out this plan?
- Plan Definition: Is the plan well defined?
- Side Effects: Are there negative side effects that should be taken into account if we carry out our plan?
- Alternative Plan: Are there better alternatives that could achieve the goal?

**Causal scheme** (merged cause-to-effect and correlation-to-cause):
- Causal Mechanism: Is there really a correlation? Is the correlation merely a coincidence (invalid causal relationship)? Are there alternative causal factors?
- Causal Efficacy: Is the causal mechanism strong enough to produce the desired effects?
- Causal Applicability: Does this causal mechanism apply?
- Intervening Factors: Are there intervening factors that could undermine the causal mechanism?

**Sample scheme** (argument from a sample):
- Significance: Are the patterns we see in the sample clear-cut enough (and in the right direction) to support the desired inference?
- Representativeness: Is there any reason to think this sample might not be representative of the group about which we wish to make an inference?
- Stability: Is there any reason to think this pattern will be stable across all the circumstances about which we wish to make an inference?
- Sample Size: Is there any reason to think the sample may not be large enough and reliable enough to support the inference we wish to draw?
- Validity: Is the sample measured in a way that will give valid information on the population attributes about which we wish to make inferences?
- Alternatives: Are there external considerations that could invalidate the claims?

- **Source:** Song, Heilman, Beigman Klebanov & Deane (2014), "Applying Argumentation Schemes for Essay Scoring," *Proc. First Workshop on Argumentation Mining*, ACL, pp. 69–78, Table 1 (p. 4). https://aclanthology.org/W14-2110.pdf

Walton's original sample-scheme CQs are not opened here; the Sample list above is the study's version. Use only with that attribution.

---

## 3. Statistical-reasoning CQ-style lists

### 3.1 Generalization-establishing arguments (Hample & Dai, verified)
Source: Dale Hample & Yiwen Dai, "Generalizing," *Studies in Critical Thinking*, §2–§3. https://ecampusontario.pressbooks.pub/criticalthinking1234/chapter/__unknown__-35/

This gives the ARSD (Acceptability, Relevance, Sufficiency, Dialectical) questions for generalization arguments, and is the closest verified source for **hasty generalization**:
- **Acceptability:** Are the attributes really true about each case, or just poorly supported impressions? What is the evidence?
- **Relevance:** Do the cases really bear on the conclusion about the group? Are they typical?
- **Sufficiency:** Could the attributes be true and relevant yet the conclusion wrong? Does more need to be known? Do the attributes "add up" to the conclusion?
- **Dialectical tier:** Do these cases have other attributes, or counter-cases? Is the conclusion too strong or too weak?

Relevant sampling items verified in §3 of the same chapter: random sampling is the basis for a known margin of error; convenience samples (mall poll, self-selected web polls) make an inference unjustified; sample-size table for margin of error (95%/99% confidence).

Also verified in §4: experimental internal-validity threats (history, maturation, testing, instrumentation, regression, selection, mortality, selection–maturation interaction) and external-validity threats (reactive testing, interaction of manipulation and selection, reactive experimental setting, multiple-treatment interference).

### 3.2 Items not verified
- **Base-rate / transposed conditional:** no CQ list found. Not reported here as sourced.
- **Independence assumptions:** no CQ list found. Not reported here as sourced.
- **Walton's own hasty-generalization CQs:** not verified. The Walton, *Informal Logic: A Pragmatic Approach* 2nd ed. preview is available at https://api.pageplace.de/preview/DT0400.9780511406102_A23678088/preview-9780511406102_A23678088.pdf but was not opened; it is the likely source to check next.

---

## 4. Unverified (secondary-only) CQ lists

The Deliberus research note (https://deliberus.com/docs/research/walton-argument-schemes.md) lists CQs for sign, cause-to-effect, consequences (positive/negative), popular opinion, practical reasoning, commitment, circumstantial ad hominem, slippery slope, waste, ignorance, and abduction. It gives **no page numbers and no primary citations** for these sets. Treat them as **UNVERIFIED** and do not present them as Walton's wording until checked against WRM (2008) Chapter 9, pp. 309–346.

Similarly unverified: Walton & Macagno (2016), which gives the scheme set and classification and may contain CQs. Its CQ text was not reached in the pages read.

---

## 5. Pages and sources to check next (unverified)

| Item | Where | Status |
|---|---|---|
| WRM (2008) Ch. 9 compendium CQs (sign, cause-to-effect, popular opinion, consequences, practical reasoning, ignorance, abduction, example, verbal classification, witness testimony) | Cambridge book, pp. 309–346 | Not accessible; the pageplace preview truncates before it |
| Walton, *Informal Logic: A Pragmatic Approach* 2nd ed. | https://api.pageplace.de/preview/DT0400.9780511406102_A23678088/preview-9780511406102_A23678088.pdf | Not opened |
| Argumentation Schemes (CUP) TOC | https://assets.cambridge.org/97805217/23749/toc/9780521723749_toc.pdf | Not opened |
| Walton & Macagno (2016) full CQ detail | https://uwindsor.scholaris.ca/server/api/core/bitstreams/50ec3b99-2a04-4dbc-bbe7-05c5eaa9e9a2/content (from ~line 190) | Partially read; §§5–9 not reached |
| Jumping to a Conclusion: Fallacies and Standards of Proof (Informal Logic 29(2)) | https://doi.org/10.22329/il.v29i2.1227 | Not opened; candidate for hasty-generalization CQs |

---

## 6. Notes on limits

- No file was written, and no build, test, or git command was run. The repo is unchanged.
- Verification status: sections 1 and 3.1 are verified against the opened source text. Sections 2 and 4 are attributed to the named secondary source and should not be cited as Walton's wording without that attribution.
