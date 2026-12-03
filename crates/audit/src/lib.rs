//! Assumption audit (ADR 0006, milestone M3): consistency witnesses and
//! countermodels **certified by the kernel**.
//!
//! Premises are formulas over *parameters*: free variables, with sorts given
//! as type variables. A model instantiates every sort with a finite
//! enumerated type `domN` (constructors `domN_0 … domN_(N-1)`, defined
//! conservatively by `Logic::new_enum`) and every parameter with a closed
//! value. The search is untrusted: for each domain size `1 ..= max` the
//! formulas are grounded over the domain into propositional logic (one SAT
//! variable per table entry of a predicate or relation, one-hot for an
//! individual, Tseitin gates) and varisat looks for a model.
//! The certificate is not: the kernel proves `⊢ qθ` for every premise `q` the
//! model must satisfy, and `⊢ ~Cθ` for a conclusion it must falsify. These
//! theorems have no hypotheses. Their only possible postulate is
//! `EXCLUDED_MIDDLE` (ADR 0012), used when a formula quantifies over `bool`.
//!
//! Why a certificate shows necessity: if `Γ ∖ {P} ⊢ C` were derivable, then
//! instantiating it with θ and discharging every premise with its certificate
//! would give `⊢ Cθ`, contradicting `⊢ ~Cθ` in a consistent logic.
//!
//! Limits: every sort gets the same domain size. Parameters are individuals of
//! a sort or `bool`, or predicates/relations (curried functions from sorts and
//! `bool` to `bool`). Functions *into* a sort are not supported yet. Grounding
//! is limited to `MAX_GROUND_VARS` propositional variables per domain size
//! (reported as `capped_at`); solver effort is not limited. "No
//! countermodel found" is bounded evidence, not a proof that a premise is
//! unnecessary, and is reported with the domain size searched.

pub mod bridges;
pub mod readings;

use canon_kernel::{Term, Thm, Type, View};
use canon_logic::{Logic, LogicError};
use std::collections::{BTreeSet, VecDeque};
use varisat::{ExtendFormula, Lit, Solver};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuditError {
    Logic(LogicError),
    /// The formula or a parameter type is outside what the finite-model audit handles.
    Unsupported(String),
}

impl From<LogicError> for AuditError {
    fn from(e: LogicError) -> Self {
        AuditError::Logic(e)
    }
}

impl From<canon_kernel::KernelError> for AuditError {
    fn from(e: canon_kernel::KernelError) -> Self {
        AuditError::Logic(LogicError::Kernel(e))
    }
}

type R<T> = Result<T, AuditError>;

/// A model, certified by the kernel.
#[derive(Clone, Debug)]
pub struct Certificate {
    /// Number of elements of the domain that every sort was instantiated with
    /// (0 when the formulas have no sorts).
    pub domain_size: usize,
    /// Each parameter and its value, in core notation.
    pub assignment: Vec<(String, String)>,
    /// `⊢ qθ` for every premise the model satisfies, in input order.
    pub premises: Vec<Thm>,
    /// `⊢ ~Cθ` when the model must falsify a conclusion.
    pub negated_conclusion: Option<Thm>,
}

/// The result of a model search.
#[derive(Clone, Debug)]
pub enum Outcome {
    Model(Certificate),
    /// No model with at most `searched_up_to` elements. Bounded evidence only.
    /// `capped_at`: the domain size at which the search stopped because the
    /// ground problem exceeded `MAX_GROUND_VARS` variables (larger sizes were
    /// not tried either), if that is why it stopped.
    NoModel {
        searched_up_to: usize,
        capped_at: Option<usize>,
    },
}

impl Outcome {
    pub fn model(self) -> Option<Certificate> {
        match self {
            Outcome::Model(c) => Some(c),
            Outcome::NoModel { .. } => None,
        }
    }
}

/// The audit verdict for one premise of a claim.
#[derive(Clone, Debug)]
pub enum Necessity {
    /// A kernel-certified countermodel: the other premises hold and the claim fails.
    Needed(Certificate),
    /// No countermodel with at most `searched_up_to` elements. Bounded evidence only.
    NotShownNecessary { searched_up_to: usize },
}

/// Search limit: the number of propositional variables (parameter table
/// entries plus Tseitin gates) grounding may create for one domain size. When
/// it is exceeded the search stops there (`Outcome::NoModel::capped_at`). It
/// bounds memory and grounding time; it is not a bound on solver effort.
pub const MAX_GROUND_VARS: u64 = 1 << 22;

/// A certified model of all premises (a consistency witness), if one exists
/// with at most `max_domain` elements.
pub fn consistency(l: &mut Logic, premises: &[Term], max_domain: usize) -> R<Outcome> {
    find(l, premises, None, max_domain)
}

/// A certified model of the premises where `conclusion` is false, if one
/// exists with at most `max_domain` elements.
pub fn countermodel(
    l: &mut Logic,
    premises: &[Term],
    conclusion: &Term,
    max_domain: usize,
) -> R<Outcome> {
    find(l, premises, Some(conclusion), max_domain)
}

/// For each premise, whether the claim needs it (a certified countermodel without it).
pub fn necessity(
    l: &mut Logic,
    premises: &[Term],
    conclusion: &Term,
    max_domain: usize,
) -> R<Vec<Necessity>> {
    (0..premises.len())
        .map(|i| {
            let rest: Vec<Term> = premises
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, p)| p.clone())
                .collect();
            Ok(match countermodel(l, &rest, conclusion, max_domain)? {
                Outcome::Model(c) => Necessity::Needed(c),
                Outcome::NoModel { searched_up_to, .. } => {
                    Necessity::NotShownNecessary { searched_up_to }
                }
            })
        })
        .collect()
}

fn find(l: &mut Logic, holds: &[Term], fails: Option<&Term>, max_domain: usize) -> R<Outcome> {
    find_within(l, holds, fails, max_domain, MAX_GROUND_VARS)
}

fn find_within(
    l: &mut Logic,
    holds: &[Term],
    fails: Option<&Term>,
    max_domain: usize,
    budget: u64,
) -> R<Outcome> {
    let mut sorts = BTreeSet::new();
    for t in holds.iter().chain(fails) {
        t.tyvars(&mut sorts);
    }
    let sizes: Vec<usize> = if sorts.is_empty() {
        vec![0]
    } else {
        (1..=max_domain).collect()
    };
    let mut searched_up_to = 0;
    for d in sizes {
        let dom = if d == 0 { None } else { Some(domain(l, d)?) };
        let m = Model { l, dom, budget };
        match m.search(holds, fails)? {
            Search::Found(c) => return Ok(Outcome::Model(c)),
            Search::Exhausted => searched_up_to = d,
            Search::TooLarge => {
                return Ok(Outcome::NoModel {
                    searched_up_to,
                    capped_at: Some(d),
                });
            }
        }
    }
    Ok(Outcome::NoModel {
        searched_up_to,
        capped_at: None,
    })
}

/// The enumerated type `domN` and its constructors, defined on first use.
fn domain(l: &mut Logic, n: usize) -> R<(Type, Vec<Term>)> {
    let name = format!("dom{n}");
    let ty = Type::app(&name, Vec::new())?;
    if l.enum_type(&ty).is_none() {
        let ctors: Vec<String> = (0..n).map(|i| format!("{name}_{i}")).collect();
        let refs: Vec<&str> = ctors.iter().map(String::as_str).collect();
        l.new_enum(&name, &refs)?;
    }
    let ctors = l.enum_type(&ty).expect("just defined").ctors.clone();
    Ok((ty, ctors))
}

// ---- untrusted search ----

#[derive(Clone, Debug, PartialEq, Eq)]
enum Val {
    B(bool),
    /// The `i`-th element of the domain.
    E(usize),
    /// A function, by argument index (`F` = 0, `T` = 1; domain elements in order).
    F(Vec<Val>),
}

enum Search {
    Found(Certificate),
    Exhausted,
    TooLarge,
}

struct Model<'a> {
    l: &'a Logic,
    /// The domain type and its elements; `None` when there are no sorts.
    dom: Option<(Type, Vec<Term>)>,
    /// Most propositional variables grounding may create (`MAX_GROUND_VARS`).
    budget: u64,
}

// ---- SAT-backed search (untrusted): ground the formulas over the domain ----
//
// Every parameter becomes propositional structure: a `bool` is one variable,
// an individual of the domain is `n` variables with an exactly-one constraint
// (one-hot), a predicate or relation is a table with one variable per entry.
// The formulas are evaluated symbolically over that structure (quantifiers and
// lambdas are unrolled over the finite domain) into gates, Tseitin-encoded
// into clauses for varisat. The solver's model is decoded into a `Val`
// assignment and handed to `certify`, so a wrong answer from this code or the
// solver can only make the search miss a model or fail certification.

/// A propositional gate: a constant or a literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum G {
    T,
    F,
    L(Lit),
}

impl G {
    fn not(self) -> G {
        match self {
            G::T => G::F,
            G::F => G::T,
            G::L(l) => G::L(!l),
        }
    }
}

/// A symbolic value: the propositional counterpart of `Val`.
#[derive(Clone, Debug)]
enum Sym {
    B(G),
    /// One-hot: exactly one entry is true.
    E(Vec<G>),
    F(Vec<Sym>),
}

enum Stop {
    Unsupported,
    /// The ground problem exceeded the variable budget.
    Budget,
}

struct Ground {
    solver: Solver<'static>,
    nvars: u64,
    budget: u64,
    over: bool,
}

impl Ground {
    fn new(budget: u64) -> Self {
        Ground {
            solver: Solver::new(),
            nvars: 0,
            budget,
            over: false,
        }
    }

    fn fresh(&mut self) -> G {
        if self.nvars >= self.budget {
            self.over = true;
            return G::F;
        }
        self.nvars += 1;
        G::L(self.solver.new_lit())
    }

    fn and(&mut self, a: G, b: G) -> G {
        match (a, b) {
            (G::F, _) | (_, G::F) => G::F,
            (G::T, x) | (x, G::T) => x,
            (G::L(x), G::L(y)) => {
                if x == y {
                    a
                } else if x == !y {
                    G::F
                } else {
                    let c = self.fresh();
                    if let G::L(c) = c {
                        self.solver.add_clause(&[!c, x]);
                        self.solver.add_clause(&[!c, y]);
                        self.solver.add_clause(&[c, !x, !y]);
                    }
                    c
                }
            }
        }
    }

    fn or(&mut self, a: G, b: G) -> G {
        self.and(a.not(), b.not()).not()
    }

    fn iff(&mut self, a: G, b: G) -> G {
        match (a, b) {
            (G::T, x) | (x, G::T) => x,
            (G::F, x) | (x, G::F) => x.not(),
            (G::L(x), G::L(y)) => {
                if x == y {
                    G::T
                } else if x == !y {
                    G::F
                } else {
                    let c = self.fresh();
                    if let G::L(c) = c {
                        self.solver.add_clause(&[!c, !x, y]);
                        self.solver.add_clause(&[!c, x, !y]);
                        self.solver.add_clause(&[c, x, y]);
                        self.solver.add_clause(&[c, !x, !y]);
                    }
                    c
                }
            }
        }
    }

    fn and_all(&mut self, xs: impl IntoIterator<Item = G>) -> G {
        xs.into_iter().fold(G::T, |acc, x| self.and(acc, x))
    }

    fn or_all(&mut self, xs: impl IntoIterator<Item = G>) -> G {
        xs.into_iter().fold(G::F, |acc, x| self.or(acc, x))
    }

    /// `n` fresh variables, exactly one of which is true.
    fn one_hot(&mut self, n: usize) -> Vec<G> {
        let v: Vec<G> = (0..n).map(|_| self.fresh()).collect();
        let lits: Vec<Lit> = v
            .iter()
            .filter_map(|g| if let G::L(l) = g { Some(*l) } else { None })
            .collect();
        if !self.over {
            self.solver.add_clause(&lits);
            for (i, a) in lits.iter().enumerate() {
                for b in &lits[i + 1..] {
                    self.solver.add_clause(&[!*a, !*b]);
                }
            }
        }
        v
    }

    /// Equality of two symbolic values of the same type.
    fn eq(&mut self, a: &Sym, b: &Sym) -> Result<G, Stop> {
        Ok(match (a, b) {
            (Sym::B(x), Sym::B(y)) => self.iff(*x, *y),
            (Sym::E(x), Sym::E(y)) if x.len() == y.len() => {
                let both: Vec<G> = x.iter().zip(y).map(|(p, q)| self.and(*p, *q)).collect();
                self.or_all(both)
            }
            (Sym::F(x), Sym::F(y)) if x.len() == y.len() => {
                let mut parts = Vec::with_capacity(x.len());
                for (p, q) in x.iter().zip(y) {
                    parts.push(self.eq(p, q)?);
                }
                self.and_all(parts)
            }
            _ => return Err(Stop::Unsupported),
        })
    }

    /// `vs[i]` for the index `i` that is true in the one-hot `idx`.
    fn select(&mut self, idx: &[G], vs: &[Sym]) -> Result<Sym, Stop> {
        if idx.len() != vs.len() || vs.is_empty() {
            return Err(Stop::Unsupported);
        }
        if let Some(i) = idx.iter().position(|x| *x == G::T) {
            return Ok(vs[i].clone());
        }
        match &vs[0] {
            Sym::B(_) => {
                let mut terms = Vec::with_capacity(vs.len());
                for (i, v) in idx.iter().zip(vs) {
                    let Sym::B(x) = v else {
                        return Err(Stop::Unsupported);
                    };
                    terms.push(self.and(*i, *x));
                }
                Ok(Sym::B(self.or_all(terms)))
            }
            Sym::E(first) => {
                let mut out = Vec::with_capacity(first.len());
                for j in 0..first.len() {
                    let mut terms = Vec::with_capacity(vs.len());
                    for (i, v) in idx.iter().zip(vs) {
                        let Sym::E(x) = v else {
                            return Err(Stop::Unsupported);
                        };
                        let xj = *x.get(j).ok_or(Stop::Unsupported)?;
                        terms.push(self.and(*i, xj));
                    }
                    out.push(self.or_all(terms));
                }
                Ok(Sym::E(out))
            }
            Sym::F(first) => {
                let mut out = Vec::with_capacity(first.len());
                for j in 0..first.len() {
                    let mut col = Vec::with_capacity(vs.len());
                    for v in vs {
                        let Sym::F(x) = v else {
                            return Err(Stop::Unsupported);
                        };
                        col.push(x.get(j).ok_or(Stop::Unsupported)?.clone());
                    }
                    out.push(self.select(idx, &col)?);
                }
                Ok(Sym::F(out))
            }
        }
    }
}

fn gate(s: Sym) -> Result<G, Stop> {
    match s {
        Sym::B(g) => Ok(g),
        _ => Err(Stop::Unsupported),
    }
}

/// The index of an argument in a function table (`F` = 0, `T` = 1; domain elements in order).
fn index_of(s: Sym) -> Result<Vec<G>, Stop> {
    match s {
        Sym::B(g) => Ok(vec![g.not(), g]),
        Sym::E(v) => Ok(v),
        Sym::F(_) => Err(Stop::Unsupported),
    }
}

impl Model<'_> {
    fn is_dom(&self, ty: &Type) -> bool {
        self.dom.as_ref().is_some_and(|(d, _)| d == ty)
    }

    fn elem(&self, i: usize) -> Option<Sym> {
        let n = self.dom.as_ref()?.1.len();
        Some(Sym::E(
            (0..n).map(|j| if j == i { G::T } else { G::F }).collect(),
        ))
    }

    /// The concrete values of a type that can be a function argument.
    fn arg_syms(&self, ty: &Type) -> Option<Vec<Sym>> {
        if ty.is_bool() {
            return Some(vec![Sym::B(G::F), Sym::B(G::T)]);
        }
        let n = self.dom.as_ref().filter(|(d, _)| d == ty)?.1.len();
        (0..n).map(|i| self.elem(i)).collect()
    }

    /// Fresh propositional structure for a parameter of type `ty`.
    fn fresh(&self, g: &mut Ground, ty: &Type) -> Result<Sym, Stop> {
        if g.over {
            return Err(Stop::Budget);
        }
        if ty.is_bool() {
            return Ok(Sym::B(g.fresh()));
        }
        if let Some((d, elems)) = &self.dom
            && d == ty
        {
            return Ok(Sym::E(g.one_hot(elems.len())));
        }
        let (a, c) = ty.dest_fun().ok_or(Stop::Unsupported)?;
        if self.is_dom(c) {
            return Err(Stop::Unsupported); // functions into a sort: not yet certifiable
        }
        let n = self.arg_syms(a).ok_or(Stop::Unsupported)?.len();
        let mut rows = Vec::with_capacity(n);
        for _ in 0..n {
            rows.push(self.fresh(g, c)?);
        }
        Ok(Sym::F(rows))
    }

    fn ground(&self, g: &mut Ground, t: &Term, env: &mut Vec<(Term, Sym)>) -> Result<Sym, Stop> {
        if g.over {
            return Err(Stop::Budget);
        }
        match t.view() {
            View::Free(..) => env
                .iter()
                .rev()
                .find(|(v, _)| v == t)
                .map(|(_, x)| x.clone())
                .ok_or(Stop::Unsupported),
            View::Const(n, _) => match &**n {
                "T" => Ok(Sym::B(G::T)),
                "F" => Ok(Sym::B(G::F)),
                _ => {
                    let (_, elems) = self.dom.as_ref().ok_or(Stop::Unsupported)?;
                    let i = elems.iter().position(|c| c == t).ok_or(Stop::Unsupported)?;
                    self.elem(i).ok_or(Stop::Unsupported)
                }
            },
            View::Abs(_, ty) => {
                let args = self.arg_syms(ty).ok_or(Stop::Unsupported)?;
                let (v, body) = t
                    .dest_abs(&format!("#{}", env.len()))
                    .and_then(Result::ok)
                    .ok_or(Stop::Unsupported)?;
                let mut out = Vec::with_capacity(args.len());
                for x in args {
                    env.push((v.clone(), x));
                    let r = self.ground(g, &body, env);
                    env.pop();
                    out.push(r?);
                }
                Ok(Sym::F(out))
            }
            View::Comb(..) => {
                let mut args = Vec::new();
                let mut head = t;
                while let Some((f, x)) = head.dest_comb() {
                    args.push(x);
                    head = f;
                }
                args.reverse();
                if let View::Const(n, _) = head.view() {
                    let b = |x: &Term, g: &mut Ground, env: &mut Vec<(Term, Sym)>| {
                        gate(self.ground(g, x, env)?)
                    };
                    return match (&**n, args.as_slice()) {
                        ("not", [a]) => Ok(Sym::B(b(a, g, env)?.not())),
                        ("and", [a, c]) => {
                            let (x, y) = (b(a, g, env)?, b(c, g, env)?);
                            Ok(Sym::B(g.and(x, y)))
                        }
                        ("or", [a, c]) => {
                            let (x, y) = (b(a, g, env)?, b(c, g, env)?);
                            Ok(Sym::B(g.or(x, y)))
                        }
                        ("imp", [a, c]) => {
                            let (x, y) = (b(a, g, env)?, b(c, g, env)?);
                            Ok(Sym::B(g.or(x.not(), y)))
                        }
                        ("=", [a, c]) => {
                            let x = self.ground(g, a, env)?;
                            let y = self.ground(g, c, env)?;
                            Ok(Sym::B(g.eq(&x, &y)?))
                        }
                        (q @ ("forall" | "exists"), [p]) => match self.ground(g, p, env)? {
                            Sym::F(vs) => {
                                let bits =
                                    vs.into_iter().map(gate).collect::<Result<Vec<_>, _>>()?;
                                Ok(Sym::B(if q == "forall" {
                                    g.and_all(bits)
                                } else {
                                    g.or_all(bits)
                                }))
                            }
                            _ => Err(Stop::Unsupported),
                        },
                        _ => Err(Stop::Unsupported),
                    };
                }
                let mut f = self.ground(g, head, env)?;
                for a in args {
                    let idx = index_of(self.ground(g, a, env)?)?;
                    f = match f {
                        Sym::F(vs) => g.select(&idx, &vs)?,
                        _ => return Err(Stop::Unsupported),
                    };
                }
                Ok(f)
            }
        }
    }

    /// The `Val` a symbolic parameter takes in a SAT model (`truth[v]`: variable `v` is true).
    fn decode(&self, s: &Sym, truth: &[bool]) -> Val {
        let on = |g: &G| match g {
            G::T => true,
            G::F => false,
            G::L(l) => truth[l.var().index()] == l.is_positive(),
        };
        match s {
            Sym::B(g) => Val::B(on(g)),
            Sym::E(v) => Val::E(v.iter().position(on).unwrap_or(0)),
            Sym::F(vs) => Val::F(vs.iter().map(|x| self.decode(x, truth)).collect()),
        }
    }

    fn search(&self, holds: &[Term], fails: Option<&Term>) -> R<Search> {
        let l = self.l;
        let holds: Vec<Term> = holds
            .iter()
            .map(|t| self.instantiate(t))
            .collect::<R<_>>()?;
        let fails = fails.map(|t| self.instantiate(t)).transpose()?;
        // The grounding does not know user definitions: give it expanded
        // copies. Certification uses the originals (`eval` unfolds definitions).
        let expanded = |t: &Term| -> R<Term> {
            Ok(l.expand(t)?.concl().dest_eq().expect("equation").1.clone())
        };
        let native_holds: Vec<Term> = holds.iter().map(expanded).collect::<R<_>>()?;
        let native_fails = fails.as_ref().map(expanded).transpose()?;
        let mut vs = BTreeSet::new();
        for t in holds.iter().chain(&fails) {
            t.free_vars(&mut vs);
        }
        let params: Vec<Term> = vs
            .into_iter()
            .map(|(n, ty)| Term::free(&n, ty))
            .collect::<Result<_, _>>()?;
        let mut g = Ground::new(self.budget);
        let mut env: Vec<(Term, Sym)> = Vec::new();
        for p in &params {
            match self.fresh(&mut g, p.ty()) {
                Ok(s) => env.push((p.clone(), s)),
                Err(Stop::Budget) => return Ok(Search::TooLarge),
                Err(Stop::Unsupported) => {
                    return Err(AuditError::Unsupported(format!(
                        "parameter {} has a type outside the finite audit",
                        l.print(p)
                    )));
                }
            }
        }
        // Ground each formula; a premise must hold, the conclusion must fail.
        let mut unsat = false;
        let goals = native_holds
            .iter()
            .map(|t| (t, true))
            .chain(native_fails.iter().map(|t| (t, false)));
        for (t, want) in goals {
            let r = self.ground(&mut g, t, &mut env).and_then(gate);
            let out = match r {
                Ok(out) => out,
                Err(Stop::Budget) => return Ok(Search::TooLarge),
                Err(Stop::Unsupported) => {
                    return Err(AuditError::Unsupported(format!(
                        "cannot evaluate {}",
                        l.print(t)
                    )));
                }
            };
            match if want { out } else { out.not() } {
                G::T => {}
                G::F => unsat = true,
                G::L(lit) => g.solver.add_clause(&[lit]),
            }
        }
        if g.over {
            return Ok(Search::TooLarge);
        }
        if unsat {
            return Ok(Search::Exhausted);
        }
        match g.solver.solve() {
            Ok(true) => {}
            Ok(false) => return Ok(Search::Exhausted),
            Err(e) => {
                return Err(AuditError::Unsupported(format!("SAT solver failed: {e}")));
            }
        }
        let mut truth = vec![false; g.nvars as usize];
        for lit in g.solver.model().expect("model after SAT") {
            if let Some(slot) = truth.get_mut(lit.var().index()) {
                *slot = lit.is_positive();
            }
        }
        let env: Vec<(Term, Val)> = env
            .iter()
            .map(|(p, s)| (p.clone(), self.decode(s, &truth)))
            .collect();
        Ok(Search::Found(self.certify(
            &holds,
            fails.as_ref(),
            &params,
            &env,
        )?))
    }

    /// Instantiate every type variable of `t` with the domain type.
    fn instantiate(&self, t: &Term) -> R<Term> {
        let Some((dom, _)) = &self.dom else {
            return Ok(t.clone());
        };
        let mut vars = BTreeSet::new();
        t.tyvars(&mut vars);
        let theta: Vec<(&str, Type)> = vars.iter().map(|v| (&**v, dom.clone())).collect();
        let th = self.l.thy.inst_type(&theta, &self.l.thy.refl(t)?)?;
        Ok(th.concl().dest_eq().expect("refl").0.clone())
    }

    /// A closed term denoting `v` at type `ty`. A predicate becomes
    /// `\x0 … x(n-1). ⋁ rows` (its truth table in disjunctive normal form), with no redexes.
    fn term_of(&self, v: &Val, ty: &Type) -> R<Term> {
        let l = self.l;
        let elems = || &self.dom.as_ref().expect("domain values need a domain").1;
        match v {
            Val::B(b) => return Ok(l.konst(if *b { "T" } else { "F" })?),
            Val::E(i) => return Ok(elems()[*i].clone()),
            Val::F(_) => {}
        }
        fn rows(v: &Val, path: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
            match v {
                Val::B(true) => out.push(path.clone()),
                Val::B(false) | Val::E(_) => {}
                Val::F(vs) => {
                    for (i, sub) in vs.iter().enumerate() {
                        path.push(i);
                        rows(sub, path, out);
                        path.pop();
                    }
                }
            }
        }
        let mut table = Vec::new();
        rows(v, &mut Vec::new(), &mut table);
        let mut xs = Vec::new();
        let mut cur = ty;
        while let Some((a, c)) = cur.dest_fun() {
            xs.push(Term::free(&format!("x{}", xs.len()), a.clone())?);
            cur = c;
        }
        let not = l.konst("not")?;
        let literal = |x: &Term, i: usize| -> R<Term> {
            Ok(if x.ty().is_bool() {
                if i == 1 {
                    x.clone()
                } else {
                    Term::comb(&not, x)?
                }
            } else {
                Term::mk_eq(x, &elems()[i])?
            })
        };
        let mut body: Option<Term> = None;
        for row in &table {
            let mut conj: Option<Term> = None;
            for (x, &i) in xs.iter().zip(row) {
                let lit = literal(x, i)?;
                conj = Some(match conj {
                    None => lit,
                    Some(c) => l.mk_binop("and", &c, &lit)?,
                });
            }
            let conj = conj.expect("a function has at least one argument");
            body = Some(match body {
                None => conj,
                Some(b) => l.mk_binop("or", &b, &conj)?,
            });
        }
        let mut t = match body {
            Some(b) => b,
            None => l.konst("F")?,
        };
        for x in xs.iter().rev() {
            t = Term::abs(x, &t)?;
        }
        Ok(t)
    }

    fn certify(
        &self,
        holds: &[Term],
        fails: Option<&Term>,
        params: &[Term],
        env: &[(Term, Val)],
    ) -> R<Certificate> {
        let l = self.l;
        let theta: Vec<(Term, Term)> = params
            .iter()
            .zip(env)
            .map(|(p, (_, v))| Ok((p.clone(), self.term_of(v, p.ty())?)))
            .collect::<R<_>>()?;
        let inst = |t: &Term| -> R<Term> {
            let th = l.thy.inst(&theta, &l.thy.refl(t)?)?;
            Ok(th.concl().dest_eq().expect("refl").0.clone())
        };
        let premises = holds
            .iter()
            .map(|q| Ok(l.eqt_elim(&l.eval(&inst(q)?)?)?))
            .collect::<R<Vec<Thm>>>()?;
        let negated_conclusion = fails
            .map(|c| Ok::<_, AuditError>(l.eqf_elim(&l.eval(&inst(c)?)?)?))
            .transpose()?;
        for th in premises.iter().chain(negated_conclusion.iter()) {
            assert!(th.hyps().is_empty(), "certificates are hypothesis-free");
        }
        let assignment = theta
            .iter()
            .map(|(p, v)| (l.print_plain(p), plain_value(l, v)))
            .collect();
        Ok(Certificate {
            domain_size: self.dom.as_ref().map_or(0, |(_, e)| e.len()),
            assignment,
            premises,
            negated_conclusion,
        })
    }
}

// ---- premise report (ADR 0006): what a theorem rests on, and whether all of it is needed ----

/// A declared premise: a label and its statement.
#[derive(Clone, Debug)]
pub struct Premise {
    pub label: String,
    pub statement: Term,
}

/// How a used premise relates to the claim, given *all* declared premises.
#[derive(Clone, Debug)]
pub enum Role {
    /// A certified countermodel: every other declared premise holds and the
    /// claim fails. Every support for the claim among the declared premises
    /// contains this premise.
    Needed(Certificate),
    /// The claim also follows without it, from these declared premises.
    Replaceable { by: Vec<String> },
    /// Neither a countermodel (up to the bound) nor an alternative proof found.
    Undecided { searched_up_to: usize },
}

/// Whether the declared premises can all hold together.
#[derive(Clone, Debug)]
pub enum Consistency {
    /// A kernel-certified model of all declared premises.
    Model(Certificate),
    /// A kernel proof of `F` whose hypotheses are the premises in `core`
    /// (minimal for the prover: no single one can be dropped).
    Inconsistent { core: Vec<String>, proof: Thm },
    /// No model up to the bound and no derivation of `F` found.
    Unknown { searched_up_to: usize },
}

/// What a theorem rests on, audited.
#[derive(Clone, Debug)]
pub struct Report {
    pub claim: String,
    /// Labels of the declared premises the proof used, in declaration order.
    pub used: Vec<String>,
    /// Labels of declared premises the proof did not use.
    pub unused: Vec<String>,
    /// Hypotheses of the theorem that match no declared premise. A sound report
    /// needs this to be empty: the proof assumed something nobody declared.
    pub undeclared: Vec<String>,
    /// Postulates the proof used (e.g. `EXCLUDED_MIDDLE`).
    pub postulates: Vec<String>,
    /// User definitions the claim and its premises use. Definitions are
    /// conservative (kernel definitions), so they are reported, not premises.
    pub definitions: Vec<String>,
    /// Whether *all* declared premises can hold together.
    pub consistency: Consistency,
    /// For each used premise, its role given all declared premises.
    pub roles: Vec<(String, Role)>,
    /// Every minimal support for the claim among the declared premises that
    /// the prover found (labels, in declaration order). Several supports mean
    /// the claim does not rest on any single set of premises.
    pub supports: Vec<Vec<String>>,
}

/// Prover calls allowed when enumerating supports.
pub const MAX_SUPPORT_CALLS: usize = 32;

/// Every minimal support for `goal` among `premises` that `Logic::prove`
/// finds, by Reiter's hitting-set tree: each support the prover returns is
/// minimal for it; then each of its premises is removed in turn and the
/// search repeats. Complete relative to the prover within `limit` calls.
pub fn supports(l: &Logic, premises: &[Premise], goal: &Term, limit: usize) -> R<Vec<Vec<String>>> {
    let mut found: Vec<BTreeSet<usize>> = Vec::new();
    let mut queue: VecDeque<BTreeSet<usize>> = VecDeque::from([BTreeSet::new()]);
    let mut seen: BTreeSet<BTreeSet<usize>> = BTreeSet::new();
    let mut calls = 0;
    while let Some(removed) = queue.pop_front() {
        let support = match found.iter().find(|s| s.is_disjoint(&removed)) {
            Some(s) => s.clone(),
            None => {
                if calls == limit {
                    break;
                }
                calls += 1;
                let kept: Vec<usize> = (0..premises.len())
                    .filter(|i| !removed.contains(i))
                    .collect();
                let terms: Vec<Term> = kept
                    .iter()
                    .map(|&i| premises[i].statement.clone())
                    .collect();
                let Some(th) = l.prove(&terms, goal)? else {
                    continue;
                };
                let s: BTreeSet<usize> = kept
                    .into_iter()
                    .filter(|&i| th.hyps().contains(&premises[i].statement))
                    .collect();
                found.push(s.clone());
                s
            }
        };
        for &p in &support {
            let mut next = removed.clone();
            next.insert(p);
            if seen.insert(next.clone()) {
                queue.push_back(next);
            }
        }
    }
    Ok(found
        .into_iter()
        .map(|s| s.into_iter().map(|i| premises[i].label.clone()).collect())
        .collect())
}

impl Report {
    /// Every used premise is needed even given all other declared premises.
    /// Then the used set is the *unique* minimal support among the declared
    /// premises: every support contains each of them (and, by monotonicity,
    /// no proper subset of it proves the claim).
    pub fn unique_minimal(&self) -> bool {
        self.roles.iter().all(|(_, r)| matches!(r, Role::Needed(_)))
    }

    /// The claim rests on (a superset of) a provably inconsistent premise set,
    /// so its proof says nothing about the claim itself.
    pub fn vacuous(&self) -> bool {
        match &self.consistency {
            Consistency::Inconsistent { core, .. } => core.iter().all(|c| self.used.contains(c)),
            _ => false,
        }
    }
}

/// Audit theorem `th` against the declared `premises`.
pub fn report(l: &mut Logic, th: &Thm, premises: &[Premise], max_domain: usize) -> R<Report> {
    let used: Vec<&Premise> = premises
        .iter()
        .filter(|p| th.hyps().contains(&p.statement))
        .collect();
    let undeclared = th
        .hyps()
        .iter()
        .filter(|h| !premises.iter().any(|p| &p.statement == *h))
        .map(|h| l.print_plain(h))
        .collect();
    let all: Vec<Term> = premises.iter().map(|p| p.statement.clone()).collect();
    let consistency = match consistency(l, &all, max_domain)? {
        Outcome::Model(c) => Consistency::Model(c),
        Outcome::NoModel { searched_up_to, .. } => {
            let f = l.parse("F")?;
            match l.prove(&all, &f)? {
                Some(th) => Consistency::Inconsistent {
                    core: premises
                        .iter()
                        .filter(|p| th.hyps().contains(&p.statement))
                        .map(|p| p.label.clone())
                        .collect(),
                    proof: th,
                },
                None => Consistency::Unknown { searched_up_to },
            }
        }
    };
    let mut roles = Vec::with_capacity(used.len());
    for p in &used {
        let others: Vec<&Premise> = premises.iter().filter(|q| q.label != p.label).collect();
        let rest: Vec<Term> = others.iter().map(|q| q.statement.clone()).collect();
        let role = match countermodel(l, &rest, th.concl(), max_domain)? {
            Outcome::Model(c) => Role::Needed(c),
            Outcome::NoModel { searched_up_to, .. } => match l.prove(&rest, th.concl())? {
                Some(alt) => Role::Replaceable {
                    by: others
                        .iter()
                        .filter(|q| alt.hyps().contains(&q.statement))
                        .map(|q| q.label.clone())
                        .collect(),
                },
                None => Role::Undecided { searched_up_to },
            },
        };
        roles.push((p.label.clone(), role));
    }
    Ok(Report {
        claim: l.print_plain(th.concl()),
        used: used.iter().map(|p| p.label.clone()).collect(),
        unused: premises
            .iter()
            .filter(|p| !th.hyps().contains(&p.statement))
            .map(|p| p.label.clone())
            .collect(),
        undeclared,
        postulates: th.postulates().iter().map(|p| p.to_string()).collect(),
        definitions: {
            let mut defs = BTreeSet::new();
            l.definitions_in(th.concl(), &mut defs);
            for p in &used {
                l.definitions_in(&p.statement, &mut defs);
            }
            defs.into_iter().collect()
        },
        consistency,
        roles,
        supports: supports(l, premises, th.concl(), MAX_SUPPORT_CALLS)?,
    })
}

fn list(items: &[String]) -> String {
    if items.is_empty() {
        "none".into()
    } else {
        items.join(", ")
    }
}

/// A model value for people: a predicate or relation as the set of what it
/// is true of (`{dom2_0, dom2_1}`, `{(dom1_0, dom1_0)}`, `{}`); anything
/// else in plain notation.
fn plain_value(l: &Logic, v: &Term) -> String {
    let set = || -> Option<String> {
        // Open every leading binder: `\x0 x1. body`.
        let mut vars = Vec::new();
        let mut body = v.clone();
        while let View::Abs(..) = body.view() {
            let (x, b) = body
                .dest_abs(&format!("x{}", vars.len()))
                .and_then(Result::ok)?;
            vars.push(x);
            body = b;
        }
        if vars.is_empty() {
            return None;
        }
        // `body` must be a disjunction of tuples `x0 = c0 /\ x1 = c1 ...` (or F).
        let binop = |t: &Term| -> Option<(String, Term, Term)> {
            let (fa, b) = t.dest_comb()?;
            let (f, a) = fa.dest_comb()?;
            let View::Const(n, _) = f.view() else {
                return None;
            };
            Some((n.to_string(), a.clone(), b.clone()))
        };
        let mut members = Vec::new();
        let mut todo = vec![body];
        while let Some(t) = todo.pop() {
            if matches!(t.view(), View::Const(n, _) if &**n == "F") {
                continue;
            }
            if let Some((op, a, b)) = binop(&t)
                && op == "or"
            {
                todo.push(b);
                todo.push(a);
                continue;
            }
            // One tuple: a conjunction of `xi = ci`, in order.
            let mut parts = Vec::new();
            let mut rest = Some(t);
            while let Some(c) = rest.take() {
                let (eq, next) = match binop(&c) {
                    Some((op, a, b)) if op == "and" => (a, Some(b)),
                    _ => (c, None),
                };
                let (op, x, k) = binop(&eq)?;
                if op != "=" || x != vars[parts.len().min(vars.len() - 1)] {
                    return None;
                }
                if !matches!(k.view(), View::Const(..)) {
                    return None;
                }
                parts.push(l.print_plain(&k));
                rest = next;
            }
            if parts.len() != vars.len() {
                return None;
            }
            members.push(if parts.len() == 1 {
                parts.remove(0)
            } else {
                format!("({})", parts.join(", "))
            });
        }
        Some(format!("{{{}}}", members.join(", ")))
    };
    set().unwrap_or_else(|| l.print_plain(v))
}

fn model(c: &Certificate) -> String {
    let parts: Vec<String> = c
        .assignment
        .iter()
        .map(|(p, v)| format!("{p} := {v}"))
        .collect();
    format!("{} element(s): {}", c.domain_size, parts.join("; "))
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Claim: {}", self.claim)?;
        writeln!(f, "Rests on: {}.", list(&self.used))?;
        writeln!(f, "Not used: {}.", list(&self.unused))?;
        writeln!(f, "Undeclared assumptions: {}.", list(&self.undeclared))?;
        writeln!(f, "Postulates: {}.", list(&self.postulates))?;
        if !self.definitions.is_empty() {
            writeln!(f, "Definitions used: {}.", list(&self.definitions))?;
        }
        match &self.consistency {
            Consistency::Model(c) => writeln!(
                f,
                "Declared premises consistent: certified model with {}.",
                model(c)
            )?,
            Consistency::Inconsistent { core, .. } => {
                writeln!(
                    f,
                    "WARNING: the declared premises are INCONSISTENT; the kernel derives F from {}.",
                    list(core)
                )?;
                if self.vacuous() {
                    writeln!(
                        f,
                        "WARNING: this claim rests on that inconsistent set, so it holds vacuously: any claim would."
                    )?;
                }
            }
            Consistency::Unknown { searched_up_to } => writeln!(
                f,
                "WARNING: consistency unknown: no model with at most {searched_up_to} element(s), and no derivation of F found."
            )?,
        }
        for (label, role) in &self.roles {
            match role {
                Role::Needed(c) => writeln!(
                    f,
                    "{label}: needed, even given every other declared premise; certified countermodel with {}.",
                    model(c)
                )?,
                Role::Replaceable { by } => writeln!(
                    f,
                    "{label}: replaceable; the claim also follows from {}.",
                    list(by)
                )?,
                Role::Undecided { searched_up_to } => writeln!(
                    f,
                    "{label}: undecided (no countermodel with at most {searched_up_to} element(s), no alternative proof found)."
                )?,
            }
        }
        if self.supports.len() > 1 {
            let all: Vec<String> = self
                .supports
                .iter()
                .map(|s| format!("{{{}}}", s.join(", ")))
                .collect();
            writeln!(
                f,
                "Alternative minimal supports among the declared premises: {}.",
                all.join("; ")
            )?;
        }
        if self.unique_minimal() {
            write!(
                f,
                "Minimal: yes, and unique among the declared premises (every premise it rests on is needed)."
            )
        } else {
            write!(f, "Minimal and unique: not shown.")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grounding_budget_is_reported_as_capped_at() {
        let mut l = Logic::new_classical().unwrap();
        let r = "(r : 'a -> 'a -> bool)";
        let vars: Vec<String> = (0..4).map(|i| format!("x{i}")).collect();
        let body: Vec<String> = vars
            .windows(2)
            .map(|w| format!("{r} {} {}", w[0], w[1]))
            .collect();
        let prefix: String = vars.iter().map(|v| format!("! {v} : 'a. ")).collect();
        let claim = l
            .parse(&format!("{prefix}({})", body.join(" \\/ ")))
            .unwrap();
        // Three distinct constants force size 3; the empty relation falsifies the claim there.
        let distinct =
            "~ ((a : 'a) = (b : 'a)) /\\ ~ ((b : 'a) = (c : 'a)) /\\ ~ ((a : 'a) = (c : 'a))";
        let p = [l.parse(distinct).unwrap()];
        // With the real budget the countermodel is found; with a small one the
        // search stops at the first size that does not fit and says so.
        assert!(matches!(
            find_within(&mut l, &p, Some(&claim), 3, MAX_GROUND_VARS).unwrap(),
            Outcome::Model(_)
        ));
        let capped = find_within(&mut l, &p, Some(&claim), 3, 60).unwrap();
        assert!(
            matches!(
                capped,
                Outcome::NoModel {
                    searched_up_to: 1,
                    capped_at: Some(2)
                }
            ),
            "{capped:?}"
        );
    }
}
