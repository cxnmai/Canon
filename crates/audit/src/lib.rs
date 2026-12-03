//! Assumption audit (ADR 0006, milestone M3): consistency witnesses and
//! countermodels **certified by the kernel**.
//!
//! Premises are formulas over *parameters*: free variables, with sorts given
//! as type variables. A model instantiates every sort with a finite
//! enumerated type `domN` (constructors `domN_0 … domN_(N-1)`, defined
//! conservatively by `Logic::new_enum`) and every parameter with a closed
//! value. The search is untrusted brute force over domain sizes `1 ..= max`.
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
//! `bool` to `bool`). Functions *into* a sort are not supported yet. "No
//! countermodel found" is bounded evidence, not a proof that a premise is
//! unnecessary, and is reported with the domain size searched.

use canon_kernel::{Term, Thm, Type, View};
use canon_logic::{Logic, LogicError};
use std::collections::{BTreeSet, VecDeque};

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
    /// number of assignments exceeded `MAX_ASSIGNMENTS` (larger sizes were not
    /// tried either), if that is why it stopped.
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

/// Search cap on the number of assignments tried per domain size.
pub const MAX_ASSIGNMENTS: u64 = 1 << 22;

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
        let m = Model { l, dom };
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

// ---- untrusted fast evaluation ----

#[derive(Clone, Debug, PartialEq, Eq)]
enum Val {
    B(bool),
    /// The `i`-th element of the domain.
    E(usize),
    /// A function, by argument index (`F` = 0, `T` = 1; domain elements in order).
    F(Vec<Val>),
}

impl Val {
    fn index(&self) -> Option<usize> {
        match self {
            Val::B(b) => Some(usize::from(*b)),
            Val::E(i) => Some(*i),
            Val::F(_) => None,
        }
    }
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
}

impl Model<'_> {
    fn is_dom(&self, ty: &Type) -> bool {
        self.dom.as_ref().is_some_and(|(d, _)| d == ty)
    }

    /// Values of a type that can be a function argument: `bool` or the domain.
    fn arg_values(&self, ty: &Type) -> Option<Vec<Val>> {
        if ty.is_bool() {
            return Some(vec![Val::B(false), Val::B(true)]);
        }
        let (_, elems) = self.dom.as_ref().filter(|(d, _)| d == ty)?;
        Some((0..elems.len()).map(Val::E).collect())
    }

    /// Number of values of a parameter type, saturating; `None` if unsupported.
    fn count(&self, ty: &Type) -> Option<u64> {
        if let Some(v) = self.arg_values(ty) {
            return Some(v.len() as u64);
        }
        let (a, c) = ty.dest_fun()?;
        if self.is_dom(c) {
            return None; // functions into a sort: not yet certifiable
        }
        let n = self.arg_values(a)?.len() as u32;
        Some(self.count(c)?.saturating_pow(n))
    }

    /// All values of a parameter type (call only after `count` is within the cap).
    fn values_of(&self, ty: &Type) -> Vec<Val> {
        if let Some(v) = self.arg_values(ty) {
            return v;
        }
        let (a, c) = ty.dest_fun().expect("checked by count");
        let n = self.arg_values(a).expect("checked by count").len();
        let cs = self.values_of(c);
        let mut tables: Vec<Vec<Val>> = vec![Vec::new()];
        for _ in 0..n {
            tables = tables
                .into_iter()
                .flat_map(|prefix| {
                    cs.iter().map(move |v| {
                        let mut row = prefix.clone();
                        row.push(v.clone());
                        row
                    })
                })
                .collect();
        }
        tables.into_iter().map(Val::F).collect()
    }

    fn value(&self, t: &Term, env: &mut Vec<(Term, Val)>) -> Option<Val> {
        match t.view() {
            View::Free(..) => env
                .iter()
                .rev()
                .find(|(v, _)| v == t)
                .map(|(_, x)| x.clone()),
            View::Const(n, _) => match &**n {
                "T" => Some(Val::B(true)),
                "F" => Some(Val::B(false)),
                _ => {
                    let (_, elems) = self.dom.as_ref()?;
                    elems.iter().position(|c| c == t).map(Val::E)
                }
            },
            View::Abs(_, ty) => {
                let args = self.arg_values(ty)?;
                let (v, body) = t.dest_abs(&format!("#{}", env.len()))?.ok()?;
                let mut out = Vec::with_capacity(args.len());
                for x in args {
                    env.push((v.clone(), x));
                    let r = self.value(&body, env);
                    env.pop();
                    out.push(r?);
                }
                Some(Val::F(out))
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
                    let b = |x: &Term, env: &mut Vec<(Term, Val)>| match self.value(x, env)? {
                        Val::B(b) => Some(b),
                        _ => None,
                    };
                    return match (&**n, args.as_slice()) {
                        ("not", [a]) => Some(Val::B(!b(a, env)?)),
                        ("and", [a, c]) => Some(Val::B(b(a, env)? && b(c, env)?)),
                        ("or", [a, c]) => Some(Val::B(b(a, env)? || b(c, env)?)),
                        ("imp", [a, c]) => Some(Val::B(!b(a, env)? || b(c, env)?)),
                        ("=", [a, c]) => Some(Val::B(self.value(a, env)? == self.value(c, env)?)),
                        (q @ ("forall" | "exists"), [p]) => match self.value(p, env)? {
                            Val::F(vs) => {
                                let mut hits = vs.iter().map(|v| *v == Val::B(true));
                                Some(Val::B(if q == "forall" {
                                    hits.all(|h| h)
                                } else {
                                    hits.any(|h| h)
                                }))
                            }
                            _ => None,
                        },
                        _ => None,
                    };
                }
                let mut f = self.value(head, env)?;
                for a in args {
                    let i = self.value(a, env)?.index()?;
                    f = match f {
                        Val::F(vs) => vs.get(i)?.clone(),
                        _ => return None,
                    };
                }
                Some(f)
            }
        }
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

    fn search(&self, holds: &[Term], fails: Option<&Term>) -> R<Search> {
        let l = self.l;
        let holds: Vec<Term> = holds
            .iter()
            .map(|t| self.instantiate(t))
            .collect::<R<_>>()?;
        let fails = fails.map(|t| self.instantiate(t)).transpose()?;
        // The native evaluator does not know user definitions: give it expanded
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
        let mut total: u64 = 1;
        for p in &params {
            let n = self.count(p.ty()).ok_or_else(|| {
                AuditError::Unsupported(format!(
                    "parameter {} has a type outside the finite audit",
                    l.print(p)
                ))
            })?;
            total = total.saturating_mul(n);
        }
        if total > MAX_ASSIGNMENTS {
            return Ok(Search::TooLarge);
        }
        let domains: Vec<Vec<Val>> = params.iter().map(|p| self.values_of(p.ty())).collect();
        let mut idx = vec![0usize; params.len()];
        let truth = |t: &Term, env: &mut Vec<(Term, Val)>| match self.value(t, env) {
            Some(Val::B(b)) => Ok(b),
            _ => Err(AuditError::Unsupported(format!(
                "cannot evaluate {}",
                l.print(t)
            ))),
        };
        for _ in 0..total {
            let mut env: Vec<(Term, Val)> = params
                .iter()
                .zip(&idx)
                .zip(&domains)
                .map(|((p, &i), d)| (p.clone(), d[i].clone()))
                .collect();
            let mut ok = true;
            for h in &native_holds {
                if !truth(h, &mut env)? {
                    ok = false;
                    break;
                }
            }
            if ok && let Some(c) = &native_fails {
                ok = !truth(c, &mut env)?;
            }
            if ok {
                return Ok(Search::Found(self.certify(
                    &holds,
                    fails.as_ref(),
                    &params,
                    &env,
                )?));
            }
            // Next assignment (odometer).
            for (i, d) in idx.iter_mut().zip(&domains) {
                *i += 1;
                if *i < d.len() {
                    break;
                }
                *i = 0;
            }
        }
        Ok(Search::Exhausted)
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
            .map(|(p, v)| (l.print(p), l.print(v)))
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
        .map(|h| l.print(h))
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
        claim: l.print(th.concl()),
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
