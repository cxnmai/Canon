# X19 translator notes

All 20 files check with exit 0, no `TRANSLATION:` line. No file uses a `background` line (none was needed).

## Scheme per item

| Q | Scheme | Reason |
|---|---|---|
| Q01 | S4 | Two samples of 2016 contests (referendums, Senate races) are used to say something about the whole of gun-safety politics. One rule per sample. |
| Q02 | S9 | The question is whether the payment counts as a "tax" for the Anti-Injunction Act; the Court answers by the label. "Tax" in the Act and the taxing-power question are different senses in the text, so only the first is formalized. |
| Q03 | S5 | Behaviour with consciousness is flexible, without it routine; so consciousness produces the flexibility. |
| Q04 | S9 | "Representative" is classified as the winner of a popular election; an elected judge is one. |
| Q05 | D | Given the definitions of r and g, r > g implies wealth outgrows output. |
| Q06 | S9 | The baker's trade is classed as not "unhealthy", the class whose hours the police power reaches. |
| Q07 | D | A reductio from the Act's own text, then ambiguity from the two possible readings. |
| Q08 | S4 | A sample of OECD fiscal adjustment episodes (plus regression) to adjustments in general. |
| Q09 | S7 | From the course of decisions (state courts, this Court's cases) to a general definition of "public use". Two lines, two rules. |
| Q10 | S5 | Three independent lines of association (timing, state rates, cohorts) to a causal claim. |
| Q11 | S9 | A corporation is a "person" by FOIA's definition; "personal" refers back to "person". |
| Q12 | S9 | Darwin's Theory is classified as a "theory"; what follows for theories (not a fact, still tested). |
| Q13 | S6 | War, feared invasion, urgency: the exclusion plan serves security. A second rule on the authority of the military leaders uses S1 (secondary). |
| Q14 | S9 | The main step is from separability by God to distinctness (a definition applied). The other steps are D. |
| Q15 | S5 | Arsenate found in macromolecules that normally contain phosphate is read as arsenic substituting for phosphorus. |
| Q16 | S6 | Problem: reason cannot decide; plan: wager that God is; goal: an infinitely happy life. |
| Q17 | S5 | Crossing state lines produces competition, and competition brings premiums down. Two chained S5 rules. |
| Q18 | S3 | Genes are likened to successful Chicago gangsters ("Like successful Chicago gangsters"). |
| Q19 | S8 | Increases of 0.04 and 0.01 degrees reported against a margin of error of 0.1 degree. |
| Q20 | S9 | A being conceived by human parents, or with a human genetic code, is human; the fetus is such a being. Two lines, two rules. |

## Background lines

None. Every question the excerpts do not answer was left open.

## Choices worth knowing

- Q01: the excerpt's parenthetical "two Democrats and one Republican" bears on representativeness, but it does not state the answer, so `sen_rep` is left open.
- Q02: the second claim (the label does not decide the taxing-power question) is given no reason in the excerpt; it was not formalized.
- Q03: the closing evolutionary-advantage sentence is cut off in the excerpt and was not formalized.
- Q04: premises Substitution, ExecutiveOfficers and Candidate state the Court's other remarks. Canon notes they are idle: the rule's antecedent is the classification only.
- Q05: DefinitionOfR and DefinitionOfG ("wealth grows at r", "output grows at g") are the definitions of r and g in the excerpt, stated as premises so the deduction is valid. "Capital" and "wealth" are stipulated synonyms in the text, so one symbol (wealth) is used.
- Q06: premise AbsurdConsequence (the Court's reductio) is idle: it is the Court's answer to the "rule" question, but it states a conditional, not that the question is answered; it was not turned into `~ bk_rule`.
- Q07: "the State that established the Exchange" and "an Exchange established by the State under [42 U.S.C. §18031]" are treated as the same phrase, as the text does.
- Q11, Q12, Q20: premises are written in core notation or English as the parser required.
- Q13: the Court's denial of racial hostility is not a separate claim; `justified` glosses it.
- Q14: the rules other than Distinctness are D (no unless lines).
- Q15: SixElements is idle (background of the paper, not a reason for the conclusion).
- Q18: the text does not say that gangsters are ruthless, so the analogy's source-case premise is not stated.
- Q19: the "below doom-and-gloom predictions" remark is not formalized; the Touted premise is idle.
- Q20: premises Conceived and Code apply the general criteria to the fetus; the excerpt implies the instance without stating it.

## Edits after a file's first run

- Q02: removed unused property `tax_power`; added premise AnyTax to the rule's antecedent; replaced generic S9 question glosses with ones fitted to a negative classification. (Also fixed a duplicated-declaration error from my own script.)
- Q06: added premise Physicians (`not_remedy`) to the rule's antecedent.
- Q11: premise Defined rewritten in core notation (parse error); the individual's gloss changed to "AT&T" and the header comment updated (parse error with "a corporation").
- Q12: premise IsTheory rewritten in core notation (parse error); the NotFact class-question gloss made distinct from StillTested's (duplicate gloss error).
- Q14: renamed rule Conclusion to FinalStep.
- Q20: premises changed from core to English; parentheses removed from property glosses (parse errors).
