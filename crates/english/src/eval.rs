use canon_kernel::{Term, Type};
use canon_logic::Logic;

use crate::lexicon::Lexicon;
use crate::parse::{Ast, Noun, Obj, Q, Subj, Vp};
use crate::{EnglishError, lg};

type R<T> = Result<T, EnglishError>;

const MAX_READINGS: usize = 16;

#[derive(Clone)]
enum Bearer {
    Quant {
        q: Q,
        var: Term,
        restr: Option<Term>,
    },
    Neg,
}

pub(crate) struct Eval<'a> {
    l: &'a Logic,
    lex: &'a Lexicon,
    fresh: usize,
}

impl<'a> Eval<'a> {
    pub fn new(l: &'a Logic, lex: &'a Lexicon) -> Self {
        Eval { l, lex, fresh: 0 }
    }

    pub fn readings(&mut self, ast: &Ast) -> R<Vec<Term>> {
        match ast {
            Ast::Atom(t) => Ok(vec![t.clone()]),
            Ast::Svo(s, v) => self.svo(s, v),
            Ast::There { noun, rel } => Ok(vec![self.there(noun, rel.as_deref())?]),
            Ast::Not(a) => self.readings(a)?.iter().map(|t| self.not(t)).collect(),
            Ast::If(a, b) => self.pair("imp", a, b),
            Ast::And(a, b) => self.pair("and", a, b),
            Ast::Or(a, b) => self.pair("or", a, b),
            Ast::Iff(a, b) => {
                let (ra, rb) = (self.readings(a)?, self.readings(b)?);
                let mut out = Vec::new();
                for x in &ra {
                    for y in &rb {
                        out.push(
                            Term::mk_eq(x, y)
                                .map_err(|e| EnglishError::Unsupported(format!("{e:?}")))?,
                        );
                    }
                }
                Ok(out)
            }
        }
    }

    fn pair(&mut self, op: &str, a: &Ast, b: &Ast) -> R<Vec<Term>> {
        let (ra, rb) = (self.readings(a)?, self.readings(b)?);
        if ra.len() * rb.len() > MAX_READINGS {
            return Err(EnglishError::Unsupported(
                "too many scope readings in one sentence; split it into several sentences".into(),
            ));
        }
        let mut out = Vec::new();
        for x in &ra {
            for y in &rb {
                out.push(self.l.mk_binop(op, x, y).map_err(lg)?);
            }
        }
        Ok(out)
    }

    fn not(&self, t: &Term) -> R<Term> {
        Term::comb(&self.l.konst("not").map_err(lg)?, t).map_err(lg)
    }

    fn app(&self, f: &Term, args: &[&Term]) -> R<Term> {
        let mut t = f.clone();
        for a in args {
            t = Term::comb(&t, a).map_err(lg)?;
        }
        Ok(t)
    }

    /// A fresh variable of type `dom`.
    fn var(&mut self, dom: &Type) -> R<Term> {
        const BASE: [&str; 6] = ["x", "y", "z", "u", "v", "w"];
        loop {
            let i = self.fresh;
            self.fresh += 1;
            let name = if i < BASE.len() {
                BASE[i].to_owned()
            } else {
                format!("x{i}")
            };
            if !self.lex.symbols.contains(&name) {
                return Term::free(&name, dom.clone()).map_err(lg);
            }
        }
    }

    /// The argument type of a predicate or noun.
    fn dom(pred: &Term) -> R<Type> {
        pred.ty()
            .dest_fun()
            .map(|(d, _)| d.clone())
            .ok_or_else(|| EnglishError::Logic("noun is not a predicate".into()))
    }

    fn wrap(&self, b: &Bearer, core: &Term) -> R<Term> {
        let l = self.l;
        let Bearer::Quant { q, var, restr } = b else {
            return self.not(core);
        };
        let bool_ = Type::bool();
        let quant = |name: &str, body: &Term| -> R<Term> {
            let lam = Term::abs(var, body).map_err(lg)?;
            let ty = Type::fun(
                Type::fun(var.ty().clone(), bool_.clone()).map_err(lg)?,
                bool_.clone(),
            )
            .map_err(lg)?;
            let c = Term::constant(name, ty).map_err(lg)?;
            Term::comb(&c, &lam).map_err(lg)
        };
        let guard = |op: &str, c: &Term| -> R<Term> {
            match restr {
                Some(r) => l.mk_binop(op, r, c).map_err(lg),
                None => Ok(c.clone()),
            }
        };
        match q {
            Q::Every => quant("forall", &guard("imp", core)?),
            Q::No => quant("forall", &guard("imp", &self.not(core)?)?),
            Q::Some => quant("exists", &guard("and", core)?),
        }
    }

    /// The atom of a verb phrase for subject term `s`, plus its own bearers
    /// (negation, then a quantified object).
    fn vp_parts(&mut self, s: &Term, vp: &Vp) -> R<(Term, Vec<Bearer>)> {
        let mut bearers = Vec::new();
        if vp.neg {
            bearers.push(Bearer::Neg);
        }
        let atom = match &vp.obj {
            None => self.app(&vp.pred, &[s])?,
            Some(Obj::Refl) => self.app(&vp.pred, &[s, s])?,
            Some(Obj::Name(o)) => self.app(&vp.pred, &[s, o])?,
            Some(Obj::Quant(q, noun, rel)) => {
                let y = self.var(&Self::dom(noun)?)?;
                let mut restr = self.app(noun, &[&y])?;
                if let Some(r) = rel {
                    let b = self.island_all(r, &y)?;
                    restr = self.l.mk_binop("and", &restr, &b).map_err(lg)?;
                }
                bearers.push(Bearer::Quant {
                    q: *q,
                    var: y.clone(),
                    restr: Some(restr),
                });
                self.app(&vp.pred, &[s, &y])?
            }
        };
        Ok((atom, bearers))
    }

    fn fold(&self, order: &[Bearer], atom: &Term) -> R<Term> {
        let mut t = atom.clone();
        for b in order.iter().rev() {
            t = self.wrap(b, &t)?;
        }
        Ok(t)
    }

    /// Conjoined relative-clause verb phrases, each an island.
    fn island_all(&mut self, vps: &[Vp], head: &Term) -> R<Term> {
        let mut parts = Vec::new();
        for v in vps {
            parts.push(self.island(v, head)?);
        }
        let mut acc = parts.pop().expect("a relative clause has a verb phrase");
        while let Some(a) = parts.pop() {
            acc = self.l.mk_binop("and", &a, &acc).map_err(lg)?;
        }
        Ok(acc)
    }

    /// A relative clause: an island, one reading only.
    fn island(&mut self, vp: &Vp, head: &Term) -> R<Term> {
        let (atom, bearers) = self.vp_parts(head, vp)?;
        if bearers.len() > 1 {
            return Err(EnglishError::Unsupported(
                "a relative clause with both a negation and a quantified object has two readings; rewrite it as a separate sentence".into(),
            ));
        }
        self.fold(&bearers, &atom)
    }

    fn there(&mut self, noun: &Noun, rel: Option<&[Vp]>) -> R<Term> {
        let (dom, noun_pred) = match noun {
            Noun::Pred(t) => (Self::dom(t)?, Some(t)),
            Noun::Domain(ty) => (ty.clone(), None),
            Noun::Any => match rel {
                Some(r) => (Self::dom(&r[0].pred)?, None),
                None => {
                    return Err(EnglishError::Logic(
                        "`there is` needs a noun or `that`".into(),
                    ));
                }
            },
        };
        let x = self.var(&dom)?;
        let mut parts = Vec::new();
        if let Some(n) = noun_pred {
            parts.push(self.app(n, &[&x])?);
        }
        if let Some(r) = rel {
            parts.push(self.island_all(r, &x)?);
        }
        let mut body = parts
            .pop()
            .ok_or_else(|| EnglishError::Logic("empty `there is`".into()))?;
        while let Some(a) = parts.pop() {
            body = self.l.mk_binop("and", &a, &body).map_err(lg)?;
        }
        self.wrap(
            &Bearer::Quant {
                q: Q::Some,
                var: x,
                restr: None,
            },
            &body,
        )
    }

    fn svo(&mut self, s: &Subj, vp: &Vp) -> R<Vec<Term>> {
        let mut bearers = Vec::new();
        let subj = match s {
            Subj::Name(t) => t.clone(),
            Subj::Quant { q, noun, rel } => {
                let (dom, noun_pred) = match noun {
                    Noun::Pred(t) => (Self::dom(t)?, Some(t)),
                    Noun::Domain(ty) => (ty.clone(), None),
                    Noun::Any => (
                        Self::dom(rel.as_ref().map_or(&vp.pred, |r| &r[0].pred))?,
                        None,
                    ),
                };
                let x = self.var(&dom)?;
                let mut restr = noun_pred.map(|n| self.app(n, &[&x])).transpose()?;
                if let Some(r) = rel {
                    let b = self.island_all(r, &x)?;
                    restr = Some(match restr {
                        Some(n) => self.l.mk_binop("and", &n, &b).map_err(lg)?,
                        None => b,
                    });
                }
                bearers.push(Bearer::Quant {
                    q: *q,
                    var: x.clone(),
                    restr,
                });
                x
            }
        };
        let (atom, rest) = self.vp_parts(&subj, vp)?;
        bearers.extend(rest);
        if bearers.len() > 2 {
            return Err(EnglishError::Unsupported(
                "more than two scope bearers (every/some/no/not) in one clause; split it, e.g. with `it is not the case that …`".into(),
            ));
        }
        let mut orders = vec![bearers.clone()];
        if bearers.len() == 2 {
            orders.push(vec![bearers[1].clone(), bearers[0].clone()]);
        }
        let mut out: Vec<Term> = Vec::new();
        for o in &orders {
            let t = self.fold(o, &atom)?;
            if !out.contains(&t) {
                out.push(t);
            }
        }
        Ok(out)
    }
}
