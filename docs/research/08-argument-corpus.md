# 08. A corpus of short arguments with sourced diagnoses and testable Canon predictions

Date: 2026-12-03. Scope: ADR 0013 track C. Twelve arguments, 3–8 premises each, from philosophy, law, science, and everyday reasoning. Each has a sourced argument, a sourced diagnosis, resource tags, a formalization sketch in Canon core notation, and an **expected Canon output** written as a prediction, so an experiment can score Canon against it.

## 0. Method and honesty notes

- Every source URL below was opened in this session. Where I read only part of a source (abstract, one section, or text converted from a PDF), the entry says so. Primary texts I did **not** open (Duhem 1914, Mill 1863, Moore 1903, Gödel's manuscript, Chisholm 1963, Eddy 1982, Sobel 1987) are cited only through the secondary source that quotes them.
- "Diagnosis" means what the cited source says. "Predicted Canon output" is my hand derivation from the audit code (`crates/audit/src/lib.rs`) and the README. **None of it was run** (no cargo). Treat every prediction as a hypothesis the experiment should confirm or refute.
- Audit facts used for the predictions (read from `crates/audit/src/lib.rs`):
  - Sorts are type variables. Every sort gets the *same* domain size `dom1, dom2, …`, searched smallest first.
  - A formula with no sort is checked with size 0 ("0 element(s)").
  - Parameters are individuals, `bool`, or predicates/relations over sorts and `bool`. Functions *into* a sort, and parameters whose argument type is itself a function, are unsupported.
  - Quantifiers range over enumerated domains and `bool` only.
  - Search is capped at 2^22 assignments per size. "No model" means bounded evidence only.
- The elements added by me (idle controls, helper premises) are tagged **[ours]**. Idle controls exist so that "unused premise" and "needed premise" reporting has something to find.
- **Omitted for lack of a sourced diagnosis I could open:** a precedent-style syllogism (Riggs v. Palmer or Donoghue v. Stevenson type), Frankfurt cases, the preface and lottery paradoxes, Hart's "no vehicles in the park". I checked the SEP legal pages I could fetch and found no usable text. These are not claimed.

### Readiness classes

| Class | Meaning |
|---|---|
| **A** | Auditable today: sorts + predicates/relations + `bool`, finite models, hand-encoded worlds. |
| **B** | Diagnosis reproducible today only through a hand encoding that has a fidelity caveat; the faithful fix needs a planned layer. |
| **C** | Needs a planned layer (higher-order quantification over properties, arithmetic/cardinality). Today Canon should refuse loudly. |

## 1. Summary table (ordered by readiness)

| # | Argument | Field | Defect (per source) | Resources | Class | Predicted Canon verdict |
|---|---|---|---|---|---|---|
| 1 | Duhem–Quine modus tollens (Uranus/Neptune) | science | claim `~H` invalid; `~(H /\ auxiliaries)` valid | prop | A | 0-element countermodel for `~H`; `~(H/\A1/\A2)` proved; with declared auxiliaries `~H` proved, 4/4 premises needed |
| 2 | Enthymeme: "illegal entrant, so no POW status" | policy/law | hidden premise | FO | A | 1-element countermodel without the bridge; valid with it; bridge reported undeclared |
| 3 | Mill's "desirable" proof | philosophy | equivocation | FO | A | 1-element countermodel under the equivocal reading; valid only under the reading whose bridge premise is contested |
| 4 | Barber premise "proves" anything | logic | inconsistent premises, vacuous proof | FO, bool `=` | A | no model up to 3; claim proved from the barber premise alone; consistency fails |
| 5 | Conditional sorites (4-step) | philosophy | valid, unsound; inconsistent premises | FO (prop-like) | A | no model any size; minimal inconsistent set = all 5; drop-one models at 1 or 2 elements |
| 6 | Statute with exception (BNA s.11 shape) | law | exception as negation-as-failure / closed-world assumption | FO, defeasible (planned) | A | proved; idle fact unused; closed-world half of the exception premise load-bearing |
| 7 | Theological fatalism (two scope readings) | philosophy | scope; transfer of necessity | modal (hand), temporal flavour | A (already C1) | reading A: 2-world countermodel; reading B: valid by MP, `Truth` unused |
| 8 | Contingent-beings quantifier shift (Clarke/Aquinas) | philosophy | `∀∃ ⊢ ∃∀` scope fallacy | modal (hand), FO | A | 2-element countermodel (2 beings × 2 worlds); converse direction proved |
| 9 | Chisholm's contrary-to-duty set in SDL | philosophy/deontic | SDL symbolization loses consistency or independence | modal-deontic | B | inconsistent with seriality, consistent without it (1 world); the other two paths consistent but dependent |
| 10 | Consequence argument, Rule β | philosophy | β invalid (entails agglomeration) | modal-like, non-normal operator | B | countermodel to agglomeration at 3 elements; none for the repaired operator |
| 11 | Gödel's ontological argument, original vs Scott | philosophy | original axioms inconsistent; Scott's consistent, modal collapse | higher-order modal | C | unsupported today; target: inconsistent vs consistent |
| 12 | Mammography base-rate inference | medicine | base-rate neglect | arithmetic/probability, cardinality | C | unsupported today; target: erroneous claim refuted, 8 of 103 |

Corpus gaps (honest): no entry exercises first-order **equality** or a genuine **temporal** logic. Entry 7 is temporal only in flavour. Entries 6 and 12 stress exceptions and arithmetic only in encoded form.

## 2. Entries

### 1. Duhem–Quine: modus tollens with auxiliary hypotheses

- **Source (argument and diagnosis):** Stanford Encyclopedia of Philosophy (SEP), "Underdetermination of Scientific Theory", §2.1: <https://plato.stanford.edu/entries/scientific-underdetermination/>. It quotes Duhem ([1914] 1954, 185–187) and gives the Uranus/Neptune case. Duhem's own text not opened.
- **Argument (plain English):**
  1. Newtonian mechanics (N), plus "the solar system has only seven planets" (A1), plus "our instruments are reliable" (A2), implies a predicted orbit for Uranus (O).
  2. The predicted orbit was not observed.
  3. Conclusion offered: Newtonian mechanics is false.
- **Diagnosis:** From the premises one may validly conclude only `~(N /\ A1 /\ A2)`, "at least one error", not `~N`. Duhem: the experiment "does not designate which one should be changed". SEP's example: Uranus led to rejecting A1 (Neptune, success). Mercury led to rejecting A1-like "Vulcan" (failure; relativity).
- **Resources:** propositional.
- **Sketch:**
  ```
  law   : (n : bool) /\ (a1 : bool) /\ (a2 : bool) ==> (o : bool)
  nobs  : ~ (o : bool)
  aux1  : (a1 : bool)
  aux2  : (a2 : bool)
  claim0: ~ (n : bool)
  claim1: ~ ((n : bool) /\ (a1 : bool) /\ (a2 : bool))
  ```
  Three audits: (A) premises `{law, nobs}`, claim0; (B) `{law, nobs}`, claim1; (C) all four premises, claim0.
- **Predicted Canon output:**
  - (A) claim0 does not follow. Certified countermodel with **0 elements** (sort-free), e.g. `n=T, a1=F, a2=T, o=F`.
  - (B) proved by modus tollens from `{law, nobs}`, no postulate (intuitionistic, `~` is `==> F`).
  - (C) proved; used `{law, nobs, aux1, aux2}`, none unused; each of the four is "needed" with its own certified countermodel; consistency witness exists.
  - **Blame test:** claim `~ a1` from `{law, nobs, n, a2}` is also proved. The same observation licenses blaming any one member, which is the point of the diagnosis.
- **Readiness:** A.

### 2. Hidden premise: the enthymeme about prisoners of war

- **Source (argument and diagnosis):** SEP, "Informal Logic", §3.1, Example 8 (credited there to a 2001 New York Times report of a statement by US Vice-President Cheney; the report itself not opened): <https://plato.stanford.edu/entries/logic-informal/>.
- **Argument:**
  1. Anyone who comes into the United States illegally is not a lawful combatant.
  2. (Implicit) All people who deserve to be treated as prisoners of war are lawful combatants.
  3. Therefore anyone who comes in illegally does not deserve to be treated as a prisoner of war.
  - Added idle control **[ours]**: some illegal entrant is a foreign national.
- **Diagnosis (SEP):** the stated premise alone does not establish the conclusion. The implicit premise "identifies the link that ties the explicit premise to the conclusion" and must itself be evaluated; "if it is not true …, then the premises … do not establish its conclusion."
- **Resources:** first-order monadic.
- **Sketch:**
  ```
  p1    : ! x : 'p. (illegal : 'p -> bool) x ==> ~ (lawful : 'p -> bool) x
  p2imp : ! x : 'p. (pow : 'p -> bool) x ==> (lawful : 'p -> bool) x
  idle  : ? x : 'p. (illegal : 'p -> bool) x /\ (foreign : 'p -> bool) x
  claim : ! x : 'p. (illegal : 'p -> bool) x ==> ~ (pow : 'p -> bool) x
  ```
- **Predicted Canon output:**
  - Declared `{p1, idle}`: no proof. Certified countermodel at **1 element** (`illegal=T, lawful=F, pow=T, foreign=T`).
  - Declared `{p1, p2imp, idle}`: proved from `{p1, p2imp}` by contraposition; `idle` unused; no postulate.
  - **Undeclared-assumption test:** prove the claim with `p2imp` as a kernel hypothesis but declare only `{p1, idle}`. The report must list `p2imp` as an *undeclared assumption*. This is the cleanest test of the feature ADR 0013 calls central.
- **Readiness:** A.

### 3. Equivocation in Mill's "proof" of utility

- **Source (argument and diagnosis):** SEP, "Mill's Moral and Political Philosophy", §2.11 "The Proof of Utility": <https://plato.stanford.edu/entries/mill-moral-political/>. SEP gives a "traditional reconstruction" of Utilitarianism ch. IV and lists the concerns. Mill's text and Moore's objection not opened.
- **Argument (reduced to the equivocation core):**
  1. Happiness is desired.
  2. "The only proof of desirability is desire": whatever is desired is desirable.
  3. Therefore happiness is desirable (worthy of being desired).
  - Idle control **[ours]**: virtue is desired as a part of happiness.
- **Diagnosis (SEP):** "(1) is plausible only if 'desirable' means worthy of being desired, not if it means capable of being desired. But (2) is most plausible if 'desirable' means capable of being desired. … the argument trades on a tacit equivocation … and … is … invalid." Making it valid requires "worthy" in (2), "but then (2) is false. Desire is not proof of desirability."
- **Resources:** first-order monadic; two predicate constants for the two senses.
- **Sketch:**
  ```
  d       : (desired : 'g -> bool) (hap : 'g)
  bridgeC : ! x : 'g. (desired : 'g -> bool) x ==> (capable : 'g -> bool) x
  bridgeW : ! x : 'g. (desired : 'g -> bool) x ==> (worthy : 'g -> bool) x
  idle    : (desired : 'g -> bool) (virt : 'g)
  claim   : (worthy : 'g -> bool) (hap : 'g)
  ```
  Audits: (equivocal) `{d, bridgeC, idle}` ⊢ claim; (one sense) `{d, bridgeW, idle}` ⊢ claim.
- **Predicted Canon output:**
  - Equivocal: claim does not follow; certified countermodel at **1 element** (`desired=T, capable=T, worthy=F`). The audit cannot say "equivocation", but the countermodel shows the two predicates are independent.
  - One sense: proved from `{d, bridgeW}`, `idle` unused, no postulate. The report shows the conclusion rests on exactly `bridgeW`, the premise SEP calls false (a fidelity judgement Canon records, not decides).
- **Readiness:** A.

### 4. Inconsistent premises "prove" anything (the barber)

- **Source (argument and diagnosis):** SEP, "Russell's Paradox", §1: <https://plato.stanford.edu/entries/russell-paradox/>. It gives the village barber "who shaves all and only villagers who don't shave themselves" and states the pure-logic theorem `~∃y∀x(Fxy ≡ ~Fxx)` (T269 in Kalish, Montague and Mar 2000).
- **Argument:**
  1. There is a barber who shaves exactly those villagers who do not shave themselves.
  2. All villagers are men. **[ours, idle]**
  3. There is at least one villager. **[ours, idle]**
  4. Therefore God exists. **[ours: an arbitrary conclusion to show vacuity]**
- **Diagnosis:** premise 1 is refutable in pure logic (T269). The conclusion is vacuously derivable, and the "proof" tells you nothing about God. Nothing in the premises is relevant to the conclusion.
- **Resources:** first-order; boolean `=` (iff).
- **Sketch:**
  ```
  barber : ? b : 'v. ! x : 'v. ((shaves : 'v -> 'v -> bool) b x) = (~ (shaves : 'v -> 'v -> bool) x x)
  men    : ! x : 'v. (villager : 'v -> bool) x ==> (man : 'v -> bool) x
  some   : ? x : 'v. (villager : 'v -> bool) x
  claim  : (god_exists : bool)
  ```
- **Predicted Canon output:**
  - Consistency: **no witness** up to size 3 (`NoModel { searched_up_to: 3 }`). The kernel derives `barber ⊢ F` (instantiate `x := b`; `p = ~p ⊢ F` is intuitionistic), so the report should say the premise set is inconsistent, not merely "no model found".
  - Claim proved from `{barber}` alone, via `F ⊢ anything` (the kernel's `contr`); `men`, `some` reported **unused**; no postulate.
  - Necessity of `barber`: dropping it gives a certified countermodel at 1 element (`god_exists=F`). This is the vacuity signature: the claim follows from a premise that has no model.
- **Readiness:** A.

### 5. The conditional sorites (4 steps)

- **Source (argument and diagnosis):** SEP, "Sorites Paradox", §§2–3: <https://plato.stanford.edu/entries/sorites-paradox/>. Argument: §2 "Conditional Sorites". Diagnoses by theory: §3 (epistemicism: some conditional is false; supervaluationism: valid but unsound, some conditional not true; contextualism: equivocation on context).
- **Argument (SEP's form, run with a "not a heap" predicate Φ):**
  1. One grain is not a heap: Φ(a1).
  2. If Φ(a1) then Φ(a2); if Φ(a2) then Φ(a3); if Φ(a3) then Φ(a4).
  3. Φ(a4) fails (a million grains make a heap).
  - Conclusion: absurdity. The five premises are jointly inconsistent.
- **Diagnosis (SEP):** classically valid, so something is false or the logic is wrong. SEP lists no consensus. It states: "The conditional sorites is valid but unsound" on supervaluationism; "the major premise, or one of the conditional premises, is simply false" on epistemicism.
- **Resources:** propositional over predicate applications (first-order, no quantifier needed). The *universal* tolerance premise needs induction/ordering: arithmetic, planned.
- **Sketch:**
  ```
  base : (nh : 'g -> bool) (a1 : 'g)
  t12  : (nh : 'g -> bool) (a1 : 'g) ==> nh (a2 : 'g)
  t23  : nh (a2 : 'g) ==> nh (a3 : 'g)
  t34  : nh (a3 : 'g) ==> nh (a4 : 'g)
  end  : ~ (nh : 'g -> bool) (a4 : 'g)
  claim: F          (or any claim)
  ```
- **Predicted Canon output:**
  - Consistency: no witness at any size (the MP chain is valid for any identification of the `a_i`); kernel proves `⊢ F` from all five by three `mp` steps; no postulate.
  - Drop-one models (each a certified countermodel to `F`, hence a model of the other four): drop `base` → **1 element**; drop `end` → **1 element**; drop any of `t12`, `t23`, `t34` → **2 elements** (the `a_i` split into a true block and a false block).
  - Therefore the minimal inconsistent set is **all five**. The existing premise report does not search for minimal sets over subsets ("[ ] Minimal-premise-set search" in the ROADMAP), but per-premise necessity yields this directly.
  - **Fidelity trap:** the universal form `! x y. adj x y /\ nh x ==> nh y` with `adj` a free relation is **consistent** (take `adj` empty). Canon will not reproduce the paradox without an axiomatization of "adjacent in a chain", which is not first-order. A good negative control for a faithful encoding.
- **Readiness:** A for the constants form.

### 6. A statute with an exception clause applied to facts (BNA s.11 shape)

- **Source (argument and diagnosis):** M. J. Sergot, F. Sadri, R. A. Kowalski, F. Kriwaczek, P. Hammond, H. T. Cory, "The British Nationality Act as a Logic Program", *Communications of the ACM* 29(5), May 1986: <https://www.doc.ic.ac.uk/~rak/papers/British%20Nationality%20Act.pdf> (opened; text extracted from the PDF, with OCR damage; abstract at <https://dl.acm.org/doi/10.1145/5689.5920>, not read). The paper states the s.11(1)/(2) rule-and-exception structure with abstract placeholders [P] and [Q], and says exceptions are handled by negation as failure, "justified" by a closed-world assumption, and that this fails where a closed world is unreasonable. It also treats s.1(2) ("unless the contrary is shown") as a presumption.
- **Argument (placeholder facts, not statute text; my instantiation):**
  1. (s.11(1)) A person who was a citizen of the UK and Colonies and had the right of abode immediately before commencement becomes a British citizen, subject to s.11(2).
  2. (s.11(2)) A person who is prevented under s.11(2) (conditions [P] and not [Q], exactly as the paper leaves them) does not become a citizen under s.11(1).
  3. Facts: Dana was such a citizen and had abode; [P] does not hold of Dana.
  4. Idle fact **[ours]**: Dana is tall.
  5. Conclusion: Dana becomes a British citizen.
- **Diagnosis (paper):** exceptions in legislation are a general rule plus a separate list of exceptions; the faithful logic encoding introduces a predicate "prevented by 11.2" defined by the exception's conditions, and uses negation as failure for "not prevented", legitimate under a closed-world assumption.
- **Resources:** first-order with exception predicate; the *only-if* half of the exception definition is a closed-world completion. Genuine "unless the contrary is shown" semantics is the planned defeasible layer.
- **Sketch:**
  ```
  r1  : ! x : 'p. (cuk : 'p -> bool) x /\ (abode : 'p -> bool) x /\ ~ (prevented : 'p -> bool) x ==> (becomes : 'p -> bool) x
  r2  : ! x : 'p. (prevented : 'p -> bool) x = ((pc : 'p -> bool) x /\ ~ (qc : 'p -> bool) x)
  f1  : (cuk : 'p -> bool) (dana : 'p)
  f2  : (abode : 'p -> bool) (dana : 'p)
  f3  : ~ (pc : 'p -> bool) (dana : 'p)
  f4  : (tall : 'p -> bool) (dana : 'p)
  claim: (becomes : 'p -> bool) (dana : 'p)
  ```
  The paper's clause is "prevented if [P] and not [Q]". The `=` in `r2` adds the *only if*, which is the closed-world step, made an explicit premise instead of an inference rule.
- **Predicted Canon output:**
  - Proved from `{r1, r2, f1, f2, f3}`; `f4` **unused**; no postulate expected (no `bool` quantifier; the `=`-to-implication step is intuitionistic).
  - Necessity: `r2` is needed with a certified countermodel at **1 element** (`prevented(dana)=T`): the closed-world half is load-bearing, which is what the paper says informally. `f3` likewise.
  - **Rule blocked is not negation:** replace `f3` by `pc(dana) /\ ~ qc(dana)` and claim `~ becomes(dana)`. Expected: not provable; countermodel at **1 element** (`becomes=T`: `r1` is only sufficient). This follows from the logic; the paper does not state it.
  - Presumption clause (s.1(2) shape): encode `foundling x /\ ~ contrary_shown x ==> born_in_uk x`. Canon today proves it only when `~ contrary_shown(x)` is declared, and reports it used. That is the audit-useful reading of "unless the contrary is shown", and it makes the burden explicit. True defeasibility (retraction when `contrary_shown` is later added) is the planned layer.
- **Readiness:** A (classical encoding). Genuinely defeasible reading: C (M10).

### 7. Theological fatalism (existing C1)

- **Source (argument and diagnosis):** SEP, "Foreknowledge and Free Will" (David Hunt), §1 and §2.6: <https://plato.stanford.edu/entries/free-will-foreknowledge/>. §1 gives the ten-step "Basic Argument for Theological Fatalism": premises (2) Necessity of the Past, (4) infallibility, (5) Transfer of Necessity, (9) Principle of Alternate Possibilities.
- **Argument:** if God infallibly believed yesterday that you will answer the phone, then it is now-necessary that he believed it, necessity transfers over the entailment to "you answer", so you cannot do otherwise and do not act freely.
- **Diagnosis (SEP):** "there is a consensus that this argument or something close to it is valid"; compatibilists must reject one of (1), (2), (5), (9). (5) "has rarely been disputed and is an analogue of an axiom of modal logic". The repo's own two-reading analysis (necessity of the consequence vs of the consequent) is **our** framing, not taken from SEP; I did not find it in the sections I read.
- **Resources:** modal (hand-encoded worlds), with a temporal flavour (necessity of the past, not modelled).
- **Sketch:** already in `crates/audit/examples/fatalism.rs` (`LINK_A`, `LINK_B`, `KNOW`, `TRUTH`, `CLAIM`), `w0` the actual world, `r` accessibility.
- **Predicted Canon output (what the repo already claims, to be scored again as a regression):**
  - Reading A: claim does not follow; certified countermodel at **2 worlds**.
  - Reading B: proved by one `mp` of `LinkB` and `Know`; used `{LinkB, Know}`; `Truth` reported **unused**; the report shows the claim rests on exactly the contested link premise.
- **Readiness:** A (done).

### 8. A quantifier-shift fallacy: "every contingent being fails to exist, so at some time nothing existed"

- **Source (argument and diagnosis):** SEP, "Cosmological Argument" (Reichenbach), §5.2 (the passage after "Whether this argument for the contingency of the universe is similar to that advanced by Aquinas in his Third Way"): <https://plato.stanford.edu/entries/cosmological-argument/> (opened as text). It quotes Aquinas, "if everything can not-be, then at one time there was nothing in existence" (ST I q.2 a.3), reports Rowe's argument (1975) that the parallel argument in Samuel Clarke is fallacious, and gives Haldane's reply.
- **Argument (modal reading, Rowe's target):**
  1. Every contingent being fails to exist in some possible world.
  2. Some contingent being exists. **[ours, control]**
  3. At least one world has a contingent being. **[ours, control]**
  4. Therefore some possible world has no contingent being (the universe is contingent).
- **Diagnosis (SEP, reporting Rowe):** "even if every contingent being were to fail to exist in some possible world, it may be the case that there is no possible world that lacks a contingent being … although each being is contingent, something must exist." That is `∀∃ ⊬ ∃∀`. Haldane: Aquinas's argument "is fallacious only on a temporal reading", while Aquinas uses an atemporal per-se ordering. I did not open Rowe, Kenny or Haldane directly.
- **Resources:** modal in the possible-worlds embedding (two sorts), first-order quantifier order.
- **Sketch:**
  ```
  p1   : ! x : 'b. ? v : 'w. ~ (ex : 'b -> 'w -> bool) x v
  p2   : ? x : 'b. (ex : 'b -> 'w -> bool) x (w0 : 'w)
  p3   : ? x : 'b. ? v : 'w. (ex : 'b -> 'w -> bool) x v
  claim: ? v : 'w. ! x : 'b. ~ (ex : 'b -> 'w -> bool) x v
  conv : ? v : 'w. ! x : 'b. ~ (ex : 'b -> 'w -> bool) x v     (converse direction as a premise)
  ```
  Audits: `{p1, p2, p3}` ⊢ claim; and the converse `{conv}` ⊢ `! x. ? v. ~ ex x v`.
- **Predicted Canon output:**
  - Claim does not follow. Smallest certified countermodel at **2 elements** per sort: `ex` is true for (`x0`,`w0`) and (`x1`,`w1`) only, so each being misses a world but every world has a being. Size 1 is impossible (`p1` would force `~ex x0 w0`, and the claim would hold).
  - Converse proved from `{conv}`, no postulate (intuitionistic).
  - Reading the sort `'w` as times (the temporal reading) gives the same model. The Haldane defence needs a modelling of the per-se order that no entry here provides; mark **unverified** how to encode it.
- **Readiness:** A.

### 9. Chisholm's contrary-to-duty set in SDL

- **Source (argument and diagnosis):** SEP, "Deontic Logic" (McNamara), §4.1 "Chisholm's Puzzle and SDL" and §4.2: <https://plato.stanford.edu/entries/logic-deontic/>. The SEP states Chisholm's quartet. Chisholm 1963 not opened.
- **Argument:**
  1. It ought to be that Jones goes to assist his neighbors. `O g`
  2. It ought to be that if Jones goes, he tells them he is coming. `O(g → t)` (or `g → O t` in other readings)
  3. If Jones doesn't go, he ought not tell them. `~g → O ~t` (or `O(~g → ~t)`)
  4. Jones doesn't go. `~g`
- **Diagnosis (SEP):** the four sentences "appear to constitute both a mutually consistent and logically independent set". Three SDL symbolizations: (1) `O g`, `O(g→t)`, `~g→O~t`, `~g`: derives `O t` and `O ~t`, so "consistency is lost" by NC. (2) `O(g→t)` with `O(~g→~t)`: `O g` implies the latter, so "independence is lost". (3) `g→O t` with `~g→O~t`: `~g` implies `g→O t`, "independence is lost". SEP §4.2: "It is now virtually universally acknowledged that Chisholm was right: the sort of conditional deontic claim … can't be faithfully represented in SDL"; the fix (factual vs deontic detachment, dyadic operators) is contested.
- **Resources:** modal/deontic (SDL = KD: normal operator plus seriality), propositional.
- **Sketch** (`O p` at `w0` := `! v. r w0 v ==> p v`, as in `fatalism.rs`):
  ```
  ser : ! u : 'w. ? v : 'w. (r : 'w -> 'w -> bool) u v
  p1  : ! v : 'w. (r : 'w -> 'w -> bool) (w0 : 'w) v ==> (g : 'w -> bool) v
  p2a : ! v : 'w. (r : 'w -> 'w -> bool) (w0 : 'w) v ==> ((g : 'w -> bool) v ==> (t : 'w -> bool) v)
  p3a : ~ (g : 'w -> bool) (w0 : 'w) ==> (! v : 'w. (r : 'w -> 'w -> bool) w0 v ==> ~ (t : 'w -> bool) v)
  p3b : ! v : 'w. (r : 'w -> 'w -> bool) (w0 : 'w) v ==> (~ (g : 'w -> bool) v ==> ~ (t : 'w -> bool) v)
  p2b : (g : 'w -> bool) (w0 : 'w) ==> (! v : 'w. (r : 'w -> 'w -> bool) w0 v ==> (t : 'w -> bool) v)
  p4  : ~ (g : 'w -> bool) (w0 : 'w)
  ```
  Path 1 = `{ser, p1, p2a, p3a, p4}`; Path 2 = `{p1, p2a, p3b, p4}`; Path 3 = `{p1, p2b, p3a, p4}`.
- **Predicted Canon output:**
  - Path 1 with `ser`: inconsistent at every size; kernel derivation (hand) of `F`. **Without `ser`** (logic K): consistent, certified witness at **1 world** (`r` empty, so both `O t` and `O ~t` hold vacuously). The roadmap's phrase "inconsistent or redundant depending on the formalization" hides this dependence on seriality; the audit should show `ser` as needed.
  - Path 2: consistent, witness at **2 worlds** (`w0` with `~g`; one acceptable world `w1` with `g, t`, looping to itself). Independence test, claim `p3b`: proved from `{p1}` alone, so `p2a`, `p4` unused.
  - Path 3: consistent, witness at **2 worlds**. Claim `p2b`: proved from `{p4}` alone.
  - The repair (dyadic operators, detachment principles) is not testable until the deontic library (M4) exists.
- **Readiness:** B. SDL symbolizations: A. Faithful reading: C.

### 10. The consequence argument and Rule Beta

- **Source (argument and diagnosis):** SEP, "Arguments for Incompatibilism", §5 "Choice and the Consequence Argument": <https://plato.stanford.edu/entries/incompatibilism-arguments/> (opened as text). SEP "Foreknowledge and Free Will" §2.6 repeats the β diagnosis: <https://plato.stanford.edu/entries/free-will-foreknowledge/>.
- **Argument (SEP's Rule Beta form):** `N p` abbreviates "p and no one has, or ever had, any choice about whether p". Rules: Alpha (`□p ⊢ N p`), Beta (`N p, N(p ⊃ q) ⊢ N q`). Premises:
  1. Determinism, `□((H & L) ⊃ P)`.
  2. `N H` (fixity of the past).
  3. `N L` (fixity of the laws).
  4. Alpha. 5. Beta.
  - Conclusion: `N P` (no choice about any true proposition).
- **Diagnosis (SEP):** "van Inwagen has conceded that Beta is invalid (van Inwagen 2000). McKay and Johnson (1996) showed that Beta entails Agglomeration … Agglomeration is uncontroversially invalid": p = "the coin does not land heads", q = "the coin does not land tails", fair coin not tossed but someone could have tossed it. Repairs: `N*` (where "agglomeration is valid"), or `N p, □(p ⊃ q) ⊢ N q` (Beta 2).
- **Resources:** a *non-normal* operator over propositions. A world-set embedding makes `N` normal and would validate Beta. Hence the encoding is a **hand-built FO macro with action sets**, which is *our* interpretive model, not SEP's: fidelity unverified.
- **Sketch:** sorts `'w` (worlds) and `'act` (actions); `out a v` means "doing `a` may result in `v`"; `w0` the actual world. `p, q : 'w -> bool` are free parameters (not quantified).
  ```
  N[p]  :=  p w0  /\  ~ ? a : 'act. ! v : 'w. (out : 'act -> 'w -> bool) a v ==> ~ p v
  N*[p] :=  p w0  /\  ~ ? a : 'act. ? v : 'w. out a v /\ ~ p v
  act   :  ! a : 'act. ? v : 'w. out a v          (every action has an outcome)
  agg   :  N[p] /\ N[q] ==> N[p /\ q]              (p /\ q at v := p v /\ q v)
  agg*  :  N*[p] /\ N*[q] ==> N*[p /\ q]
  ```
- **Predicted Canon output:**
  - `agg`, premise `act`: not valid; certified countermodel at **3 elements** (worlds `w0` untossed, `w1`, `w2`; "toss" outcome `{w1,w2}`; `p` false only at `w1`, `q` false only at `w2`; all three actions may be copies of "toss"). Size 2 is impossible by hand analysis [INFERENCE].
  - **Degenerate-model hazard (prediction to test):** *without* `act`, an action with empty outcome set is a vacuous "choice" and a **1-element** countermodel appears. Dropping the premise looks harmless but flips the verdict's size and meaning.
  - `agg*`: no countermodel up to the search cap; provable by hand from the definition. This matches SEP's "agglomeration is valid for N*".
  - The determinism derivation itself (steps 1–7 with Beta as premises) is propositional once `N` is an *uninterpreted* `bool -> bool` constant, and is provable today. That encoding **cannot** show the diagnosis: with `N : bool -> bool`, `N` acts on truth values only, so agglomeration comes out *valid* (two true propositions are indistinguishable). That is a trap, not a result.
- **Readiness:** B. Needs intensional operators as first-class (parameters whose argument type is itself a function are unsupported).

### 11. Gödel's ontological argument: original vs Scott's variant

- **Source (argument and diagnosis):** Bruno Woltzenlogel Paleo and Christoph Benzmüller, "The Inconsistency in Gödel's Ontological Argument: A Success Story for AI in Metaphysics", IJCAI-16: <https://ijcai.org/proceedings/2016/0137.pdf> (opened in full). Earlier analysis: Benzmüller and Woltzenlogel Paleo, arXiv:1308.4526, <https://arxiv.org/abs/1308.4526> (only the abstract fetched; its full text not read). Gödel's manuscript (Sobel 2004) not opened.
- **Argument:** positive properties are possibly exemplified (T1, from A1a and A2); necessary existence (NE) is a positive property (A5); God is the property of having all positive properties; hence necessarily God exists. Essence (Gödel): `φ ess x ≡ ∀ψ(ψ(x) → □∀y(φ(y)→ψ(y)))`; Scott adds the conjunct `φ(x)`. NE: `NE(x) ≡ ∀φ(φ ess x → □∃yφ(y))`.
- **Diagnosis (paper):** "Without it, Gödel's original axioms are inconsistent. With it, Scott's axioms are consistent" (Nitpick confirms, their Fig. 1). The refutation (§4.1, eight steps): the empty property is an essence of every individual (Empty Essence Lemma); T1 and A5 give `◇∃x NE(x)`; instantiate NE at the empty property to get `◇∃x ◻⊥`, i.e. `◇◻⊥`, which has no model even in K. Needs only definitions of ess and NE, A1a, A2, A5. Scott's axioms entail the modal collapse `φ → □φ` (Sobel 1987, as reported there). The exact wording of A1a vs A1 I could not verify beyond the IJCAI text; **unverified**.
- **Resources:** higher-order modal logic (quantification over properties), S5 or K.
- **Sketch** (the paper's S5U embedding: `□f := ! v. f v`; a property is `'i -> 'w -> bool`; `pos` is rigid):
  ```
  ess_G phi x w := ! psi. psi x w ==> ! v. ! y. phi y v ==> psi y v
  ess_S phi x w := phi x w /\ ess_G phi x w                         (Scott)
  NE x w        := ! phi. ess phi x w ==> ! v. ? y. phi y v
  a2   : ! phi psi. (pos phi) /\ (! v y. phi y v ==> psi y v) ==> pos psi
  a5   : pos NE
  t1   : ! phi. pos phi ==> ? v. ? x. phi x v
  claim: F       (Gödel set) / (modal collapse etc.) (Scott set)
  ```
  The quantifiers `! phi`, `! psi` range over `'i -> 'w -> bool`.
- **Predicted Canon output:**
  - Today: **unsupported**: the evaluator enumerates only `bool` and domain quantifiers, so a property quantifier cannot be certified in a finite model. Prediction to test: Canon errors loudly, not silently "no model".
  - With a higher-order enumerator over `'i -> 'w -> bool` (2^(|I||W|) values) plus the nested `pos : (…) -> bool` parameter: Gödel set inconsistent (K suffices; the 8-step proof can be replayed in the kernel, which is higher-order). Scott set: consistent; a finite witness should exist, since Nitpick found one in a relational model finder [INFERENCE that a small Canon domain suffices; the size is unknown].
  - **Note:** C3 in the ROADMAP lists Gödel as a regression target for "kernel and model-finder". The inconsistency is a *proof* result, not a search result, so a countermodel audit can only ever report "no model up to n". The kernel derivation of `F` is what has to be certified.
- **Readiness:** C.

### 12. Base-rate inference: the mammography problem

- **Source (argument and diagnosis):** Gerd Gigerenzer and Ulrich Hoffrage, "How to Improve Bayesian Reasoning Without Instruction: Frequency Formats", *Psychological Review* 102(4), 1995: <https://library.mpib-berlin.mpg.de/ft/gg/GG_How_1995.pdf> (opened; text extracted). The problem is "adapted from Eddy, 1982" (Eddy not opened).
- **Argument:**
  1. The probability of breast cancer is 1% for a woman of forty in routine screening.
  2. If a woman has breast cancer, the probability is 80% that she gets a positive mammography.
  3. If she does not, the probability is 9.6% that she also gets one.
  4. A woman in this group has a positive mammography.
  - Question: probability she has cancer? Frequency format: 10 of 1,000 have cancer; 8 of those 10 test positive; 95 of the 990 without cancer also test positive (so 8 of 103 positives).
- **Diagnosis (paper):** Bayes gives 0.078 (`.01×.80 / (.01×.80 + .99×.096)`). Eddy (1982) "reported that 95 out of 100 physicians estimated the posterior probability … to be between 70% and 80%, rather than 7.8%." The error is neglecting the base rate (answering with the hit rate). Natural frequencies make the correct answer easy. (The paper's own framing is about cognitive algorithms and information formats.)
- **Resources:** arithmetic/probability (exact rationals or counts), finite cardinality.
- **Sketch** (a finite population with a `count` operator; `count : ('a -> bool) -> nat` is *planned*, not current):
  ```
  pop  : count (all : 'a -> bool) = 1000
  sick : count (sick : 'a -> bool) = 10
  tp   : count (sick /\ pos) = 8
  fp   : count (~ sick /\ pos) = 95
  claim: count (~ sick /\ pos) > 10 * count (sick /\ pos)        (false positives outnumber true positives)
  bad  : 2 * count (sick /\ pos) > count (pos)                    (the neglect answer: "probably sick")
  ```
- **Predicted Canon output:** today **unsupported** (no numerals, no cardinality). Target with a counting/arithmetic layer: premises consistent; `claim` proved by arithmetic from `{tp, fp}` (`95 > 80`), unused `{pop, sick}`; `bad` refuted by evaluation (`16 > 103` false), a numeric decision rather than a brute-force search; the 1,000-element model is far over the 2^22 assignment cap, so counting must be symbolic. A toy scaling (10 people, 1 sick, 2 of 9 healthy test positive) is not expressible as premises either: FO cannot state a cardinality.
- **Readiness:** C.

## 3. How to use this as a test dataset

Score each entry on: (a) verdict (proved / countermodel / inconsistent / unsupported), (b) used and unused premise sets, (c) countermodel domain size (predictions are *minimal* sizes under the same-size-per-sort rule), (d) postulates reported, (e) undeclared assumptions. Concrete hypotheses:

- **H1.** For all class A entries, Canon's report matches the predicted verdict, used/unused sets, and minimal countermodel sizes. Mismatches are either encoding bugs (mine) or audit bugs.
- **H2.** For inconsistent sets (entries 4, 5, 9 path 1), the consistency check fails and the report says the proof is vacuous. Entries 4 and 5 test it with a claim unrelated to the premises (4) and with `F` (5).
- **H3.** Undeclared hidden premise (entry 2) is listed under "undeclared assumptions".
- **H4.** Removing a seemingly innocuous structural premise (seriality in 9, `act` in 10, `r2` in 6) flips the verdict. The report should flag those as needed, not "unused".
- **H5.** Class C inputs fail with an explicit unsupported-type error. Silent "no model" would be a soundness-of-reporting bug.

## 4. Implications for Canon (ranked)

1. **Implement entries 1–8 as tests first** (they need no new layer). Entry 6 is ROADMAP C2, entry 4 is C5 (use the barber, whose inconsistency is a pure-logic theorem), entry 7 is C1. Together they exercise countermodels, unused premises, undeclared assumptions, and inconsistency.
2. **Make premise-set inconsistency a first-class report line** ("premises inconsistent; every claim is vacuously provable") and add minimal-inconsistent-set reporting. Entry 5 expects "all five" and the existing per-premise necessity already gives it; the ROADMAP's unchecked "minimal-premise-set search" item would generalize it.
3. **Correct C3/C4 in the ROADMAP.** Chisholm's quartet is inconsistent only *with seriality* (consistent in K at 1 world); path-2/path-3 problems are independence failures, which are claim-from-the-rest tests, not consistency tests. Gödel's inconsistency is a derivation, not a model search; the kernel can certify it, a finite-model audit cannot, and the evaluator needs higher-order (property) quantification before either variant is auditable.
4. **Treat exception clauses as explicit premises, not inference rules.** Entry 6 shows the closed-world half of an exception definition is load-bearing; the audit makes that visible if (and only if) completion is a declared premise. Do not add silent negation-as-failure to the core. The defeasible layer (M10) is the place for genuine "unless the contrary is shown".
5. **Document the extensional-operator trap** (entry 10). `N : bool -> bool` makes agglomeration valid. Intensional operators should be macros over a world or action sort until first-class intensional parameters exist. This is also a fidelity reason to prefer the M4 library's lifted operators over ad hoc bool-valued ones.
6. **Add class-C error behaviour as a test** (H5) before building the layers: an explicit unsupported-type error for function-typed quantifiers and counting.
7. **Plan arithmetic as bounded counting first.** Entry 12 needs `count` over an enumerated sort and numeral comparison, decided by evaluation; full naturals are not needed for the corpus. Speculation: this also unlocks the universal sorites (entry 5) if `adj` is defined from a numeric order.
8. **Per-sort domain sizes** (currently one size for all sorts). Entries 7 and 10 want e.g. 2 beings × 2 worlds or 3 worlds × 1–2 actions; same-size works but inflates the search, and hides the "which sort needed to grow" signal.
9. **Corpus gaps to fill next** (each needs a sourced diagnosis I could open): an equality-heavy argument (e.g., a definite-description or identity argument), a real temporal-logic argument, and a precedent/analogy argument. I did not find an opened source for these in this pass.
