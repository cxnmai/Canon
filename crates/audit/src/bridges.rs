//! Bridge premises: candidate hidden assumptions (experiment X11).
//!
//! When a claim does not follow, `bridges` searches a small space of simple
//! candidate premises and keeps those that would make it follow:
//! - universal implications between the argument's unary predicates over one
//!   sort, one representative per contrapositive class: `!x. P x ==> Q x`,
//!   `!x. Q x ==> P x`, `!x. P x ==> ~Q x`, `!x. ~P x ==> Q x`;
//! - the same four forms between boolean atoms;
//! - ground facts `P c`, `~P c`, `p`, `~p`;
//! - pairs of facts, only if no single candidate works (refuting a theory
//!   may need *all* its auxiliary assumptions: Duhem–Quine).
//!
//! A candidate qualifies when (1) the kernel proves the claim from the
//! premises plus the candidate, using the candidate; (2) the candidate alone
//! does not give the claim; (3) the premises plus the candidate have a
//! kernel-certified model, so the bridge does not work by making everything
//! follow vacuously. The search is untrusted; (1) and (3) are certificates.

use crate::{Certificate, Outcome, R, consistency};
use canon_kernel::{Term, Thm, Type, View};
use canon_logic::Logic;
use std::collections::BTreeSet;

/// A certified hidden-assumption candidate.
#[derive(Clone, Debug)]
pub struct Bridge {
    /// The assumed premises (one, or two facts).
    pub assumptions: Vec<Term>,
    /// Kernel theorem: premises used plus the assumptions entail the claim.
    pub proof: Thm,
    /// Kernel-certified model of all premises plus the assumptions.
    pub model: Certificate,
}

/// Candidate assumptions tried, at most.
pub const MAX_CANDIDATES: usize = 400;

/// Up to `max` certified bridges for `goal`, best first. A hidden assumption
/// should complete the stated argument, not replace it, so bridges whose
/// proof uses more of the stated premises rank first (X11b); then fewer
/// assumptions; then rules before facts.
pub fn bridges(
    l: &mut Logic,
    premises: &[Term],
    goal: &Term,
    max_domain: usize,
    max: usize,
) -> R<Vec<Bridge>> {
    let mut terms: Vec<&Term> = premises.iter().collect();
    terms.push(goal);
    let (rules, facts) = candidates(l, &terms)?;
    let mut found = Vec::new();
    let mut single_facts = Vec::new();
    for c in rules.iter().chain(&facts) {
        if let Some(b) = try_bridge(l, premises, goal, std::slice::from_ref(c), max_domain)? {
            if facts.contains(c) {
                single_facts.push(c.clone());
            }
            found.push(b);
        }
    }
    // Pairs of facts: refuting a theory may need all its auxiliaries.
    for (i, a) in facts.iter().enumerate() {
        for b in &facts[i + 1..] {
            if contradicts(a, b) || single_facts.contains(a) || single_facts.contains(b) {
                continue;
            }
            let pair = [a.clone(), b.clone()];
            if let Some(br) = try_bridge(l, premises, goal, &pair, max_domain)? {
                found.push(br);
            }
        }
    }
    let used = |b: &Bridge| {
        premises
            .iter()
            .filter(|p| b.proof.hyps().contains(p))
            .count()
    };
    // Stable sort keeps the candidate order within equal keys.
    found.sort_by_key(|b| (std::cmp::Reverse(used(b)), b.assumptions.len()));
    found.truncate(max);
    Ok(found)
}

fn try_bridge(
    l: &mut Logic,
    premises: &[Term],
    goal: &Term,
    assumptions: &[Term],
    max_domain: usize,
) -> R<Option<Bridge>> {
    if assumptions.iter().any(|a| premises.contains(a)) {
        return Ok(None);
    }
    let mut all = premises.to_vec();
    all.extend(assumptions.iter().cloned());
    let Some(proof) = l.prove(&all, goal)? else {
        return Ok(None);
    };
    // Every assumption must be used, and together they must not give the claim alone.
    if !assumptions.iter().all(|a| proof.hyps().contains(a))
        || l.prove(assumptions, goal)?.is_some()
    {
        return Ok(None);
    }
    match consistency(l, &all, max_domain)? {
        Outcome::Model(model) => Ok(Some(Bridge {
            assumptions: assumptions.to_vec(),
            proof,
            model,
        })),
        Outcome::NoModel { .. } => Ok(None),
    }
}

/// `p` and `~p`.
fn contradicts(a: &Term, b: &Term) -> bool {
    let neg = |x: &Term, y: &Term| {
        x.dest_comb().is_some_and(|(f, arg)| {
            arg == y && matches!(f.view(), View::Const(n, _) if &**n == "not")
        })
    };
    neg(a, b) || neg(b, a)
}

/// (rule candidates, fact candidates), deterministic order.
fn candidates(l: &Logic, terms: &[&Term]) -> R<(Vec<Term>, Vec<Term>)> {
    let mut frees = BTreeSet::new();
    for t in terms {
        t.free_vars(&mut frees);
    }
    let vars: Vec<Term> = frees
        .into_iter()
        .map(|(n, ty)| Term::free(&n, ty))
        .collect::<Result<_, _>>()?;
    let individual = |ty: &Type| !ty.is_bool() && ty.dest_fun().is_none();
    let preds: Vec<&Term> = vars
        .iter()
        .filter(|v| {
            v.ty()
                .dest_fun()
                .is_some_and(|(d, c)| individual(d) && c.is_bool())
        })
        .collect();
    let atoms: Vec<&Term> = vars.iter().filter(|v| v.ty().is_bool()).collect();
    let consts: Vec<&Term> = vars.iter().filter(|v| individual(v.ty())).collect();
    let not = l.konst("not")?;
    let neg = |t: &Term| Term::comb(&not, t);
    let imp = |a: &Term, b: &Term| l.mk_binop("imp", a, b);
    let mut rules = Vec::new();
    // Predicate rules over a shared sort.
    for (i, p) in preds.iter().enumerate() {
        for q in &preds[i + 1..] {
            let (dp, _) = p.ty().dest_fun().expect("predicate");
            let (dq, _) = q.ty().dest_fun().expect("predicate");
            if dp != dq {
                continue;
            }
            let x = fresh_var(dp, terms)?;
            let (px, qx) = (Term::comb(p, &x)?, Term::comb(q, &x)?);
            for body in [
                imp(&px, &qx)?,
                imp(&qx, &px)?,
                imp(&px, &neg(&qx)?)?,
                imp(&neg(&px)?, &qx)?,
            ] {
                let lam = Term::abs(&x, &body)?;
                let forall = Term::constant("forall", Type::fun(lam.ty().clone(), Type::bool())?)?;
                rules.push(Term::comb(&forall, &lam)?);
            }
        }
    }
    // Propositional rules.
    for (i, p) in atoms.iter().enumerate() {
        for q in &atoms[i + 1..] {
            rules.push(imp(p, q)?);
            rules.push(imp(q, p)?);
            rules.push(imp(p, &neg(q)?)?);
            rules.push(imp(&neg(p)?, q)?);
        }
    }
    // Facts.
    let mut facts = Vec::new();
    for a in &atoms {
        facts.push((*a).clone());
        facts.push(neg(a)?);
    }
    for p in &preds {
        let (dp, _) = p.ty().dest_fun().expect("predicate");
        for c in consts.iter().filter(|c| c.ty() == dp) {
            let pc = Term::comb(p, c)?;
            facts.push(neg(&pc)?);
            facts.push(pc);
        }
    }
    rules.truncate(MAX_CANDIDATES);
    facts.truncate(MAX_CANDIDATES);
    Ok((rules, facts))
}

/// A variable of type `ty` whose name occurs free in none of `terms`.
fn fresh_var(ty: &Type, terms: &[&Term]) -> R<Term> {
    let mut used = BTreeSet::new();
    for t in terms {
        t.free_vars(&mut used);
    }
    let mut name = String::from("x");
    while used.iter().any(|(n, _)| **n == *name) {
        name.push('\'');
    }
    Ok(Term::free(&name, ty.clone())?)
}
