# Kernel specification (`canon-kernel`)

- Status: normative for `crates/kernel`. Any change to the kernel's logic changes this file first, in the same commit.
- Basis: HOL Light's kernel (`fusion.ml`) and OpenTheory's article rules, per [ADR 0005](../decisions/0005-hol-kernel.md). Premise tracking follows [ADR 0006](../decisions/0006-premises-consistency-countermodels.md).
- Deviations from HOL Light are listed in §7, each with a soundness argument.

## 1. Types

```
τ ::= α                 type variable (any name)
    | (τ1, …, τn) op    type operator application, op declared with arity n
```

Built in: `bool` (arity 0) and `fun` (arity 2), written `σ → τ`. A type is **well-formed in a theory** iff every operator in it is declared there with the arity used. Type instantiation `τ[θ]` replaces type variables simultaneously. Type constructors refuse types deeper than `MAX_DEPTH`, so every `Type` value is bounded. That makes recursion over types, `Drop` included, bounded too.

## 2. Terms (locally nameless)

```
t ::= x:τ          free variable (name, type)
    | c:τ          constant instance
    | t u          application
    | λx:τ. t      abstraction; the bound variable is a de Bruijn index; "x" is a display hint only
```

- **Typing** is checked at construction. `t u` requires `t : σ → τ` and `u : σ`, giving `τ`. `λx:σ. t` has type `σ → type(t)`. There is no other way to build a term.
- **Local closure.** Every term handed out by the kernel is locally closed (no dangling indices). Abstraction is built by *closing* a free variable `x:σ` in a body. Every occurrence of exactly that variable, matching name **and** type, becomes the index of the new binder.
- **α-equivalence is equality.** Binder hints are ignored by `==` and ordering. Because bound variables are indices, substitution never captures. `Term` has no `Hash` implementation, and any future one must also ignore binder hints.
- **Depth bound.** The depth of a node is `1 + max(depth of its children, depth of its type)`. Terms deeper than `MAX_DEPTH` (2,000) cannot be built: the construction returns `TooDeep`. Every traversal is recursive (ADR 0011), and the combined bound limits its recursion, types included.
- **Sharing.** Terms and types are DAGs. Every traversal (checking, free variables, substitution, closing and opening, type instantiation, comparison) visits each distinct node once, memoized on node identity. Its cost is linear in graph size, not tree size.
- **Well-formed in a theory** iff every type in it is well-formed, and every constant `c:τ` is declared with a generic type `τc` such that `τ = τc[θ]` for some `θ`.

Equality is the constant `= : α → α → bool`, declared in every theory. `s = t` abbreviates `((= s) t)`.

## 3. Theorems

A theorem is a triple `(Γ, P, φ)`, written `Γ ⊢_P φ`:
- `Γ`: a finite set of boolean terms (the hypotheses), kept sorted and duplicate-free modulo α;
- `P`: a finite set of postulate names (§5);
- `φ`: a boolean term.

Invariants:
- (I1) every term in `Γ ∪ {φ}` has type `bool` and is well-formed in the theory that produced it;
- (I2) a `Thm` can only be produced by the rules below. Its fields are private, and it has no `Default`, `Deserialize` or `From` implementation;
- (I3) each `Thm` records the identity of the theory that produced it. Every rule rejects a theorem from another theory. A `Theory` is not `Clone`. Every `Theory::new()` (and `Default`, which calls it) takes a fresh identity from a process-wide counter. Two theory values therefore never share an identity, so a theorem cannot be carried into a theory where its constants mean something else.

## 4. Primitive rules

`∪` on hypotheses is union modulo α. `P` sets are unioned by every rule with two premises.

| Rule | From | Conclude | Side conditions |
|---|---|---|---|
| `REFL t` | | `⊢ t = t` | `t` well-formed |
| `TRANS` | `Γ ⊢ s = t`, `Δ ⊢ t' = u` | `Γ ∪ Δ ⊢ s = u` | `t ≡α t'` |
| `MK_COMB` | `Γ ⊢ f = g`, `Δ ⊢ x = y` | `Γ ∪ Δ ⊢ f x = g y` | `f x` is well-typed |
| `ABS x` | `Γ ⊢ s = t` | `Γ ⊢ (λx. s) = (λx. t)` | `x` is a free variable; `x` does not occur free in `Γ` |
| `BETA t` | | `⊢ (λx. b) a = b[a/x]` | `t` is a redex `(λx. b) a`, well-formed |
| `ASSUME p` | | `{p} ⊢ p` | `p : bool`, well-formed |
| `EQ_MP` | `Γ ⊢ p = q`, `Δ ⊢ p'` | `Γ ∪ Δ ⊢ q` | `p ≡α p'` |
| `DEDUCT_ANTISYM` | `Γ ⊢ p`, `Δ ⊢ q` | `(Γ ∖ {q}) ∪ (Δ ∖ {p}) ⊢ p = q` | |
| `INST θ` | `Γ ⊢ φ` | `Γ[θ] ⊢ φ[θ]` | `θ` maps free variables to terms of the same type; every replacement is well-formed |
| `INST_TYPE θ` | `Γ ⊢ φ` | `Γ[θ] ⊢ φ[θ]` | every type in `θ` is well-formed |

`P` is preserved by one-premise rules and unioned by two-premise rules.

## 5. Theory extension

A `Theory` is append-only. Each operation checks that the name is fresh.

| Operation | Effect | Side conditions |
|---|---|---|
| `new_type(op, n)` | declares an operator of arity `n` | fresh name |
| `new_constant(c, τ)` | declares an uninterpreted constant of generic type `τ` | fresh name; `τ` well-formed |
| `new_basic_definition(c, t)` | declares `c : type(t)` and returns `⊢ c = t` | fresh name; `t` well-formed; `t` has **no free variables**; every type variable in `t` occurs in `type(t)` |
| `new_basic_type_definition(op, abs, rep, th)` | from `th = (∅ ⊢_P φ x)`, declares `op` with arity `k`, plus `abs : ρ → (ᾱ)op` and `rep : (ᾱ)op → ρ`. Returns `⊢_P abs (rep a) = a` and `⊢_P φ r = (rep (abs r) = r)` | fresh names (and pairwise distinct); `th` has no hypotheses; `φ` has **no free variables**; `ᾱ` = the type variables of `φ`, sorted, `k = |ᾱ|`; `ρ` = the domain type of `φ` |
| `new_postulate(n, p)` | returns `⊢_{n} p` | fresh name; `p : bool`, well-formed |

Postulates are the only non-conservative operation. They exist for the foundational axioms (`EXCLUDED_MIDDLE` per ADR 0012; `ETA_AX`, `SELECT_AX`, `INFINITY_AX` once a proof needs them; all declared by the library once the needed constants are defined) and nothing else. Domain premises (Kant's, frame conditions, bridge principles) are **hypotheses**, never postulates (ADR 0006, AGENTS.md §4).

## 6. Reporting

- `Γ` is exactly the set of undischarged assumptions used. `P` is exactly the set of postulates used. Both are computed by the rules themselves, never after the fact.
- Labels for hypotheses (premise ids) live outside the kernel, in a map from labels to terms. Because `Γ` is exact, the report is exact.

## 7. Deviations from HOL Light, with soundness arguments

1. **Locally nameless terms.** HOL Light uses named variables and renames during substitution. Here, substitution of a locally closed term for a free variable cannot capture, because bound variables are indices. α-equivalence becomes structural equality. This removes the bug class Harrison names as the main source of HOL implementation errors.
2. **General `BETA`.** HOL Light's primitive `BETA` only accepts `(λx. b) x`, and the general form is derived with `INST`. We take the general form `(λx. b) a = b[a/x]` as primitive, which is OpenTheory's `betaConv`. It is derivable in HOL Light, so it adds no strength.
3. **Postulate tags.** HOL Light keeps axioms in a global list. We record them per theorem, as HOL4's `Tag` does. This only adds information.
4. **Theory identity on theorems** (I3). HOL Light has one global theory. We allow several in one process, so a theorem must not move between them.
5. **Type-definition theorems inherit the witness's postulates.** If the non-emptiness witness `th` depends on postulates, so do the two theorems the definition produces. This is conservative.
6. **Free-variable identification under `INST_TYPE`.** Instantiating `α := bool` can merge free variables `x:α` and `x:bool`. Free variables are implicitly universally quantified, so the merge is a specialization of both, which is sound. HOL Light renames bound variables in this situation. Bound variables here are indices, so they are unaffected.

## 8. Required adversarial tests

`crates/kernel/tests/` must contain at least one *must-fail* test per side condition in §4 and §5, plus:
- capture: `INST` of a free variable by a term whose free variables have the same names as a binder must not capture;
- α: `TRANS` succeeds across α-equivalent middles, and hypotheses are deduplicated modulo α;
- typing: ill-typed application, an undeclared constant, a constant instance that is not an instance of its generic type, a type operator with the wrong arity, and a term over the depth bound are all rejected;
- cross-theory use of a theorem is rejected;
- postulate tags propagate through every two-premise rule.
