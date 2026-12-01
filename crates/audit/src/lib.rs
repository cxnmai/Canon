//! Assumption audit (ADR 0006, milestone M3): consistency witnesses and
//! countermodels **certified by the kernel**.
//!
//! Premises are formulas over *parameters*: free variables, with sorts given
//! as type variables. A model instantiates every sort with `bool` (a
//! two-element domain) and every parameter with a closed value. The search is
//! untrusted and fast. The certificate is not: the kernel proves `⊢ qθ` for
//! every premise `q` the model must satisfy, and `⊢ ~Cθ` for a conclusion it
//! must falsify. Those theorems are hypothesis-free and depend only on the
//! postulate `EXCLUDED_MIDDLE` (ADR 0012).
//!
//! Why a certificate shows necessity: if `Γ ∖ {P} ⊢ C` were derivable, then
//! instantiating it with θ and discharging every premise with its certificate
//! would give `⊢ Cθ`, contradicting `⊢ ~Cθ` in a consistent logic.
//!
//! Limits: domain size 2 only, and parameters must have types built from
//! sorts and `bool` with `->`. "No countermodel found" is bounded evidence, not
//! a proof that a premise is unnecessary.

use canon_kernel::{Term, Thm, Type, View};
use canon_logic::{Logic, LogicError};
use std::collections::BTreeSet;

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
    /// Each parameter and its value, in core notation.
    pub assignment: Vec<(String, String)>,
    /// `⊢ qθ` for every premise the model satisfies, in input order.
    pub premises: Vec<Thm>,
    /// `⊢ ~Cθ` when the model must falsify a conclusion.
    pub negated_conclusion: Option<Thm>,
}

/// The audit verdict for one premise of a claim.
#[derive(Clone, Debug)]
pub enum Necessity {
    /// A kernel-certified countermodel: the other premises hold and the claim fails.
    Needed(Certificate),
    /// No countermodel with a two-element domain. Bounded evidence only.
    NotShownNecessary,
}

/// Search cap on the number of assignments tried.
pub const MAX_ASSIGNMENTS: u64 = 1 << 22;

// ---- untrusted fast evaluation over the two-element domain ----

#[derive(Clone, Debug, PartialEq, Eq)]
enum Val {
    B(bool),
    /// A function on the domain: [value at F, value at T].
    F(Box<[Val; 2]>),
}

fn values_of(ty: &Type) -> Option<Vec<Val>> {
    if ty.is_bool() {
        return Some(vec![Val::B(false), Val::B(true)]);
    }
    let (dom, cod) = ty.dest_fun()?;
    if !dom.is_bool() {
        return None;
    }
    let cs = values_of(cod)?;
    let mut out = Vec::new();
    for a in &cs {
        for b in &cs {
            out.push(Val::F(Box::new([a.clone(), b.clone()])));
        }
    }
    Some(out)
}

fn apply(f: &Val, x: &Val) -> Option<Val> {
    match (f, x) {
        (Val::F(arr), Val::B(b)) => Some(arr[usize::from(*b)].clone()),
        _ => None,
    }
}

fn value(t: &Term, env: &mut Vec<(Term, Val)>) -> Option<Val> {
    match t.view() {
        View::Free(..) => env
            .iter()
            .rev()
            .find(|(v, _)| v == t)
            .map(|(_, x)| x.clone()),
        View::Const(n, _) => match &**n {
            "T" => Some(Val::B(true)),
            "F" => Some(Val::B(false)),
            _ => None,
        },
        View::Abs(_, ty) => {
            if !ty.is_bool() {
                return None;
            }
            let name = format!("#{}", env.len());
            let (v, body) = t.dest_abs(&name)?.ok()?;
            let mut at = |b: bool| {
                env.push((v.clone(), Val::B(b)));
                let r = value(&body, env);
                env.pop();
                r
            };
            Some(Val::F(Box::new([at(false)?, at(true)?])))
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
                let b = |x: &Term, env: &mut Vec<(Term, Val)>| match value(x, env)? {
                    Val::B(b) => Some(b),
                    Val::F(_) => None,
                };
                return match (&**n, args.as_slice()) {
                    ("not", [a]) => Some(Val::B(!b(a, env)?)),
                    ("and", [a, c]) => Some(Val::B(b(a, env)? && b(c, env)?)),
                    ("or", [a, c]) => Some(Val::B(b(a, env)? || b(c, env)?)),
                    ("imp", [a, c]) => Some(Val::B(!b(a, env)? || b(c, env)?)),
                    ("=", [a, c]) => Some(Val::B(value(a, env)? == value(c, env)?)),
                    (q @ ("forall" | "exists"), [p]) => match value(p, env)? {
                        Val::F(arr) => {
                            let (x, y) = (arr[0] == Val::B(true), arr[1] == Val::B(true));
                            Some(Val::B(if q == "forall" { x && y } else { x || y }))
                        }
                        Val::B(_) => None,
                    },
                    _ => None,
                };
            }
            let mut f = value(head, env)?;
            for a in args {
                f = apply(&f, &value(a, env)?)?;
            }
            Some(f)
        }
    }
}

// ---- building and certifying models ----

/// Instantiate every type variable of `t` with `bool`.
fn at_bool(l: &Logic, t: &Term) -> R<Term> {
    let mut vars = BTreeSet::new();
    t.tyvars(&mut vars);
    let theta: Vec<(&str, Type)> = vars.iter().map(|v| (&**v, Type::bool())).collect();
    let th = l.thy.inst_type(&theta, &l.thy.refl(t)?)?;
    Ok(th.concl().dest_eq().expect("refl").0.clone())
}

/// A closed term denoting `v`: a function of `n` boolean arguments becomes
/// `\x0 … x(n-1). ⋁ rows` in disjunctive normal form, with no redexes.
fn term_of(l: &Logic, v: &Val) -> R<Term> {
    fn rows(v: &Val, bits: &mut Vec<bool>, out: &mut Vec<Vec<bool>>, arity: &mut usize) {
        match v {
            Val::B(b) => {
                *arity = bits.len();
                if *b {
                    out.push(bits.clone());
                }
            }
            Val::F(arr) => {
                for (bit, sub) in [(false, &arr[0]), (true, &arr[1])] {
                    bits.push(bit);
                    rows(sub, bits, out, arity);
                    bits.pop();
                }
            }
        }
    }
    let (mut table, mut arity) = (Vec::new(), 0);
    rows(v, &mut Vec::new(), &mut table, &mut arity);
    let xs: Vec<Term> = (0..arity)
        .map(|i| Term::free(&format!("x{i}"), Type::bool()))
        .collect::<Result<_, _>>()?;
    let not = l.konst("not")?;
    let mut body: Option<Term> = None;
    for row in &table {
        let mut conj: Option<Term> = None;
        for (x, &bit) in xs.iter().zip(row) {
            let lit = if bit { x.clone() } else { Term::comb(&not, x)? };
            conj = Some(match conj {
                None => lit,
                Some(c) => l.mk_binop("and", &c, &lit)?,
            });
        }
        let conj = match conj {
            Some(c) => c,
            None => l.konst("T")?,
        };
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

/// Parameters (free variables) of the formulas, in a stable order.
fn parameters(ts: &[Term]) -> R<Vec<Term>> {
    let mut vs = BTreeSet::new();
    for t in ts {
        t.free_vars(&mut vs);
    }
    vs.into_iter()
        .map(|(n, ty)| Ok(Term::free(&n, ty)?))
        .collect()
}

/// Find an assignment satisfying `holds` and falsifying `fails`, then certify it.
fn find(l: &Logic, holds: &[Term], fails: Option<&Term>) -> R<Option<Certificate>> {
    let holds: Vec<Term> = holds.iter().map(|t| at_bool(l, t)).collect::<R<_>>()?;
    let fails = fails.map(|t| at_bool(l, t)).transpose()?;
    let mut all = holds.clone();
    all.extend(fails.iter().cloned());
    let params = parameters(&all)?;
    let domains: Vec<Vec<Val>> = params
        .iter()
        .map(|p| {
            values_of(p.ty()).ok_or_else(|| {
                AuditError::Unsupported(format!(
                    "parameter type {:?} is outside the finite audit",
                    p.ty()
                ))
            })
        })
        .collect::<R<_>>()?;
    let total: u64 = domains.iter().map(|d| d.len() as u64).product();
    if total > MAX_ASSIGNMENTS {
        return Err(AuditError::Unsupported(format!(
            "{total} assignments exceed the search cap"
        )));
    }
    let mut idx = vec![0usize; params.len()];
    for _ in 0..total {
        let mut env: Vec<(Term, Val)> = params
            .iter()
            .zip(&idx)
            .zip(&domains)
            .map(|((p, &i), d)| (p.clone(), d[i].clone()))
            .collect();
        let truth = |t: &Term, env: &mut Vec<(Term, Val)>| match value(t, env) {
            Some(Val::B(b)) => Ok(b),
            _ => Err(AuditError::Unsupported(format!(
                "cannot evaluate {}",
                l.print(t)
            ))),
        };
        let mut ok = true;
        for h in &holds {
            if !truth(h, &mut env)? {
                ok = false;
                break;
            }
        }
        if ok && let Some(c) = &fails {
            ok = !truth(c, &mut env)?;
        }
        if ok {
            return certify(l, &holds, fails.as_ref(), &params, &env).map(Some);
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
    Ok(None)
}

fn certify(
    l: &Logic,
    holds: &[Term],
    fails: Option<&Term>,
    params: &[Term],
    env: &[(Term, Val)],
) -> R<Certificate> {
    let theta: Vec<(Term, Term)> = params
        .iter()
        .zip(env)
        .map(|(p, (_, v))| Ok((p.clone(), term_of(l, v)?)))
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
        assignment,
        premises,
        negated_conclusion,
    })
}

/// A certified model of all premises (a consistency witness), if one exists over two elements.
pub fn consistency(l: &Logic, premises: &[Term]) -> R<Option<Certificate>> {
    find(l, premises, None)
}

/// A certified model of the premises where `conclusion` is false, if one exists over two elements.
pub fn countermodel(l: &Logic, premises: &[Term], conclusion: &Term) -> R<Option<Certificate>> {
    find(l, premises, Some(conclusion))
}

/// For each premise, whether the claim needs it (a certified countermodel without it).
pub fn necessity(l: &Logic, premises: &[Term], conclusion: &Term) -> R<Vec<Necessity>> {
    (0..premises.len())
        .map(|i| {
            let rest: Vec<Term> = premises
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, p)| p.clone())
                .collect();
            Ok(match countermodel(l, &rest, conclusion)? {
                Some(c) => Necessity::Needed(c),
                None => Necessity::NotShownNecessary,
            })
        })
        .collect()
}
