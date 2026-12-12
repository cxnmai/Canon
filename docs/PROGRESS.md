# Progress log

Append-only. Newest entry at the **bottom**. One entry per unit of work.

Template:

```markdown
## YYYY-MM-DD: <short title>
- **Who:** human name / agent + model
- **Did:** what changed (files, features)
- **Evidence:** commands run and their results (tests, builds, checks)
- **Next:** the next concrete task
- **Blockers / risks:** anything the next person must know
```

---

## 2026-12-01: Project bootstrap and planning decisions
- **Who:** omp agent (claude-opus-5-5), with the user
- **Did:** Created the repository skeleton: `README.md`, `AGENTS.md` (the working protocol), `docs/ROADMAP.md` (draft), this log, and ADRs 0001–0004. The user made these decisions:
  - Standalone language with its own LCF-style kernel in **Rust** (not a Lean DSL).
  - Surface syntax must be simple and close to natural language (a controlled English).
  - Layered logic: deductive core first, defeasible argumentation later.
  - The Kant milestone covers all five targets: the FUL derivation, the contradiction tests on the four examples, equivalence of the formulas, Groundwork III, and countermodels/minimal premise sets.
  - Push directly to `main`.
- **Evidence:** No code yet. Toolchain check: only Python 3.11, Node 20, and gh are installed. There is no Rust toolchain, so M0 must install one via rustup.
- **Next:** Finish research surveys R1–R6 (`docs/research/`), then R7, the synthesis.
- **Blockers / risks:**
  - The first attempt at the six research surveys was lost. The dev machine has **473 MB RAM and no swap**, and the Linux OOM killer killed the whole omp process twice (`dmesg`: `Out of memory: Killed process 1835 (omp) anon-rss:326792kB`, then pid 2218), taking all six parallel subagents with it. Fixes: added a 2 GB swapfile (`/swapfile`, in `/etc/fstab`) and reduced research to two agents at a time. See the environment notes in `AGENTS.md`.
  - The `claude-fable-5-2` model returns `429 credits_required` on this account. The default model role is now `claude-opus-5-5`.

## 2026-12-01: M0 workspace & CI; session moved to a new machine
- **Who:** omp agent (claude-opus-5-5)
- **Did:** The session moved from the 473 MB box to a 31 GB machine. The research subagents did not survive the move. Of the earlier attempt, only a partial `research/01-trusted-kernels.md` (Findings §1–6) remained. All six surveys were relaunched in parallel. Meanwhile, completed M0:
  - Cargo workspace (`Cargo.toml`, edition 2024, `unsafe_code = "forbid"`) with a single crate, `crates/kernel` (`fr-kernel`, no dependencies, docs only for now).
  - `rust-toolchain.toml` pinned to `1.99.0`. Pinning `1.99` made rustup try to install 1.99.1, which collided with a partially installed `1.99` toolchain already on the machine. The exact pin avoids that.
  - `scripts/kernel-budget.sh` (2,000 code lines, overridable via `KERNEL_LINE_BUDGET`) and `.github/workflows/ci.yml`.
- **Evidence:** `cargo fmt --all --check`: ok. `cargo clippy --workspace --all-targets -- -D warnings`: ok. `cargo test --workspace`: 0 tests, ok. `bash scripts/kernel-budget.sh`: `kernel: 0 code lines (budget 2000)`. With `KERNEL_LINE_BUDGET=-1` it exits 1 as intended.
- **Next:** Land surveys R1–R6, then R7 (synthesis and the kernel-logic ADR), then M1.
- **Blockers / risks:** CI has not run on GitHub yet. Check the first Actions run after this push.

## 2026-12-01: Research R1 (trusted kernels) and R5 (Kant) landed
- **Who:** omp agent (claude-opus-5-5) via research subagents
- **Did:** Added `docs/research/01-trusted-kernels.md` (about 7.6k words) and `docs/research/05-kant-categorical-imperative.md` (about 12k words).
  - R1 recommends the HOL Light logic: 10 primitive rules, 2 definitional principles, and 3 axioms recorded as tracked postulates. Bound variables use de Bruijn indices. `Thm` lives in its own crate with private fields. Each theorem carries its hypotheses plus a postulate/oracle tag set, in the style of HOL4 `Tag`. Proofs are exported to OpenTheory so they can be re-checked independently. Modal and deontic logic are definitional embeddings on top. Countermodels are certified as kernel theorems `⊢ ¬(∀params. Γ∖{P} ⇒ C)`.
  - R5 maps the Groundwork with Akademie page.line anchors checked against the korpora.org Akademie text, covers the main interpretations (logical, teleological, and practical contradiction; Kleingeld; Braham and van Hees 2015), and includes a premise catalog P1–P50, 16 definitions, and counterexamples X1–X8 to use as regression tests.
- **Evidence:** Each report has Key takeaways, Findings, Recommendations, Open questions, and Sources. Sources it could only partly access are marked in the reports (Korsgaard 1985 came via secondary sources; some items are flagged `[unverified]`).
- **Next:** R2 (CNL) and R3 (deontic) are in progress. Then R4 and R6, then the R7 synthesis.
- **Blockers / risks:** None new. Research runs two agents at a time because of the memory limit.

## 2026-12-01: Research R1–R6 and synthesis R7; merged the old session's R1/R5
- **Who:** omp agent (claude-opus-5-5), with 6 parallel research subagents (claude-sonnet-5-5)
- **Did:**
  - Six surveys in `docs/research/` (about 47k words total), plus `00-synthesis.md` and `README.md`.
  - ADRs 0005 (HOL kernel, HOL Light rule set), 0006 (premises as hypotheses, consistency witnesses, kernel-checked countermodels), 0007 (core notation + bidirectional controlled English), and 0008 (Kant methodology).
  - Roadmap rewritten with concrete M1–M10 tasks and a parallel docs-only track K0 (premise catalog, Ak verification).
  - The old-machine session kept running and pushed its own R1/R5 (entry above). Merged as follows:
    - Its R5, with Ak page.line anchors checked against korpora.org, is now canonical `05-kant-categorical-imperative.md`.
    - This session's R5 is kept as `05b-kant-categorical-imperative-second-survey.md` (catalog P1–P60). Its P7–P9 correspond to 05's P10–P12.
    - This session's R1 is kept. The user stopped the old session.
  - Survey 01's Rocq facts are now complete and both are sourced. In March 2026, Tristan Stérin, using Claude Opus 4.6, found 7 proofs of False in Rocq (de Moura, *Who Watches the Provers?*, 2026-03-16; issues #21682–#21702). Separately, later entries in Rocq's `critical-bugs.md` (fetched 2026-12-01) credit 5 finds to OpenAI and 3 to Claude Opus 5 or Opus/Fable assisting humans. An earlier edit in this session had wrongly removed the first fact.
- **Evidence:** All six report files are complete, with sources sections. `CNLResearch-2` hit a `429 rate_limit_error` *after* writing its full report (8,657 words), so only its summary reply was lost. Abbott's FUL wording in `docs/kant/README.md` matches the verified quote in 05b (Abbott Sec II ¶33).
- **Next:** M1, starting with `docs/kernel/spec.md`. In parallel, K0: reconcile the two Kant catalogs and verify the `[m]` citations in 05b.
- **Blockers / risks:** No human has reviewed the surveys. Project Gutenberg was down, so the Abbott edition is unconfirmed. See the risk register in `research/00-synthesis.md` §3.

## 2026-12-01: Theory track T1: axiomatic characterization of the CI; ADR 0009
- **Who:** omp agent (claude-opus-5-5)
- **Did:** The user asked to go beyond the research and to reject intuitions as justification. In response:
  - `docs/theory/T1-characterizing-the-ci.md` treats Kant's 4:420–421 derivation as a characterization theorem over finite practical structures. Results:
    - Formality + unconditionality underdetermine the CI (13 distinct principles satisfy both, including aggregative ones).
    - {Exhaustion, Hypothetical-imperative bridge, Impossibility bridge} characterize the practical-contradiction test, with each axiom independent. Formality and unconditionality turn out redundant.
    - Exhaustion is inconsistent with keeping the contradiction-in-will test. The relativized axiom set characterizes PCI ∨ CW.
    - Imperfect duties need necessary ends in the vocabulary.
    - The reciprocity thesis is analytic only relative to the same bridges.
    - On the examples: the suicide verdict needs the teleological premise, and Kant's four examples do not discriminate his test from an aggregative rule.
  - `crates/lab` (`fr-lab`, untrusted): practical structures, 14 candidate principles, 7 axioms, deterministic sampling (400 structures, every relabelling), Kant's examples plus two discriminating cases, single-fact sensitivity, and a `report` binary that generates `docs/theory/T1-results.md`. CI fails if that file is stale.
  - ADR 0009: premise justification types (`textual | interpretive | empirical | modeling | stipulation`). There is no intuitive type, and example verdicts are outputs, never inputs.
  - `research/00-synthesis.md` §5: where the surveys are wrong or too weak (KD will logic, the five readings, the weight placed on formality, non-diagnostic examples, the reciprocity thesis).
  - Roadmap: theory track T (T2–T6).
- **Evidence:**
  - The axiom matrix and the example verdicts were derived by hand *before* the lab ran, and the lab output matched both exactly. They are pinned in `crates/lab/tests/t1.rs` (6 tests pass).
  - `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`: ok. The report diff is clean. Kernel budget: 0/2000.
- **Next:** M1, `docs/kernel/spec.md`. Theory: T2 (robustness under redescription and partial compliance).
- **Blockers / risks:** The T1 theorems are short because the modeling carries the weight (T1 §6). Their value is that the modeling premises are now named and attackable. Nothing in `theory/` is kernel-checked yet.

## 2026-12-01: The language is named Canon (`.cn`)
- **Who:** omp agent (claude-opus-5-5), with the user
- **Did:** The user chose the name **Canon** and the extension **`.cn`** (ADR 0010). Collision checks ruled out Organon, Ergo and Elenchus. Renamed the crates `fr-kernel` → `canon-kernel` and `fr-lab` → `canon-lab`, plus the CI, AGENTS.md, the roadmap (`canon check <file>.cn`), the README, and the theory docs. Older log entries keep the `fr-` names.
- **Evidence:** fmt, clippy, and tests (6 lab tests) are green. The T1 report was regenerated and the diff is clean.
- **Next:** M1 kernel implementation (spec written, `types.rs`/`term.rs` drafted, not yet committed).
- **Blockers / risks:** `.cn` file names may be auto-linked as Chinese domains in chat or markdown. This is cosmetic.

## 2026-12-01: `examples/showcase.cn`
- **Who:** omp agent (claude-opus-5-5)
- **Did:**
  - Added `examples/showcase.cn`, the smallest file that uses every user-facing capability once, as target syntax per ADR 0007. Covered: module and library use, vocabulary (including fixing the modality of "can"), variables and a maxim literal, a definition, premises with source, justification type (ADR 0009) and reading, a core-notation escape hatch, named readings, lemma and theorem with declarative proofs, the echo, the audit commands (premises, consistency, necessity, minimization, negative control), an ambiguity error, objections and replies with grounded status, and the postulate restriction. Each block is tagged `[works]` or `[planned Mn]`.
  - AGENTS.md §2: keep the file current in the same commit as any capability change. The roadmap's M5 adds a CI check that it passes.
- **Evidence:** I checked the ambiguity example against our own rule R1 (textual-order scope). My first draft used a sentence R1 makes unambiguous, so I replaced it with the "cannot will" negation-scope case. Nothing parses `.cn` yet.
- **Next:** Kernel adversarial tests, then commit M1's kernel.
- **Blockers / risks:** None.

## 2026-12-01: M1 trusted kernel implemented (`canon-kernel`)
- **Who:** omp agent (claude-opus-5-5)
- **Did:**
  - `docs/kernel/spec.md`, the normative spec: HOL Light's 10 rules plus `INST`/`INST_TYPE`, two definitional principles, tracked postulates, invariants I1–I3, and §7 listing the deviations from HOL Light with a soundness argument for each.
  - Implementation, 748 of 2,000 budget lines:
    - `types.rs`: matching and instantiation.
    - `term.rs`: locally nameless, typed at construction, α-equivalence as `==`, `MAX_DEPTH` 2000, bodies reachable only by opening.
    - `thm.rs`: `Theory` (not `Clone`, fresh identity per instance), `Thm` (private fields), every rule, definitions, postulates.
  - Release builds now have `overflow-checks = true`.
  - `examples/showcase.cn` §10 now marked as working in the kernel.
- **Evidence:**
  - `crates/kernel/tests/rules.rs`: 19 tests pass, and every must-fail case asserts its specific `KernelError`.
  - Mutation check: disabling each of (ABS free-in-hypotheses, TRANS middle match, definition closedness, binder type matching in `close`) made exactly one test fail. The originals were restored and the suite is green again.
  - Full CI command set green locally, including `cargo build --release`.
- **Next:** An independent adversarial review of the kernel (subagent). Then M1's remaining tasks (property tests, OpenTheory trace) and T2.
- **Blockers / risks:**
  - `NotAPredicateApplication` has no test: no hypothesis-free theorem with an atomic conclusion is derivable in the base theory. The check stays, as defense in depth.
  - Deeply nested *types* (not terms) can overflow the stack when dropped. That is a crash, not unsoundness, since rules reject types over `MAX_DEPTH`.

## 2026-12-01: Theory T2: tailoring impossibility and the canonical repair
- **Who:** omp agent (claude-opus-5-5)
- **Did:**
  - `docs/theory/T2-tailoring.md`, plus `crates/lab/src/t2.rs`, `bin/report_t2`, `tests/t2.rs` and the generated `T2-results.md`.
  - Results:
    - (T2.1) Exhaustion + the hypothetical-imperative bridge + redescription invariance is unsatisfiable over structures where practices collapse past a prevalence threshold. Witness: a tailored false promise (weight 1 vs 100, threshold 50).
    - (T2.2) Restricting Exh and the bridge to canonical (means-end) descriptions and keeping invariance characterizes "Pci on the canonical description" uniquely.
    - (T2.3) Cost: under that canonicalization the verdict depends only on act and end, so a maxim's circumstances clause becomes idle.
  - CI now also diffs T2's results. Roadmap: T2 done, follow-ups split into T2b.
- **Evidence:** I predicted the 4×5 axiom matrix by hand before running the lab. It matched exactly (500 structures). `cargo test --workspace`: 19 kernel + 6 T1 + 3 T2 tests pass. clippy and fmt clean.
- **Next:** Integrate the kernel review findings (KernelReview agent running). Then M1's property tests and OpenTheory trace, and T3 (Formula of Humanity).
- **Blockers / risks:** T2.3 is a real cost. Kantians who need circumstances to matter beyond efficacy need a reason-based canonicalization, and that needs an attitude model (T4/T5).

## 2026-12-01: Kernel property tests; M2 core notation (`canon-syntax`)
- **Who:** omp agent (claude-opus-5-5)
- **Did:**
  - `crates/kernel/tests/properties.rs`: deterministic fuzzing of 4,000 random rule applications, checking invariant I1 on every theorem produced, plus α-invariance, ordering consistency and `INST` round trips. No new dependencies.
  - `crates/syntax`:
    - Core notation (ADR 0007, layer 2). `(x : ty)` is always a free variable and `(c :: ty)` a constant instance. Bare names are bound variables or monomorphic constants.
    - An infix/prefix/binder notation table, with polymorphic instances inferred from argument types.
    - Capture is rejected at parse time, and the printer renames binders to avoid clashes with enclosing binders, free variables, constants and symbols.
  - The showcase's core-notation line now uses the real syntax.
- **Evidence:** `cargo test --workspace`: 19 kernel rule + 3 kernel property + 6 T1 + 3 T2 + 3 syntax tests pass. The syntax round-trip test asserts `parse(print(t)) == t` and stable re-printing on 3,000 random terms, and that more than 100 of them needed binder renaming and more than 500 used polymorphic notation. clippy and fmt clean.
- **Next:** Integrate the kernel review findings. Then the M2 bool library (connectives and quantifiers from equality, plus derived rules).
- **Blockers / risks:** None.

## 2026-12-01: Independent kernel review: no soundness bug; robustness fixes (ADR 0011)
- **Who:** omp agent (claude-opus-5-5); review by an independent `reviewer` subagent (claude-opus-5-5)
- **Did:**
  - The reviewer tried 12 attack vectors with PoC code (record: `docs/kernel/reviews/2026-12-01.md`). No false theorem and no under-reported premises.
  - Fixed:
    - (R1/R2) Type constructors are bounded, and a term node's depth includes its type's depth.
    - (R3) Every kernel traversal is memoized on node identity, including term and type comparison.
    - (S1) ADR 0011 supersedes 0005's explicit-stack clause.
    - (S2) The missing must-fail tests, including `ForeignTheorem` for every rule.
    - (Nit) The spec's hashing claim.
  - API change: `Type::app`, `Type::fun` and `Type::subst` return `Result`. Callers in the syntax crate and tests are updated.
  - The `canon-syntax` parser got a nesting guard (`MAX_NEST`).
- **Evidence:**
  - `crates/kernel/tests/review_2026_12_01.rs` (5 tests) pass:
    - the worst admissible comparison on a 2 MiB stack in debug;
    - `deep_type(MAX_DEPTH + 1)` refused;
    - 2⁴⁰-node shared trees through `refl`/`trans`/`inst`/`assume`/`abs`/`inst_type` in about 0.03 s (the reviewer measured 10.9 s at 2²⁴ before the fix).
  - All workspace tests pass: 19 + 3 + 5 kernel, 6 + 3 lab, 3 syntax. clippy and fmt clean. Kernel at 893 of 2,000 lines.
- **Next:** The M2 bool library. The OpenTheory trace (M1's last item) waits until there is a library to export.
- **Blockers / risks:** Comparing two distinct, structurally equal terms allocates a memo set per call. That's fine for now. Watch it if hypothesis sets grow large.

## 2026-12-01: M2 bool library (`canon-logic`)
- **Who:** omp agent (claude-opus-5-5)
- **Did:**
  - `crates/logic` defines `T`, `/\`, `==>`, `!`, `?`, `\/`, `F`, `~` from equality through `new_basic_definition`, following HOL Light `bool.ml`, with no postulates. Notation is registered with the core notation.
  - Derived rules: SYM, AP_TERM, AP_THM, head beta, unfold, TRUTH, EQT_INTRO/ELIM, PROVE_HYP, CONJ, CONJUNCT1/2, MP, DISCH, `generalize` (GEN), SPEC.
  - Showcase tags updated: the core-notation premise parses as written, and premise reporting works in the kernel.
- **Evidence:** `crates/logic/tests/bool.rs`, 5 tests pass:
  - every definition has no hypotheses and no postulates, and `⊢ T` has none either;
  - CONJ/CONJUNCT, MP/DISCH (hypotheses discharged correctly), GEN/SPEC, and the kernel refusing GEN over a variable free in a hypothesis;
  - end to end: from the showcase premises Hi and Trust, `⊢ forbidden_adopt fp` with exactly {Hi, Trust} as hypotheses (an unused premise is absent) and no postulates.
  - clippy and fmt clean.
- **Next:** Rules for `?`/`\/`/`~`, then M3 (audit, finite-model countermodels), building toward kernel re-proofs of T1/T2 (M6).
- **Blockers / risks:** None.

## 2026-12-01: Rules for ∃, ∨, ¬, F
- **Who:** omp agent (claude-opus-5-5)
- **Did:** `canon-logic` gained EXISTS, CHOOSE, DISJ1, DISJ2, DISJ_CASES, NOT_INTRO, NOT_ELIM and CONTR, with fresh-variable selection for the bound `q`/`r` in the definitions.
- **Evidence:** `crates/logic/tests/connectives.rs`, 3 tests pass, each checking the exact conclusion *and* hypothesis set:
  - `⊢ ? x. x`; CHOOSE discharging the witness assumption;
  - `{p \/ q} ⊢ q \/ p`;
  - `{~p, p} ⊢ F` and ex falso with the same two premises;
  - `not_intro` and `not_elim` as inverses.
  - Workspace tests, clippy and fmt green.
- **Next:** The classical postulates (ETA, SELECT, INFINITY) as *tracked* postulates, and excluded middle. Then M3: the audit and finite-model countermodels certified by the kernel (ADR 0006), which is the path to kernel re-proofs of T1/T2.
- **Blockers / risks:** None.

## 2026-12-02: Classical postulate, certified evaluator, and kernel-certified countermodels (M2/M3)
- **Who:** omp agent (claude-opus-5-5)
- **Did:**
  - ADR 0012: classical logic is the named postulate `EXCLUDED_MIDDLE` (`! p. p \/ ~p`), added by `Logic::new_classical()`. Excluded middle is not derived from `ETA_AX`/`SELECT_AX`, so a report says "needs classical logic", not "needs choice". `Logic::new()` stays intuitionistic. `docs/kernel/spec.md` §5 lists the new postulate. The kernel did not change.
  - `crates/logic/src/classical.rs`: `excluded_middle`, `ccontr`, `bool_cases`, `eqf_intro`/`eqf_elim`, and `eval`, which proves `⊢ φ = T` or `⊢ φ = F` for closed formulas over T, F, ~, /\, \/, ==>, boolean =, `!`/`?` over bool, and beta-redexes. `konst` and `mk_binop` are now public.
  - New crate `crates/audit` (`canon-audit`): `consistency`, `countermodel`, `necessity`. The untrusted search instantiates every sort with `bool` and every parameter with a value, then evaluates the formulas. The kernel then certifies the model: `⊢ qθ` for each premise and `⊢ ~Cθ` for the claim. Function values are emitted as truth tables in disjunctive normal form, so they contain no redexes.
  - Bug found and fixed in `canon-logic`: `head_beta` kept reducing after it reached the promised instance. As a result, `conjunct1`, `disch` and `spec` failed (`Kernel(Mismatch)`) whenever a component was itself a beta-redex. Countermodel certification exposed it, because instantiated premises contain redexes such as `(\x0. F) fp`. `head_beta` now contracts exactly the redexes on the application spine; `conjunct` does its one extra step explicitly. Regression test: `connectives.rs::redex_components_are_not_reduced`.
  - The first `eval` overflowed the stack. `forall_bool`/`exists_bool` built `rhs = t` instead of `t = rhs` (wrong `deduct_antisym` argument order), so `eval` recursed on its own input. Fixed.
  - Syntax: `=` now has precedence 40, above every connective, as in ordinary mathematics (`x = T \/ x = F`). Round trips and all logic tests still pass.
  - `Cargo.toml`: dev/test builds compile `canon-kernel`, `canon-logic` and `canon-audit` at `opt-level = 2`. Derived proofs are large, and the classical tests took minutes unoptimized.
  - Showcase §7: the consistency, necessity and negative-control lines are tagged as working on core notation, with the countermodel the audit actually produced.
- **Evidence:** `cargo fmt --all --check`: ok. `cargo clippy --workspace --all-targets -- -D warnings`: ok. `cargo test --workspace`: all green, with new tests `logic/tests/classical.rs` (3, including 300 random closed formulas checked against direct evaluation) and `audit/tests/kant.rs` (4: derivation, per-premise necessity with hypothesis-free certificates, consistency witness, negative control), plus `connectives.rs` (now 4). `scripts/kernel-budget.sh`: 893/2000. T1/T2 report diffs: identical. Observed countermodel for "Trust is needed": `fp := T, passes := \x0. x0, forbidden := \x0. ~ x0`; the certificate for Hi uses `EXCLUDED_MIDDLE`, and the one for `~T1` uses no postulate.
- **Next:** M2 definitional package for finite enumerated types, so the audit can use domains larger than 2 (many T1 countermodels need 3+ maxims). Then the premise report and the `canon check` CLI.
- **Blockers / risks:** "Not shown necessary" is bounded evidence (domain 2, at most 2^22 assignments). The search is brute force; the SAT backend is still to do. Parameters must have types built from sorts and `bool` with `->`.

## 2026-12-03: Finite enumerated types; audit over domains of any size
- **Who:** omp agent (claude-opus-5-5)
- **Did:**
  - `crates/logic/src/finite.rs`: `Logic::new_enum(name, ctors)` defines an enumerated type conservatively. Constructor `ci` is `abs ri`, where `ri` is the predicate on `bool^k` true exactly at `i`'s bit pattern, and the subset predicate is `\r. r = r0 \/ …`. The package proves exhaustiveness (`cases: ⊢ ! x. x = c0 \/ …`) and pairwise distinctness (`distinct`, proved once at definition time) with no hypotheses and no postulates. All names are checked before the theory is touched, so a failed declaration declares nothing. It also adds n-ary `/\`/`\/` helpers.
  - `eval` generalized: `=` on enumerated types, and `!`/`?` over any finite type (one shared `quant_conv`). Quantifiers over enums need no postulate. Only quantifiers over bool use `EXCLUDED_MIDDLE`.
  - `canon-audit` rewritten for finite domains. Sorts are instantiated with `dom1`, `dom2`, … (smallest first, up to a caller-given maximum). Parameters may be individuals or predicates and relations over sorts and bool. Results are `Outcome::{Model, NoModel{searched_up_to}}` and `Necessity::{Needed, NotShownNecessary{searched_up_to}}`, so bounded evidence states its bound. Functions into a sort are refused with `Unsupported`, never mishandled.
  - With enumerated domains, the Kant-shaped certificates (`Hi`, `~T1`) no longer use any postulate. The showcase echo was updated with the observed countermodel.
- **Evidence:** `logic/tests/finite.rs` (5): exact theorems and distinctness for a 3-element type; sizes 1–5 (exactly n elements: `? x. ! y. x = y` is T only for n = 1); enum quantifiers report no postulate while bool ones report `EXCLUDED_MIDDLE`; 5 bad declarations fail with `NameInUse` and leave the name free; 150 random formulas over a 3-element type agree with direct evaluation. `audit/tests/kant.rs` (6): includes a countermodel that needs 3 elements (none at ≤ 2, reported `searched_up_to: 2`), a strict-order relation, and refusal of functions into a sort. Pre-push checks: see the commit; all green.
- **Next:** Functions into sorts in models (a conditional on enumerated types, or proving `abs (\bits. φ[c]) = cj` via ABS with case analysis), then the premise report and the `canon check` CLI (M2), then SAT-backed search and MUS-based minimization (M3).
- **Blockers / risks:** Brute force grows fast: a binary relation over 3 elements is 512 values per parameter, and the cap is 2^22 assignments per size. Every sort shares one domain size.

## 2026-12-03: Premise report with certified minimality (M3)
- **Who:** omp agent (claude-opus-5-5)
- **Did:** `canon_audit::report(l, th, premises, max_domain)` and `Report` (with `Display`). It lists the declared premises the theorem used (from the kernel's exact hypothesis set), the hypotheses nobody declared, the postulates, a certified consistency witness for the used set, and a per-premise necessity verdict. `Report::minimal()` holds when every used premise has a certified countermodel. Entailment is monotone, so the used set is then minimal among *all* its subsets, not just under single removal. That is the minimal-premise-set guarantee AGENTS.md §4 asks for, without a subset search. Showcase §7: "Report premises" and "Minimize premises" are tagged as working on core notation.
- **Evidence:** `audit/tests/kant.rs::premise_report_finds_the_minimal_set_and_flags_undeclared_assumptions`. On the Kant-shaped theorem the report says "Rests on: Hi, Trust", "Undeclared assumptions: none", "Postulates: none", gives a certified 1-element model, and ends "Minimal: yes, every premise is needed." With only Hi declared, Trust is reported as undeclared. Full pre-push checks are green (see the commit).
- **Next:** The `canon check` CLI that prints this report per theorem (M2). Functions into sorts in models. SAT-backed search.
- **Blockers / risks:** When some premise is only "not shown necessary", minimality is not established, and finding a smaller set would need a subset search (MUS, M3 open item).

## 2026-12-03: Re-scope to general argument auditing; fatalism case; T6 exploration parked
- **Who:** omp agent (claude-opus-5-5), with the user
- **Did:**
  - The user asked to stop focusing on proving Kant and to work on formalizing reasoning broadly. ADR 0013 makes Canon a general language for auditing arguments. A corpus track (C) of short arguments replaces the single Kant target. Kant (K0, M6–M9, theory track) is parked as one case study. README, ROADMAP (current focus, track C, parked markers) and the ADR index are updated.
  - C1, theological fatalism (`crates/audit/examples/fatalism.rs`, `tests/fatalism.rs`). Worlds are a sort and "must" is quantification over accessible worlds, encoded by hand in core notation. Reading A, □(K→S), is refuted by a kernel-certified 2-world countermodel, and none exists with 1 world. Reading B, K→□S, is proved by modus ponens; its report says "Rests on: LinkB, Know. Not used: Truth. Minimal: yes". No kernel or audit change was needed.
  - `Report` gained `unused`, printed as "Not used: …". Showcase echo updated.
  - T6 (exploratory, lab): a SAT engine (`crates/lab/src/t6.rs`, dependency `varisat` in the lab crate only) that quantifies over all principles on a universe of 2,464 structures. It finds every minimal unsatisfiable axiom set and minimizes structures to a base case. Findings are in `docs/theory/T6-axiomatic-landscape.md`: all 21 minimal impossibilities have 1-structure base cases (a shallow landscape, so the T1/T2 model is too local); T2.1 needs only BroadPermit; and {WeakExh, Compossible} is unsatisfiable. The multi-agent "universal legislation" idea reduces to Dietrich & List's 2007 quota-rule theorem, so its mathematics is known. It is recorded as a parked idea.
- **Evidence:** `cargo run --release -p canon-audit --example fatalism` printed the countermodel (worlds dom2_0/dom2_1, r = {(0,1)}, k = s = {0}) and the reading-B report above. `cargo test -p canon-audit`: 2 + 7 tests pass. `cargo run --release -p canon-lab --bin t6_explore small`: 21 minimal impossibilities in 6.6 s. Full pre-push checks: see the commit.
- **Next:** automation (tautology checker, small first-order search), then the `canon check` CLI over core notation, then C2–C5.
- **Blockers / risks:** None. The modal encoding is hand-written until M4. Brute-force model search limits countermodels to small domains.

## 2026-12-03: Automation, `canon check`, report fixes, and the first experiments (X2–X4)
- **Who:** omp agent (claude-opus-5-5), with five subagents (three research surveys, two experiments)
- **Did:**
  - User direction: run research and engineering in parallel, and treat research as *hypothesis testing of new systems* as well as literature review. Added `docs/experiments/README.md` (the prediction is registered before the run; refuted results are results) and a pointer in AGENTS.md.
  - Automation (`crates/logic/src/auto.rs`, `intuit.rs`):
    - `taut`: atoms abstracted, then a native truth table, then a kernel proof by case splits.
    - `prove`: Gilmore-style ground instantiation, with search and premise minimization done natively and one kernel proof built for the minimized problem.
    - `prove_intuitionistic`: a G4ip search that builds kernel theorems directly. It is tried first, so reports claim classical logic only when the argument needs it.
  - Parser: a declared free-variable context (`parse_term_with`, `Logic::parse_with`).
  - New crate `crates/cli`, binary `canon`. `canon check file.cn` reads the v0 format (`var`, `premise`, `claim`, `refute`) and prints a premise report, a certified countermodel, or "undecided". The exit status says whether every expectation was met. First corpus file: `examples/corpus/entry.cn`.
  - Report fixes from research 07, which found two real weaknesses:
    - Necessity is now judged relative to *all* declared premises: `Role::{Needed, Replaceable{by}, Undecided}`, and `Report::unique_minimal()`.
    - Consistency is checked on the full declared set, with a WARNING when no model is found.
  - `scripts/ci.sh` is now the single list of checks; CI calls it. It also runs `canon check` on every corpus file.
  - Research: `docs/research/07-argument-audit-prior-art.md` (closest prior art is ACE/RACE for minimal premise subsets and Alloy for cores and instances; Canon's novelty is the combination with kernel certification), `08-argument-corpus.md` (12 arguments with sourced diagnoses and predictions), and `09-proof-automation.md` (LCF automation design and kernel bottlenecks).
  - Experiments: X2 (scope-reading prototype, by a subagent; `crates/lab/src/cnl_proto.rs`), X3 (automation coverage), X4 (intuitionistic-first). X1 (countermodel scaling) is still running.
- **Evidence:**
  - X3: 12/12 valid arguments proved from exactly the needed premises, median 17.8 ms; 6/6 invalid ones rejected in under 0.1 ms.
  - X4: V1–V11 report no postulates and V12 alone reports `EXCLUDED_MIDDLE`, as predicted. The median also fell to 0.8 ms (unpredicted).
  - X2: controls get exactly 1 reading (13/13); literature sentences get 1–8, median 2. With 3 scope bearers there are 6–8 readings, so cap them at 2 per clause.
  - `bash scripts/ci.sh`: all checks passed (including `canon check examples/corpus/entry.cn`, exit 0).
- **Next:** X5, scoring the corpus; the report gaps (alternative supports, minimal inconsistent subsets); equality and existential premises in automation.
- **Blockers / risks:** X2's expected readings were chosen by the same agent that built the prototype, and its emitted formulas were not parsed by `canon-logic`. Brute-force model search remains the scaling risk (X1 pending).

## 2026-12-03: Existential premises, definitions, X1 and X5 results, report upgrades
- **Who:** omp agent (claude-opus-5-5), with subagents X1CountermodelScaling and X5CorpusScoring (experiments) and X2 (follow-up)
- **Did:**
  - X5 (subagent): 8 class-A corpus entries were encoded as `.cn` files and scored against research 08's predictions. **47/51 = 92%** matched (registered threshold 80%), and every countermodel size matched. All 4 mismatches had one cause, existential premises.
  - The prover now handles existential premises. Leading `?` in a premise is opened with a fresh witness and discharged with `choose`, and only premises the plan uses are discharged. After this fix the barber and converse files pass, and X5 is 51/51.
  - Certified inconsistency: when the declared premises have no model, `l.prove(all, F)` names a minimal inconsistent core, and claims resting on that core are flagged as vacuous (`Consistency::{Model, Inconsistent{core, proof}, Unknown}`).
  - Alternative minimal supports: a Reiter hitting-set tree over `Logic::prove` (`canon_audit::supports`). The report prints "Alternative minimal supports…" when there are several (research 07: OWL entailments often have many justifications).
  - Definitions:
    - `Logic::define` creates a kernel definition.
    - `Logic::expand` proves `⊢ t = t'` (definitions unfolded, beta-reduced).
    - `prove` works on the expansion and maps back, and `eval` unfolds definitions, so certificates are about the formulas as written.
    - The report lists "Definitions used".
    - The parser infers instances of polymorphic constants from their arguments, so `must r p w0` needs no annotation.
    - `c1-fatalism-must.cn` reproduces C1 with `must` as a `def`.
  - CLI: `def name := term`; `claim/refute Label from A, B:` for per-claim premise selection (X5 gap 4); consistency is now reported on undecided claims (X5 gap 2).
  - Parser: `! x y : 'a. p` abbreviates nested binders (X5 gap 5).
  - X1 (subagent): **refuted narrowly**. 79/80 target cases ran under 1 s (max 1.16 s); certification dominates, as predicted; the 2^22 cap is hit with 2 relations at size 3, and 12/74 invalid arguments got no countermodel because of it. Follow-up: `Outcome::NoModel` now has `capped_at`, and `canon check` says when the cap stopped the search.
  - X2 follow-up (subagent): all 78 emitted readings parse with `canon-logic` as boolean terms.
- **Evidence:** `cargo test -p canon-logic --test auto` (5 tests, including existential elimination); `cargo test -p canon-audit` (kant 9, fatalism 2); `cargo test -p canon-syntax` (4, including multi-binders); `canon check` exits 0 on all 23 corpus files; `bash scripts/ci.sh` passes (see commit).
- **Next:** SAT-backed model search (X1), equality reasoning, split conjunctive premises, and a modal/deontic `def` library (C4 Chisholm).
- **Blockers / risks:** support enumeration and "replaceable" are complete only relative to the prover. Certification cost grows quickly with nested quantifiers (X1).

## 2026-12-03: Blind formalization (X6), readings, equality, conjunct splitting
- **Who:** omp agent (claude-opus-5-5); subagents X6Translator (blind translator), X7SatModelFinder (running), X8Translator (running)
- **Did:**
  - **X6, blind LLM formalization** (`docs/experiments/X6-blind-formalization.md`): a fresh subagent formalized the 8 class-A corpus arguments from plain English stripped of diagnostic hints (`x6/arguments.md`).
    - All 8 files parsed first time (0 syntax fixes).
    - Canon matched the sourced diagnoses on **4/8** at run time. The prediction was ≥ 5 with refutation below 4, so it is partially supported.
    - The misses were silent interpretive choices: A3 equivocation, A6 the closed-world reading of an exception (the countermodel *exposes* the hidden assumption), and A7 scope. The fourth miss (A4) was a prover gap.
    - Unexpectedly, the translator did *not* repair the enthymeme (A2).
    - Canon also showed that the sorites conclusion follows by reductio from a consistent subset (A5), not vacuously.
  - Prover: universals inside conjunctive premises are now instantiated (premises split into conjunct paths; hypotheses stay the original premises). This fixes X6/A4: certified inconsistency and a vacuous flag.
  - Prover: **equality**. Ground substitution lemmas `s = t ==> a ==> a[t/s]` and symmetry lemmas, iterated up to 3 rounds and minimized like premise instances. Each kept lemma is proved by `ap_term` on an abstraction plus beta. No postulate is used.
  - CLI: **readings**. `premise L [R]` belongs to reading R; untagged goals are checked under every reading; `question` goals carry no expectation; Canon prints INTERPRETATION-SENSITIVE when verdicts differ. `examples/corpus/c1-fatalism-readings.cn` shows reading A refuted (2-world countermodel) and reading B following from `Link[B]`.
  - X8 pre-registered: will a fresh blind translator that must declare readings recover A3, A6 and A7?
- **Evidence:** `cargo test -p canon-logic --test auto` passes (7 tests, including equality and conjunctive universals); `cargo test -p canon-cli` passes; `canon check` exits 0 on all 25 corpus files; clippy and fmt are clean for logic, cli and syntax.
- **Next:** score X8; integrate X7 (SAT model search); quantifiers under implications.
- **Blockers / risks:** X6 shows that fidelity failures are invisible unless the translator declares readings. Whether it does so reliably is X8's question.

## 2026-12-03: X7 SAT model search, X8 readings recover diagnoses, X9 redundancy refuted
- **Who:** omp agent (claude-opus-5-5); subagents X7SatModelFinder, X8Translator, X9T1–T3 (blind translators)
- **Did:**
  - **X7 (supported):** `canon-audit` now finds models with a SAT solver. Formulas are grounded over the domain into propositional logic (one-hot individuals, a table variable per relation entry, Tseitin gates), solved with varisat, decoded, and **certified by the kernel exactly as before**. Brute force is removed.
    - 12/12 countermodels that brute force missed are now found and certified (38–605 ms).
    - 103/103 X1 target cases run under 1 s; 0 of 213 cases hit the cap (X1: 55/176).
    - No disagreement with brute force on the 34 comparable cases.
    - The cap is now on ground propositional variables: renamed `MAX_GROUND_VARS`, and the CLI message reworded.
  - **X8 (supported):** a fresh blind translator told to declare readings recovered A6 (closed-world exception) and A7 (scope) as INTERPRETATION-SENSITIVE, and surfaced A2's hidden premise as a reading. A3 was flagged for a different ambiguity than the sourced equivocation. One regression (A4): "shave themselves" was flattened into an unrelated predicate, a loss of logical form that no reading catches.
  - **X9 (refuted):** three same-model blind translations agreed on *every* argument, including three unanimous wrong verdicts (A3, A6, A7). Interpretive errors are correlated, so redundant translation by one model is not a fidelity signal. Together with X8: eliciting readings beats redundancy.
  - Showcase §8 now points to readings as the working core-notation form of "ambiguity is an error".
- **Evidence:** `bash scripts/ci.sh` passes (all tests, clippy, fmt, corpus); X7 tables in `docs/experiments/X7-sat-model-finder.md`; X9 scored by `docs/experiments/x9/score.py`, which was written before the data.
- **Next:** reading-elicitation protocol and a cross-model-family translator test; structure-preservation checks (loss of logical form); quantifiers under implications.
- **Blockers / risks:** subagent API rate limits interrupted two X9 translators (disclosed in X9); varisat has no effort limit (X7 open item).

## 2026-12-03: Canon finds hidden assumptions and unnoticed readings itself (X10, X11)
- **Who:** omp agent (claude-opus-5-5); subagents ReadingGenerator (`readings.rs`), EnthymemeScout (research 10)
- **Why:** the user asked what valid-seeming arguments formal tools cannot verify, and asked for useful advances. I chose fidelity: hidden premises and silent readings are the most common real defects, and X9 showed redundant translation does not catch them.
- **Did:**
  - `crates/audit/src/bridges.rs`: certified bridge premises. Candidates are predicate rules, propositional rules, facts and pairs of facts. A bridge is kept only if the kernel proves the claim with it and the premises plus it have a certified model. Ranking: the number of stated premises the proof uses (complete, don't replace).
  - `crates/audit/src/readings.rs`: standard alternative readings. `canon check` now prints certified `AUTO-READINGS` flips and up to 3 bridges per failing goal.
  - Research 10: prior art on enthymeme reconstruction and ambiguity detection. Closest work: Evee (DL 2023), DeepA2 (2022), AWS `TRANSLATION_AMBIGUOUS`. None of the sources opened certify the repair with a kernel and a consistency witness.
  - Showcase §8b.
- **Results:**
  - X10 **supported**: A6 and A7 recovered 6/6 where all X9 translators missed them; spurious flags 4/12, all converse-on-proved. A corpus measurement showed converse flags fire on 23/27 proved claims, so they are now suppressed on proved claims (post hoc, disclosed).
  - X11 v1 **refuted** (3/9: ranking replaced the argument instead of completing it). X11b v2 **supported** on held-out files (6/9).
- **Evidence:** `cargo test -p canon-audit --test bridges --test readings` (3 + 7 pass); `bash scripts/ci.sh` passes.
- **Next:** a fresh test set for X10 precision; bridge relevance (distractor predicates); equivocation; quantifiers under implications.
- **Blockers / risks:** bridge relevance is not a logical property. Irrelevant certified bridges (`excl ==> ~tall`) rank second in A6.

## 2026-12-03: Readable output, and no subject-emptying bridges
- **Who:** omp agent (claude-opus-5-5)
- **Did:**
  - **Bridge fix:** for a claim "every A is B", a bridge must leave room for some A to exist. This is enforced as `?x. A x` in the certified model. The bug, found while explaining an example: `!x. detainee x ==> lawful x` was the top suggestion for the POW argument; beside "no detainee is lawful" it makes the claim vacuously true. New test `subject_emptying_bridge_rejected`.
  - **Readable output:** `print_term_plain` / `Logic::print_plain` (no type annotations). Model values print as sets (`pow := {dom1_0}`, `r := {(dom1_0, dom1_0)}`). There is no "0 element(s)" for propositional countermodels. The annotated printer is unchanged for round-tripping.
- **Evidence:** `bash scripts/ci.sh` passes. The one updated assertion (`kant.rs`) pinned the old printed form of an undeclared assumption.
- **Next:** English verbalizer (in progress), real-argument test set X12 (collection in progress).

## 2026-12-03: Controlled English v0: English in, English out (ADR 0014)
- **Who:** omp agent (claude-opus-5-5); subagents Verbalizer (`crates/logic/src/english.rs`) and EnglishParser (`crates/english`)
- **Why:** the user could not read core notation, and asked three times what the output meant. A front end is mostly engineering. The research question (fidelity on free text) is X12.
- **Did:**
  - **ADR 0014:**
    - one lexicon (`gloss symbol: phrase`) drives both directions;
    - English premises and claims are quoted, and each is echoed as the formula Canon understood;
    - an ambiguous sentence is an error that lists every reading in English and as a formula;
    - the parser is untrusted and outside the kernel.
  - **Verbalizer** `canon_logic::english::english`. Example: `! x. detainee x ==> ~ lawful x` prints "No detainee is a lawful combatant." It never prints an ambiguous form ("Every N is not …", "Some N is not …").
  - **Parser** `canon_english::parse_sentence`, covering the v0 fragment (see ROADMAP M5). A round-trip test checks that the verbalizer's output parses back to the same term or a kernel-equivalent one; the gaps are pinned in tests.
  - **CLI:** `gloss` statements, quoted English bodies, and English lines under claims, suggested assumptions and alternative readings. Two new tests, including ambiguity as an error. Corpus `e9-english-pow.cn` is written entirely in English; pasting Canon's suggested assumption back in proves the claim.
  - **X12 pre-registered** (real arguments with published critiques), with a translator protocol. Collection is in progress.
- **Evidence:** `bash scripts/ci.sh` passes; `cargo test -p canon-english` and `-p canon-logic --test english` pass.
- **Found:** a prover gap. `prove` cannot derive the two universals from `!x. P x = Q x` (ROADMAP Next 3).
- **Next:** X12 collection, then blind formalization, judging and scoring.

## 2026-12-03: Prover: conjunctive goals of universals
- **Who:** omp agent (claude-opus-5-5)
- **Did:** `Logic::prove` now proves a conjunctive goal the direct search misses conjunct by conjunct, so each conjunct gets its own universal stripping. It then drops any premise the whole proof does not need. This closes the gap the English round trip found: `!x. P x = Q x ⊢ (!x. P x ==> Q x) /\ (!x. Q x ==> P x)`.
- **Evidence:** new test `conjunctive_goals_of_universals_are_proved` (exact hypotheses, plus a negative case). The pinned gap test in `crates/english/tests/roundtrip.rs` became `biconditionals_round_trip_up_to_equivalence`. `bash scripts/ci.sh` passes.

## 2026-12-03: X12 real-argument test: supported with qualifications (session end)
- **Who:** omp agent (claude-opus-5-5); subagents RealArguments (collection), X12Translator (blind), X12Judge (blind)
- **Did:**
  - Collected 30 real arguments, each with a published critique; both URLs were fetched and the quotes machine-checked (`x12/arguments.md`).
  - Extracted the excerpts mechanically for a blind translator (`x12/excerpts.md`, `x12/formal/`).
  - Built the harness (`x12/packets.py`), scored all 30 myself (`scores-main.tsv`), then had a blind judge score them (`judge.tsv`); `score.py` computes the predictions.
- **Results:**
  - Gap categories hit-or-partial: 60% (judge) / 47% (main), against a refutation line of 25%. Equivocation 0/3, as predicted.
  - Controls were quiet only 25% (P5 failed): all 5 sound controls "do not follow" as formalized.
  - 80% of bridges are "premise ⇒ conclusion" links.
  - Automatic readings fired 0/30. Details in `docs/experiments/X12-real-arguments.md`.
- **Next (resume here):**
  - Rank certified bridges by contestedness, outside the trusted path (ROADMAP Next 1).
  - Elicit ambiguity at translation time.
  - Then the remaining ROADMAP items.
- **State:** all work committed and pushed; CI green at the time of push; no subagents running.

## 2026-12-04: X13/X13b contestedness filtering refuted; the step and `background` kept
- **Who:** omp agent (claude-opus-5-5); blind raters X13RaterA/B and X13bRaterA/B
- **Did:**
  - **X13** (pre-registered): blind raters labelled each certified bridge granted/contested. 37/40 were contested, controls stayed 25% quiet: **refuted**. Diagnosis: single-premise bridges overstate.
  - **X13b** (registered before implementation; not held-out): rate the step the argument takes instead. Controls 33% quiet (line 40%): **refuted**. The raters' reasons show why: sound real arguments are inductive or evaluative, so their deductive step is rightly contested. No filter over deductive bridges can quiet them without hiding flaws. I stopped before a third rubric to avoid forking paths.
  - **Kept:**
    - `bridges::step`; the CLI prints "The step the argument takes" (certified like a bridge) before the localized bridges and drops a bridge equal to it.
    - `background L: ...` premises (granted, marked `(background)` in reports).
    - CLI test `background_premises_are_granted_and_marked`, corpus `e10-snow-background.cn`, showcase §8c.
- **Evidence:** `x13/score.py` output in `docs/experiments/X13-contested-bridges.md`. The X13 packets reproduce exactly after the CLI change (`bridges.tsv` diff empty). `bash scripts/ci.sh` passes.
- **Next (resume here):** a defeasible/strength layer, ROADMAP M10 (argumentation) and probability coherence. This is how Canon could distinguish Snow's strong inductive step from Inhofe's weak one. Before building, survey existing structured-argumentation tooling (ASPIC+, Carneades) for a certified strict core.

## 2026-12-04: Defeasible layer v1 (ADR 0015): rules, exceptions, objections, grounded semantics
- **Who:** omp agent (claude-opus-5-5); subagents ArgueEngine (`crates/argue`), SchemeScout (research 11)
- **Why:** X13b showed that good real arguments are defeasible. A deductive checker cannot tell Snow's strong inductive step from Inhofe's weak one; critical questions can.
- **Did:**
  - **ADR 0015.** Flat ABA over kernel theorems:
    - every attackable item is gated by an assumption atom `ok(a)`;
    - exceptions are strict undercutters `E ==> ~ok(R)`;
    - rebuttal and undermining come from classical contraposition;
    - every argument and every attack edge is a kernel theorem;
    - semantics are grounded, with no preferences yet.
  - **`crates/argue`** (untrusted): `assess`, `explain`, standing exceptions and exceptions answered by stated material. 9 tests: Tweety, Nixon (undecided), reinstatement, strict entailment, inconsistent background, unknown rule, Snow vs Inhofe, premise answers exception.
  - **`canon check`:** `rule`, `unless`, `objection`, `defend` (expects accepted), `assess`. Deductive goals ignore defeasible material; a test checks this isolation. Corpus `e11-snow-inhofe-defeasible.cn`: Snow accepted ("Exceptions answered: Comparison#1 by Comparable, Mixing"), Inhofe rejected (the exception is proved from background `OneCity`).
  - **Research 11:** sourced critical-question lists. Walton, Reed & Macagno's text was verified for 3 schemes; Song et al. (2014) for the sample, causal and policy categories; Hample & Dai for generalization. The rest are marked unverified.
- **Evidence:** `bash scripts/ci.sh` passes; `cargo test -p canon-argue` 9/9; CLI tests 7/7.
- **Next:** a scheme library from research 11 (sourced CQs only), then X14: blind defeasible formalization of the X12 arguments with that library, scored against the critics.

## 2026-12-04: X14 (sourced critical questions) refuted: nobody answers the questions
- **Who:** omp agent (claude-opus-5-5); subagents X14Translator (blind), X14Judge (blind)
- **Did:**
  - Wrote a scheme library from the verified critical-question lists only (`x14/schemes.md`).
  - Wrote a translator protocol; a blind translator produced defeasible formalizations of the 30 X12 arguments.
  - The CLI now prints the English of every exception a defeasible report names.
  - Built the harness (`x14/packets.py`) and scoring (`x14/score.py`); I scored first, then a blind judge.
- **Result:**
  - Controls accepted 12/12, but gap arguments matched only 22% (judge) / 28% (main); the refutation line was 30%. 0 defeats, and 29/30 accepted.
  - The translator used no background and answered only 8 questions, so every open question was presumed favourable.
  - X12–X14 together: Canon structures and certifies the evaluation but does not supply the answers to critical questions.
- **Evidence:** `x14/score.py` output in `docs/experiments/X14-schemes-critical-questions.md`; `bash scripts/ci.sh` passes.
- **Next (resume here):** X15, an explicit objector role (blind to critiques) that answers open critical questions as checkable `objection`s; register before running.

## 2026-12-04: X15 objector: first discrimination; CLI warns about material after the last goal
- **Who:** omp agent (claude-opus-5-5); subagents X15Objector (blind to critiques), X15Judge (blind)
- **Did:**
  - Pre-registered X15. An objector appended `objection`s to the X14 formalizations, answering open critical questions or disputing stated premises, each with a reason.
  - Built the harness (`x15/packets.py`, which checks that the objector only appended) and scoring (`x15/score.py`). I scored first, then the blind judge.
  - Disclosed deviation: the objections were appended after the `assess` goal, so the harness moves the goal to the end.
  - `canon check` now warns about declarations after every goal (new CLI test).
- **Result:**
  - Sound arguments 5/5 accepted; the others 76% rejected or undecided; median 1 objection.
  - Gap match: judge 50% / main 61% yes-or-partly; outright yes 22% / 39% (the registered 33% fails on the judge's scoring).
  - Supported with caveats: likely recall bias on famous arguments, the same data as X12–X14, and the same model family.
- **Evidence:** `x15/score.py` output in `docs/experiments/X15-objector.md`; CLI tests 8/8; `bash scripts/ci.sh` passes.
- **Next (resume here):** X16, the objector on arguments that cannot be in training data, to test recall bias; then defender replies and preferences.

## 2026-12-04: X16 supported: the objector pipeline works on unfamiliar arguments; engine atom-cap bug fixed
- **Who:** omp agent (claude-opus-5-5); subagents X16Generator, X16Translator, X16Objector, X16Judge (all blind to the key except the generator); ArgueEngine (fix)
- **Did:**
  - Pre-registered X16. 24 freshly written arguments: 8 sound, 16 with one planted flaw (key held back).
  - Ran the X14 translator protocol and the X15 objector protocol, with objections now placed before the goal.
  - Built the harness (`x16/packets.py`: snapshot, insert-only check) and scoring.
  - **Engine fix:** every argument search received all exception clauses, which exceeded `Logic::prove`'s 20-atom cap ("No argument for the claim" on U10/U18). Now only relevant clauses are passed; regression test `many_exceptions_many_answers`.
- **Result:**
  - Sound 8/8 accepted; flawed 14/16 rejected or undecided.
  - The planted weakness was named in 10/16 (judge) or 14/16 (main). The difference comes from scheme-library slots: base rate, transposed conditional and equivocation have no sourced critical question.
  - Recall test: X15's match rate was not mainly recall.
  - Caveats: synthetic flaws, same model family.
- **Evidence:** `x16/score.py` output in `docs/experiments/X16-unfamiliar-arguments.md`; `bash scripts/ci.sh` passes.
- **Next (resume here):**
  - Objection vocabulary: free glossed objections, plus sourced statistical critical questions.
  - Defender replies and preferences.
  - A messy real-argument test with an objector from a different model family.

## 2026-12-04: Undercutting objections (`objection L against R: E`)
- **Who:** omp agent (claude-opus-5-5)
- **Did:** `canon check` accepts `objection L against R: E`, sugar for `objection L: E` plus `unless R: E`, so an objector can undercut a rule with its own vocabulary (X16 lesson). The undercut stands or falls with `L`. ADR 0015 amendment. CLI test `undercutting_objections_and_replies`: the objection rejects; a background fact undermines the objection and reinstates the rule; an unknown rule is an error.
- **Evidence:** CLI tests 9/9; `bash scripts/ci.sh` passes.
- **Next (resume here):** sourced statistical critical questions; preferences (so undermining a premise can reject); a messy real-argument test with a defender role and, if possible, a non-Anthropic objector.

## 2026-12-04: Preferences in the defeasible layer (ABA+)
- **Who:** omp agent (claude-opus-5-5); subagent ArgueEngine
- **Did:**
  - `prefer A over B` in `canon check`; `Theory.preferences`, `Assessment.reversed`, and the errors `UnknownPreference` / `CyclicPreference` in `canon-argue`.
  - Semantics are faithful ABA+: an attack is reversed iff the attacker's minimal assumption set has a member strictly weaker than the victim.
  - The engine's first draft added an extra reversal rule to make a Nixon test pass. I had it reverted, because invented preference semantics risk the rationality postulates (research 04). Instead the test's facts became `background` axioms, under which faithful ABA+ resolves Nixon.
  - ADR 0015 amendment; showcase §9 tag.
- **Evidence:**
  - `canon-argue` 13 tests: premise vs objection undecided, accepted or rejected by preference; Nixon resolved; errors.
  - CLI test `preferences_resolve_premise_objections`; CLI 10/10.
  - `bash scripts/ci.sh` passes.
- **Next (resume here):**
  - A messy real-argument experiment with objector and defender roles (and, if possible, an objector from another model family).
  - Sourced statistical critical questions.

## 2026-12-04: X17 messy real arguments (r/changemyview), refuted on specificity
- **Who:** omp agent (claude-opus-5-5); subagents X17Translator, X17Objector, X17Defender (all blind to the replies), X17Judge (blind to which reply won)
- **Data:** Tan et al. (2016) "Winning Arguments" CMV pair data (heldout). 20 posts sampled with a registered seed. Each comes with the reply that won a delta and a matched reply that did not.
- **Did:**
  - Pre-registered X17.
  - Amended the registration before the objector ran: 7 posts contain later edits that can leak the delta point, so the primary analysis uses the 13 edit-free posts.
  - Ran translator → objector (now allowed `objection L against R`) → defender (answer or concede) → Canon → judge per objection.
  - Built the harness (`x17/harness.py`: staged snapshots, insert-only checks, seeded A/B order) and scoring (`x17/score.py`).
- **Result:**
  - Coverage 46% primary / 50% secondary.
  - Specificity −8 / +5 points: **refuted**. The objections are relevant, standard criticisms, but not specific to what persuaded the poster.
  - Exploratory: the defender answered 4 objections, and all 4 were the persuasive point; only 7/26 conceded ones were.
- **Evidence:** `x17/score.py` output in `docs/experiments/X17-changemyview.md`.
- **Next (resume here):** per-objection reporting (what part of the case each surviving objection removes); evaluate against expert critiques, not persuasion; sourced statistical critical questions.

## 2026-12-04: Per-objection reporting; SAT-based proof search removes a silent wrong-verdict bug
- **Who:** omp agent (claude-opus-5-5); subagent StatCQScout (research 11 addendum)
- **Did:**
  - **Per-objection reporting** in `canon check` defeasible goals:
    - "Lines of support": each argument for the claim, by rule, with what took it out or contests it. Ex falso arguments (an objection plus its denial) are excluded.
    - "Objections, each removed in turn": decisive or not, by re-assessing without each objection.
    - A jointly-decisive line when no single objection decides the outcome.
    - Test `lines_of_support_and_decisive_objections`.
  - **Bug found while building it:** `Logic::prove` returned "no proof" above 20 atoms, so attack searches in larger defeasible files silently found nothing. X17/C07 was accepted with both conceded objections ignored. Search and minimization in `try_plan` now use a SAT check (varisat, now a `canon-logic` dependency; untrusted search, kernel unchanged), so the cap applies only to the kernel proof of the minimized core. Test `many_atoms_with_a_small_relevant_core_are_proved` (30 premises, 3-premise core).
  - **Re-checked earlier experiments:** X15 and X16 statuses are unchanged. X17 had 3 status changes; erratum added, registered metrics unaffected (plus a miscount fixed: 10 rejected before the fix, not 11).
  - **Research 11 addendum:** sourced statistical-reasoning principles (RSS 2001 Sally Clark statement, Gigerenzer & Edwards 2003, ASA 2016, RSS practitioner guide 1).
- **Evidence:** `bash scripts/ci.sh` passes, with the T1/T2 results diffs unchanged; CLI 11/11; logic auto 9/9.
- **Next (resume here):**
  - Scheme library v2 with S8 probabilistic evidence (questions derived from the research 11 addendum, labelled as derived).
  - Evaluate against expert critiques (the X12 set) with the full pipeline (objector, defender, per-objection reports).

## 2026-12-04: X18 full pipeline on expert-critiqued arguments: supported
- **Who:** omp agent (claude-opus-5-5); subagents X18Translator, X18Objector, X18Defender (blind to critiques), X18Judge (blind to categories)
- **Did:**
  - Scheme library v2 (`x18/schemes.md`) adds S8 probabilistic evidence. Its questions are derived from sourced principles (RSS 2001, Gigerenzer & Edwards 2003, ASA 2016) and labelled as derived.
  - Pre-registered X18 and ran translator → objector → defender → Canon (with per-objection reports) → judge on the 30 X12 arguments. Harness `x18/harness.py`, adapted from X17.
- **Result (judge):**
  - Gap 67% yes/partly and 33% yes (X15: 50% / 22%).
  - Statistical items 3/4 yes (X15: 1/4).
  - Sound 4/5; the miss (R20) is a formalization failure.
  - Discrimination +56 points.
  - My stricter scoring: 50% / 28%.
  - Equivocation and ambiguity 0/5.
- **Evidence:** `x18/score.py` output in `docs/experiments/X18-full-pipeline-expert-critiques.md`.
- **Next (resume here):**
  - Equivocation and ambiguity at the objection stage: a sourced verbal-classification scheme, or term-shift questions.
  - Translation quality (R20).
  - A cross-model-family run if any other model becomes available.

## 2026-12-04: Usability v1: plain declarations, `canon questions`, brief reports, tutorial
- **Who:** omp agent (claude-opus-5-5)
- **Why:** every result so far used AI agents in the human roles. The claim is that Canon makes the deciding judgement explicit *for a person*, which needs a workflow a person can follow.
- **Did:**
  - **Plain declarations:** `kind person`, `individual dana of person: Dana`, `property p of person: …`, `relation r of person: …`, `sentence s: …` (var plus gloss in one line; an unknown kind is an error).
  - **`canon questions file.cn`:** for defeasible goals, the verdict and the open critical questions as a checklist in English. Each question comes with the two lines that answer it, yes (`objection Qk: …`) or no (`premise Ak: ~ …`).
  - **Brief defeasible reports by default:** the verdict, open and answered questions (exceptions named with their rule), lines of support, decisive objections and a one-sentence **bottom line**. The argument tree moves behind `--full`. Self-attacking arguments (assumptions that attack each other, e.g. an objection plus its reply) are no longer shown as attackers.
  - **`docs/TUTORIAL.md`:** three steps (does it follow; presumably, unless; objections, replies and preferences), with `examples/tutorial/*.cn`, now run by `scripts/ci.sh`. README status, principles and crate map updated; showcase §1 tag.
- **Evidence:** CLI test `plain_declarations_questions_and_answers` covers the full loop (checklist → paste answer → verdict flips); CLI 12/12; `bash scripts/ci.sh` passes, including the tutorial files.
- **Next (resume here):** the owner tries Canon on 3–5 arguments of their choice (ROADMAP: "First human use"); then translation checks, then equivocation.

## 2026-12-04: Defeasible engine: arguments need consistent assumptions
- **Who:** omp agent (claude-opus-5-5)
- **Why:** formalizing a real debate argument (the 1NC topicality shell in the owner's `T Framework.docx`) exposed contamination. An objection and its reply prove anything together, and that undecided "argument" kept every other item undecided. Answers in the checklist were not credited, and preferences could not settle the clash.
- **Did:**
  - `crates/argue`: arguments with inconsistent assumption sets are dropped (Besnard–Hunter / ASPIC+ classical support condition); open and answered exceptions are computed for undecided claim arguments too. ADR 0015 amended.
  - CLI: `canon questions` and the bottom line list open questions for undecided arguments; the now-dead self-attack filter is removed.
  - Errata in X17 and X18.
- **Evidence:**
  - New test `contradictory_pair_does_not_contaminate` fails on the previous engine (Undec, expected Out) and passes now. argue 14/14, CLI 13/13.
  - Rerun of all stored experiment files: 6/80 verdicts changed (X18 R15; X17 C03, C04, C14, C19, C20), each an unopposed objection or unattacked line that had been shielded. No scored metric changed.
  - `bash scripts/ci.sh` passes.
- **Next:** the owner's own arguments (ROADMAP "First human use"); translation checks.

## 2026-12-04: e12 corrected: the framework premise is the contested claim
- **Who:** omp agent (claude-opus-5-5), after review by the owner
- **Did:**
  - **Owner's review:** e12 had stated "voting affirmative demands proving the resolution true" as a strict premise. But whether the judge should hold the affirmative to the resolution's definitions is what a framework debate decides, so that premise assumed the outcome. Now `binding` (the definitions bind the judge) is the conclusion of the defeasible `Framework` rule, which the counter-interpretation, game-bad and exclusion attack. The definitional core proves only `binding ==> neg_ballot`.
  - **Engine:** a contested exception (one a live argument establishes) is no longer listed as standing. The CLI's open questions now come straight from `standing_exceptions`.
- **Evidence:**
  - e12: `IfBinding` is proved, resting on OneWinner, Affirmative, USfg and Link; `neg_ballot` alone does not follow, and the missing step reported is `~ binding ==> neg_ballot`.
  - The defeasible goal is undecided with 2 open questions. It is accepted when the neg's answers and the TVA preference are given, and rejected because of Exclusion when exclusion is preferred.
  - argue 14/14, CLI 13/13; stored experiment verdicts unchanged since the previous entry; `bash scripts/ci.sh` passes.
- **Lesson:** the formalizer (me) put the disputed claim among the premises. Canon's premise report showed it as needed, but nothing flagged it as contested. Candidate translation check: a premise that an objection or rule in the same file attacks, or that the source text argues for, should not be strict.

## 2026-12-04: Translation checks
- **Who:** omp agent (claude-opus-5-5)
- **Why:** X18 found that translation, not logic, is the bottleneck. R20's sound argument was lost because a rule's supposition was never asserted.
- **Did:** `canon check` now reports four kinds of translation slip:
  - **English echo** of every core-notation premise, rule, objection and exception (`line n: φ reads as: …`; off in `canon questions`).
  - **Dead rules** (`TRANSLATION: rule R can never apply`): the rule's condition (∃-closed for quantified rules) is not entailed by the premises, background and rules, nor by those plus any single consistent objection. Reported only when the kernel-certified model finder exhibits a model of everything stated where the condition fails, so prover incompleteness cannot raise it. Propositional rules list the missing conjuncts in English.
  - **New words:** a failed claim that mentions a symbol no premise mentions.
  - **Idle items:** premises, rules and objections that no proof, argument or answered question uses.
  - Also: the verbalizer capitalizes a sentence starting with the article "a".
- **Evidence:**
  - CLI test `translation_checks`; CLI 14/14, argue 14/14, logic and English tests pass.
  - Over the 80 stored experiment files the dead-rule check fires on exactly 4, each a real gap: x18 R20 (`smoke_not_causal`, the known failure), x15 and x18 R25 (Singer's principle with none of its facts stated), and x18 R28 (`refusal_signals` never stated, a hidden premise; R28 is an invalid-form item).
  - Over the corpus, the new-words and idle notes fire only on deliberate fixtures (`Idle` premises, the barber, `god_exists`, `Rain`) and on e12's three unused definition cards.
  - `bash scripts/ci.sh` passes.
- **Next:** equivocation and ambiguity at the objection stage (ROADMAP). Contested-premise detection stays open: it needs the source text.

## 2026-12-04: Same-meaning presumptions (equivocation, part 1); X19 registered
- **Who:** omp agent (claude-opus-5-5)
- **Did:**
  - **Sources read:** Walton 2000, "New Dialectical Rules for Ambiguity" (Informal Logic 20(3)). Rule 5 (p. 268) is the presumption that a repeated term keeps its meaning; equivocation is each premise being plausible only under a different sense (pp. 264–265). Walton & Macagno 2010, "Defeasible Classifications and Inferences from Definitions" (Informal Logic 30(1)), gives the verbal-classification scheme. Scheme library v3 (`x19/schemes.md`) adds S9 (verbal classification) and E (same meaning), with derived questions labelled as derived.
  - **`canon check`:** for every proof and every line of support still in play, lists the **pivot words**: symbols the argument needs to mean the same in several statements. A word counts when renaming it in one statement alone leaves a kernel-certified countermodel.
  - **`canon questions`:** asks, for each pivot, whether one sense makes all those statements true.
  - **X19 registered** before data, then given a scoring clarification (a P1 hit is the critic's term inside a pivot's phrase), also before data. A separate agent is collecting 20 fresh items.
- **Evidence:** on Walton's own example ("every good law should be obeyed; the law of gravitation is a good law"), Canon lists `law` in Every and GoodLaw, his diagnosis. CLI test `same_meaning_pivots`; `bash scripts/ci.sh` passes. Pivot counts so far: tutorial 02 has 4, e12 6, X18 R03 3.
- **Next:** run X19 when the data is in (translator, Canon, objector arms A and B, judge).

## 2026-12-05: X19 run: same-meaning presumptions vs equivocation
- **Who:** omp agent (claude-opus-5-5); collector, translator, two objectors and judge were separate agents.
- **Did:**
  - Collected 20 fresh items: 10 term-shift, 10 controls. The collector hit a rate limit once and was resumed.
  - Neutralized the excerpt titles and sources before translation; fixed arm B's literal `Ok` labels mechanically. Both deviations are disclosed.
  - Ran translator → two objector arms (A with the pivot list, B without) → blind judge.
- **Evidence (`x19/`, `harness.py score`):**
  - P1 held: the critic's term is among the pivots in 9/10 (judge 10/10); strictly, as a word of its own, 5/10.
  - P2 held: median 4 pivots.
  - P3 not met: arm A 4/10 yes/partly, 0 yes.
  - P4 refuted: A 4/10 = B 4/10.
  - P5: controls A 5/10, B 6/10.
  - Exploratory: every term-shift match in both arms came through S9's definition questions (and S3 analogy for Q18), not through the pivot list.
- **Next:** equivocation part 2 (ROADMAP): an attackable equivocation objection, then a registered S9 test on fresh items. Still waiting on the owner's first use.

## 2026-12-05: Equivocation objections (part 2a)
- **Who:** omp agent (claude-opus-5-5)
- **Why:** X19 showed the objector had no way to raise a same-meaning problem, because Canon's suggestion ("rename and rewrite") is not an insertion. The owner prefers not to run Canon on their own arguments, so "first human use" is dropped from the ROADMAP.
- **Did:**
  - `equivocation O: word in A and B` (ADR 0015 amendment). For defeasible goals, `word` in B becomes `word_in_B`, linked by an attackable rule `Same(word)` that `O` undercuts with `shift_word`. The author replies with `objection D: ~ shift_word`.
  - The same-meaning checklist offers the line, `if not -> equivocation Mk: word in A and B`. `canon check` mentions the form under the pivot list.
  - `pivots` reuses the new `rename` helper.
- **Evidence:**
  - CLI test `equivocation_objection` covers four cases on Walton's "law of gravitation" example: no objection gives accepted, the equivocation gives rejected ("because of O"), adding the reply gives undecided, and `prefer D over O` gives accepted. It also covers three error messages and the checklist line.
  - `bash scripts/ci.sh` passes.
- **Next:** register and run X20, the equivocation form plus S9 on fresh items.

## 2026-12-05: X20 run: equivocation objections
- **Who:** omp agent (claude-opus-5-5); collector, translator, two objectors and judge were separate agents.
- **Evidence (`x20/`, `harness.py score`):**
  - P1 strict recall 5/10: not met, not refuted.
  - P2 held: arm A 6/10 yes/partly, 3 yes.
  - **P3 refuted:** A 6 = B 6.
  - P4 held: 1 equivocation on 10 controls, and controls A 8 vs B 7.
  - P5: the one term-shift equivocation (Q08) flipped accepted → rejected.
  - Deviations: B used memory on control Q16 (judged `no`). The judge re-read every packet in full before scoring, with no change.
- **Conclusion:** across X19 and X20, catches of a shifting word come from S9's definition questions, not from the pivot list or the equivocation form. Equivocation work is closed (ROADMAP).
- **Next:** pick the next ROADMAP priority.

## 2026-12-05: Kind names as types in core notation; ROADMAP focus refreshed
- **Who:** omp agent (claude-opus-5-5)
- **Did:**
  - `canon-syntax` `Notation` gains type abbreviations (`types`, used by the term and type parsers; a real type operator of the same name wins), plus `parse_type_with`. After `kind person`, the CLI lets core notation write `! x : person.` and `var bob : person`.
  - ROADMAP "Current focus" rewritten to match what exists. Next: a language reference with CI-run examples.
- **Evidence:**
  - Six of X20's twenty translations had failed their first parse on exactly this.
  - New tests: syntax `type_abbreviations` and CLI `kind_names_in_core_notation`. Syntax 17/17 and CLI 15/15 pass.
  - Measured: 0/287 stored files give an undecided deductive verdict, so automation is not the bottleneck.

## 2026-12-05: Language reference; `S exactly when S`
- **Who:** omp agent (claude-opus-5-5)
- **Did:**
  - `docs/language/spec.md`: commands and exit codes, lines, vocabulary, premises and goals, core notation (operators, binding, types), the English fragment as a pattern table, the defeasible statements, and a table of report lines.
  - Every `cn` block is a complete file, checked by `scripts/check-spec.sh` (now part of `scripts/ci.sh`).
  - Testing the pattern table found that `S exactly when S` was reserved but never parsed, although the verbalizer prints it. Added to the English parser (left operand a unit, right operand a conjunction), and the known-gap test moved into the round-trip list with compound cases.
  - ADR 0014 amended; README and tutorial link the reference.
- **Evidence:** every listed English pattern parsed in a scratch file; `check-spec.sh` checks 5 examples; English tests pass; `bash scripts/ci.sh` passes.

## 2026-12-05: X21 (auto-readings precision) and goal-antecedent quantifiers
- **Who:** omp agent (claude-opus-5-5); the translator was a separate agent.
- **Did:**
  - Registered and ran X21. A fresh agent made deductive translations of the 40 X19/X20 excerpts.
  - Wrote a harness with decoy readings to check judge validity; it was not needed in the end.
  - `Logic::prove` gains `prove_intro`, for goals with a quantifier in an implication's antecedent.
- **Evidence:**
  - AUTO-READINGS fired on 0/40 files, so P1 is underpowered by the registered rule. As in X12 (0/30), the generators stay silent on ordinary arguments.
  - X20-Q14 went from undecided to proved, resting on exactly Binney. New logic test `quantifier_in_goal_antecedent`: 10/10 prover tests pass, including X3's registered valid and invalid sets.
  - No stored verdict changed across X15–X20.
  - `bash scripts/ci.sh` passes.
- **Next:** translation fidelity, the remaining ROADMAP item 2.

## 2026-12-11: Learning track for the owner
- **Who:** omp agent (claude-opus-5-5)
- **Did:** `docs/learning/`: a 23-subskill curriculum in five units (classical logic, proof assistants, automation and audit, argumentation, modal logic and language), each tied to Canon files and an exercise; `LOG.md` holds the skill map and session notes; `AGENTS.md` tells agents to read them for tutoring sessions.
- **Evidence:** every repository path the curriculum names exists; every reading-list URL returned HTTP 200 on 2026-12-11.
- **Next:** finish the placement diagnostic, then daily sessions per `LOG.md`.
