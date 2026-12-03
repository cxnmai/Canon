# X14 scheme library

Copied from `docs/research/11-schemes-critical-questions.md`, sections 1, 2 and 3.1 (the verified sources). The critical questions (CQs) are the sources' wording, unchanged.

The premise ⇒ conclusion shapes of Sample, Causal, Policy and Generalizing are a minimal generic form written for this library, because those sources give question lists, not scheme statements. They say only "these reasons presumptively support this conclusion".

## S1. Position to Know (Walton, Reed & Macagno 2008, p. 309, via Lumer 2016)
- Premises: source *a* is in position to know about things in a subject domain containing *A*; *a* asserts that *A* is true (false).
- Conclusion: *A* is true (false).
- CQs:
  1. Is *a* in a position to know whether *A* is true (false)?
  2. Is *a* an honest, trustworthy, reliable source?
  3. Did *a* assert that *A* is true (false)?

## S2. Expert Opinion (WRM 2008, p. 310; Godden & Walton 2007, p. 280)
- Premises: source *E* is an expert in domain *D* containing *A*; *E* asserts that *A*.
- Conclusion: *A* is (may plausibly be) true.
- CQs:
  1. Expertise: How credible is *E* as an expert source?
  2. Field: Is *E* an expert in the field that *A* is in?
  3. Opinion: What did *E* assert that implies *A*?
  4. Trustworthiness: Is *E* personally reliable as a source?
  5. Consistency: Is *A* consistent with what other experts assert?
  6. Backup Evidence: Is *E*'s assertion based on evidence?

## S3. Analogy (Walton 2014/2015, quoting WRM 2008, p. 315)
- Premises: in case C2, *A* holds (or is the right conclusion); C1 is similar to C2.
- Conclusion: *A* holds in C1.
- CQs:
  1. Are there respects in which C1 and C2 are different that would tend to undermine the force of the similarity cited?
  2. Is *A* the right conclusion to be drawn in C1?
  3. Is there some other case C3 that is also similar to C1, but in which some conclusion other than *A* should be drawn?

## S4. Sample (Song et al. 2014, Table 1)
- Premises: a sample shows a pattern.
- Conclusion: the group the sample is drawn from has that pattern.
- CQs:
  1. Significance: Are the patterns we see in the sample clear-cut enough (and in the right direction) to support the desired inference?
  2. Representativeness: Is there any reason to think this sample might not be representative of the group about which we wish to make an inference?
  3. Stability: Is there any reason to think this pattern will be stable across all the circumstances about which we wish to make an inference?
  4. Sample Size: Is there any reason to think the sample may not be large enough and reliable enough to support the inference we wish to draw?
  5. Validity: Is the sample measured in a way that will give valid information on the population attributes about which we wish to make inferences?
  6. Alternatives: Are there external considerations that could invalidate the claims?

## S5. Causal (Song et al. 2014, Table 1; cause-to-effect and correlation-to-cause merged)
- Premises: X is associated with (or produces) Y.
- Conclusion: X causes Y (or Y will follow X).
- CQs:
  1. Causal Mechanism: Is there really a correlation? Is the correlation merely a coincidence (invalid causal relationship)? Are there alternative causal factors?
  2. Causal Efficacy: Is the causal mechanism strong enough to produce the desired effects?
  3. Causal Applicability: Does this causal mechanism apply?
  4. Intervening Factors: Are there intervening factors that could undermine the causal mechanism?

## S6. Policy (Song et al. 2014, Table 1)
- Premises: there is a problem; a plan addresses it and serves a goal.
- Conclusion: the plan should be adopted.
- CQs:
  1. Problem: Is this really a problem? Is the problem well-defined?
  2. Goal: How desirable is this goal? Are there specific conflicting goals we do not wish to sacrifice?
  3. Plan Implementation: Is it practically possible to carry out this plan?
  4. Plan Definition: Is the plan well defined?
  5. Side Effects: Are there negative side effects that should be taken into account if we carry out our plan?
  6. Alternative Plan: Are there better alternatives that could achieve the goal?

## S7. Generalizing (Hample & Dai, "Generalizing", ARSD questions)
- Premises: some cases have certain attributes.
- Conclusion: the group (or a general claim) has those attributes.
- CQs:
  1. Acceptability: Are the attributes really true about each case, or just poorly supported impressions? What is the evidence?
  2. Relevance: Do the cases really bear on the conclusion about the group? Are they typical?
  3. Sufficiency: Could the attributes be true and relevant yet the conclusion wrong? Does more need to be known? Do the attributes "add up" to the conclusion?
  4. Dialectical: Do these cases have other attributes, or counter-cases? Is the conclusion too strong or too weak?

## D. Deductive
Use when the excerpt argues by strict logic or definition and no scheme fits. Write the step as a `rule` with no `unless` lines.
