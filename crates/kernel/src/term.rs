//! Locally nameless, typed terms. Every term built through this API is
//! well-typed and locally closed (no dangling de Bruijn indices).
//! Equality and ordering ignore binder hints, so α-equivalence is `==`.

use crate::types::{Name, Type};
use crate::{KernelError, MAX_DEPTH};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

#[derive(Clone)]
pub struct Term(Arc<Node>);

struct Node {
    kind: Kind,
    ty: Type,
    /// Nesting depth; never above `MAX_DEPTH`.
    depth: u32,
    /// 1 + the largest dangling bound index, or 0 if none.
    loose: u32,
}

enum Kind {
    Free(Name),
    Bound(u32),
    Const(Name),
    Comb(Term, Term),
    /// (display hint, binder type, body with the binder as index 0)
    Abs(Name, Type, Term),
}

/// A read-only view of a term's head. Abstraction bodies are only reachable
/// through [`Term::dest_abs`], which opens them with a free variable.
#[derive(Debug)]
pub enum View<'a> {
    Free(&'a Name, &'a Type),
    Const(&'a Name, &'a Type),
    Comb(&'a Term, &'a Term),
    Abs(&'a Name, &'a Type),
}

type R<T> = Result<T, KernelError>;

impl Term {
    fn node(kind: Kind, ty: Type) -> R<Term> {
        let (depth, loose) = match &kind {
            Kind::Free(_) | Kind::Const(_) => (1, 0),
            Kind::Bound(i) => (1, i.checked_add(1).ok_or(KernelError::TooDeep)?),
            Kind::Comb(f, x) => (f.0.depth.max(x.0.depth) + 1, f.0.loose.max(x.0.loose)),
            Kind::Abs(_, _, b) => (b.0.depth + 1, b.0.loose.saturating_sub(1)),
        };
        if depth > MAX_DEPTH || ty.too_deep() {
            return Err(KernelError::TooDeep);
        }
        Ok(Term(Arc::new(Node {
            kind,
            ty,
            depth,
            loose,
        })))
    }

    pub fn free(name: &str, ty: Type) -> R<Term> {
        Term::node(Kind::Free(name.into()), ty)
    }

    /// A constant instance. Whether it is declared, and at an instance of its
    /// generic type, is checked by the theory when the term reaches a rule.
    pub fn constant(name: &str, ty: Type) -> R<Term> {
        Term::node(Kind::Const(name.into()), ty)
    }

    pub fn comb(f: &Term, x: &Term) -> R<Term> {
        let (dom, cod) = f.0.ty.dest_fun().ok_or(KernelError::NotAFunction)?;
        if *dom != x.0.ty {
            return Err(KernelError::TypeMismatch);
        }
        Term::node(Kind::Comb(f.clone(), x.clone()), cod.clone())
    }

    /// `λv. body`, binding every occurrence of the free variable `v` (same name and type).
    pub fn abs(v: &Term, body: &Term) -> R<Term> {
        let Kind::Free(name) = &v.0.kind else {
            return Err(KernelError::NotAVariable);
        };
        let closed = body.close(name, &v.0.ty, 0)?;
        Term::abs_raw(name.clone(), v.0.ty.clone(), closed)
    }

    fn abs_raw(hint: Name, bty: Type, body: Term) -> R<Term> {
        let ty = Type::fun(bty.clone(), body.0.ty.clone());
        Term::node(Kind::Abs(hint, bty, body), ty)
    }

    pub fn mk_eq(l: &Term, r: &Term) -> R<Term> {
        if l.0.ty != r.0.ty {
            return Err(KernelError::TypeMismatch);
        }
        let ty = l.0.ty.clone();
        let eq = Term::constant("=", Type::fun(ty.clone(), Type::fun(ty, Type::bool())))?;
        Term::comb(&Term::comb(&eq, l)?, r)
    }

    pub fn ty(&self) -> &Type {
        &self.0.ty
    }

    pub fn view(&self) -> View<'_> {
        match &self.0.kind {
            Kind::Free(n) => View::Free(n, &self.0.ty),
            Kind::Const(n) => View::Const(n, &self.0.ty),
            Kind::Comb(f, x) => View::Comb(f, x),
            Kind::Abs(h, t, _) => View::Abs(h, t),
            Kind::Bound(_) => unreachable!("public terms are locally closed"),
        }
    }

    pub fn dest_comb(&self) -> Option<(&Term, &Term)> {
        match &self.0.kind {
            Kind::Comb(f, x) => Some((f, x)),
            _ => None,
        }
    }

    /// `(l, r)` if this is `l = r`.
    pub fn dest_eq(&self) -> Option<(&Term, &Term)> {
        let (fl, r) = self.dest_comb()?;
        let (eq, l) = fl.dest_comb()?;
        match &eq.0.kind {
            Kind::Const(n) if &**n == "=" => Some((l, r)),
            _ => None,
        }
    }

    /// Open `λx. b` with the free variable `name`: returns `(name:τ, b[name/x])`.
    pub fn dest_abs(&self, name: &str) -> Option<R<(Term, Term)>> {
        let Kind::Abs(_, bty, body) = &self.0.kind else {
            return None;
        };
        Some(Term::free(name, bty.clone()).and_then(|v| Ok((v.clone(), body.open(&v, 0)?))))
    }

    /// `(λx. b) a` ↦ `b[a/x]`, if this is a redex.
    pub(crate) fn beta_reduce(&self) -> Option<R<Term>> {
        let (f, a) = self.dest_comb()?;
        match &f.0.kind {
            Kind::Abs(_, _, body) => Some(body.open(a, 0)),
            _ => None,
        }
    }

    pub(crate) fn is_locally_closed(&self) -> bool {
        self.0.loose == 0
    }

    /// Replace free variable `name:ty` by bound index `k` (k counts enclosing binders).
    fn close(&self, name: &Name, ty: &Type, k: u32) -> R<Term> {
        match &self.0.kind {
            Kind::Free(n) if n == name && self.0.ty == *ty => {
                Term::node(Kind::Bound(k), ty.clone())
            }
            Kind::Free(_) | Kind::Const(_) | Kind::Bound(_) => Ok(self.clone()),
            Kind::Comb(f, x) => Term::comb(&f.close(name, ty, k)?, &x.close(name, ty, k)?),
            Kind::Abs(h, bty, b) => {
                Term::abs_raw(h.clone(), bty.clone(), b.close(name, ty, k + 1)?)
            }
        }
    }

    /// Replace bound index `k` by the locally closed term `a`.
    fn open(&self, a: &Term, k: u32) -> R<Term> {
        if self.0.loose <= k {
            return Ok(self.clone());
        }
        match &self.0.kind {
            Kind::Bound(i) if *i == k => Ok(a.clone()),
            Kind::Free(_) | Kind::Const(_) | Kind::Bound(_) => Ok(self.clone()),
            Kind::Comb(f, x) => Term::comb(&f.open(a, k)?, &x.open(a, k)?),
            Kind::Abs(h, bty, b) => Term::abs_raw(h.clone(), bty.clone(), b.open(a, k + 1)?),
        }
    }

    /// Simultaneous substitution of free variables by locally closed terms of the same type.
    pub(crate) fn subst(&self, theta: &BTreeMap<(Name, Type), Term>) -> R<Term> {
        match &self.0.kind {
            Kind::Free(n) => Ok(theta
                .get(&(n.clone(), self.0.ty.clone()))
                .cloned()
                .unwrap_or_else(|| self.clone())),
            Kind::Const(_) | Kind::Bound(_) => Ok(self.clone()),
            Kind::Comb(f, x) => Term::comb(&f.subst(theta)?, &x.subst(theta)?),
            Kind::Abs(h, bty, b) => Term::abs_raw(h.clone(), bty.clone(), b.subst(theta)?),
        }
    }

    /// Instantiate type variables everywhere in the term.
    pub(crate) fn inst_type(&self, theta: &BTreeMap<Name, Type>) -> R<Term> {
        match &self.0.kind {
            Kind::Free(n) => Term::node(Kind::Free(n.clone()), self.0.ty.subst(theta)),
            Kind::Const(n) => Term::node(Kind::Const(n.clone()), self.0.ty.subst(theta)),
            Kind::Bound(i) => Term::node(Kind::Bound(*i), self.0.ty.subst(theta)),
            Kind::Comb(f, x) => Term::comb(&f.inst_type(theta)?, &x.inst_type(theta)?),
            Kind::Abs(h, bty, b) => Term::abs_raw(h.clone(), bty.subst(theta), b.inst_type(theta)?),
        }
    }

    /// Free variables as (name, type) pairs.
    pub fn free_vars(&self, out: &mut BTreeSet<(Name, Type)>) {
        match &self.0.kind {
            Kind::Free(n) => {
                out.insert((n.clone(), self.0.ty.clone()));
            }
            Kind::Const(_) | Kind::Bound(_) => {}
            Kind::Comb(f, x) => {
                f.free_vars(out);
                x.free_vars(out);
            }
            Kind::Abs(_, _, b) => b.free_vars(out),
        }
    }

    pub fn has_free(&self, name: &Name, ty: &Type) -> bool {
        match &self.0.kind {
            Kind::Free(n) => n == name && self.0.ty == *ty,
            Kind::Const(_) | Kind::Bound(_) => false,
            Kind::Comb(f, x) => f.has_free(name, ty) || x.has_free(name, ty),
            Kind::Abs(_, _, b) => b.has_free(name, ty),
        }
    }

    /// Every type variable occurring anywhere in the term.
    pub fn tyvars(&self, out: &mut BTreeSet<Name>) {
        match &self.0.kind {
            Kind::Free(_) | Kind::Const(_) | Kind::Bound(_) => self.0.ty.tyvars(out),
            Kind::Comb(f, x) => {
                f.tyvars(out);
                x.tyvars(out);
            }
            Kind::Abs(_, bty, b) => {
                bty.tyvars(out);
                b.tyvars(out);
            }
        }
    }

    /// Visit every node with its type: `(constant name if a constant, type)`.
    pub(crate) fn for_each_node(&self, f: &mut dyn FnMut(Option<&Name>, &Type) -> R<()>) -> R<()> {
        match &self.0.kind {
            Kind::Const(n) => f(Some(n), &self.0.ty),
            Kind::Free(_) | Kind::Bound(_) => f(None, &self.0.ty),
            Kind::Comb(g, x) => {
                g.for_each_node(f)?;
                x.for_each_node(f)
            }
            Kind::Abs(_, bty, b) => {
                f(None, bty)?;
                b.for_each_node(f)
            }
        }
    }
}

fn tag(k: &Kind) -> u8 {
    match k {
        Kind::Free(_) => 0,
        Kind::Bound(_) => 1,
        Kind::Const(_) => 2,
        Kind::Comb(..) => 3,
        Kind::Abs(..) => 4,
    }
}

impl Ord for Term {
    fn cmp(&self, o: &Self) -> Ordering {
        if Arc::ptr_eq(&self.0, &o.0) {
            return Ordering::Equal;
        }
        match (&self.0.kind, &o.0.kind) {
            (Kind::Free(a), Kind::Free(b)) | (Kind::Const(a), Kind::Const(b)) => {
                a.cmp(b).then_with(|| self.0.ty.cmp(&o.0.ty))
            }
            (Kind::Bound(i), Kind::Bound(j)) => i.cmp(j).then_with(|| self.0.ty.cmp(&o.0.ty)),
            (Kind::Comb(f, x), Kind::Comb(g, y)) => f.cmp(g).then_with(|| x.cmp(y)),
            // Binder hints are ignored: α-equivalent terms compare equal.
            (Kind::Abs(_, s, b), Kind::Abs(_, t, c)) => s.cmp(t).then_with(|| b.cmp(c)),
            (a, b) => tag(a).cmp(&tag(b)),
        }
    }
}

impl PartialOrd for Term {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl PartialEq for Term {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}

impl Eq for Term {}

impl fmt::Debug for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0.kind {
            Kind::Free(n) => write!(f, "{n}"),
            Kind::Const(n) => write!(f, "{n}"),
            Kind::Bound(i) => write!(f, "#{i}"),
            Kind::Comb(g, x) => write!(f, "({g:?} {x:?})"),
            Kind::Abs(h, t, b) => write!(f, "(\\{h}:{t:?}. {b:?})"),
        }
    }
}
