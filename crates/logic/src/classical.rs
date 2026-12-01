//! Classical reasoning and a kernel-certified evaluator for closed formulas
//! over the booleans (ADR 0012). Excluded middle is the tracked postulate
//! `EXCLUDED_MIDDLE`, so every theorem that relies on it reports it.

use crate::{Logic, LogicError, R, shape};
use canon_kernel::{Term, Thm, Type, View};

impl Logic {
    /// The bool theory plus excluded middle, postulated as `EXCLUDED_MIDDLE`.
    pub fn new_classical() -> R<Logic> {
        let mut l = Logic::new()?;
        let p = l.parse("! p : bool. p \\/ ~ p")?;
        l.lem = Some(l.thy.new_postulate("EXCLUDED_MIDDLE", &p)?);
        Ok(l)
    }

    fn lem(&self) -> R<&Thm> {
        self.lem.as_ref().ok_or(LogicError::Shape(
            "classical logic is not enabled (use Logic::new_classical)",
        ))
    }

    /// `⊢ p \/ ~p` (uses `EXCLUDED_MIDDLE`).
    pub fn excluded_middle(&self, p: &Term) -> R<Thm> {
        self.spec(p, self.lem()?)
    }

    /// `Γ ⊢ ~p` to `Γ ⊢ p = F`.
    pub fn eqf_intro(&self, th: &Thm) -> R<Thm> {
        let thy = &self.thy;
        let (_, p) = th
            .concl()
            .dest_comb()
            .ok_or(LogicError::Shape("eqf_intro: not a negation"))?;
        let th1 = self.mp(&self.not_elim(th)?, &thy.assume(p)?)?; // Γ ∪ {p} ⊢ F
        let f = self.konst("F")?;
        let th2 = self.contr(p, &thy.assume(&f)?)?; // {F} ⊢ p
        self.sym(&thy.deduct_antisym(&th1, &th2)?)
    }

    /// `Γ ⊢ p = F` to `Γ ⊢ ~p`.
    pub fn eqf_elim(&self, th: &Thm) -> R<Thm> {
        let (p, _) = th
            .concl()
            .dest_eq()
            .ok_or(LogicError::Shape("eqf_elim: not an equation"))?;
        let f = self.thy.eq_mp(th, &self.thy.assume(p)?)?; // Γ ∪ {p} ⊢ F
        self.not_intro(&self.disch(p, &f)?)
    }

    /// From `Γ ∪ {~p} ⊢ F`, prove `Γ ⊢ p` (proof by contradiction; uses `EXCLUDED_MIDDLE`).
    pub fn ccontr(&self, p: &Term, th: &Thm) -> R<Thm> {
        let thy = &self.thy;
        let from_not = self.contr(p, th)?; // Γ ∪ {~p} ⊢ p
        self.disj_cases(&self.excluded_middle(p)?, &thy.assume(p)?, &from_not)
    }

    /// `⊢ (x = T) \/ (x = F)` for a boolean term `x` (uses `EXCLUDED_MIDDLE`).
    pub fn bool_cases(&self, x: &Term) -> R<Thm> {
        let thy = &self.thy;
        let (t, f) = (self.konst("T")?, self.konst("F")?);
        let (xt, xf) = (Term::mk_eq(x, &t)?, Term::mk_eq(x, &f)?);
        let not_x = Term::comb(&self.konst("not")?, x)?;
        let left = self.disj1(&self.eqt_intro(&thy.assume(x)?)?, &xf)?;
        let right = self.disj2(&xt, &self.eqf_intro(&thy.assume(&not_x)?)?)?;
        self.disj_cases(&self.excluded_middle(x)?, &left, &right)
    }

    // ---- evaluation of closed boolean formulas ----

    fn tf(&self, v: bool) -> R<Term> {
        self.konst(if v { "T" } else { "F" })
    }

    /// `⊢ ~φ` from a proof of `{φ} ⊢ F`.
    fn refute(&self, phi: &Term, f: &Thm) -> R<Thm> {
        self.not_intro(&self.disch(phi, f)?)
    }

    /// `⊢ (A op B) = W` for boolean constants `A`, `B`.
    fn bin_table(&self, op: &str, a: bool, b: bool) -> R<Thm> {
        let thy = &self.thy;
        let (ta, tb) = (self.tf(a)?, self.tf(b)?);
        let phi = if op == "=" {
            Term::mk_eq(&ta, &tb)?
        } else {
            self.mk_binop(op, &ta, &tb)?
        };
        let truth = self.truth();
        let h = || thy.assume(&phi);
        let fls = self.konst("F")?;
        let holds = match (op, a, b) {
            ("and", true, true) => Some(self.conj(truth, truth)?),
            ("or", true, _) => Some(self.disj1(truth, &tb)?),
            ("or", false, true) => Some(self.disj2(&ta, truth)?),
            ("imp", false, _) => Some(self.disch(&ta, &self.contr(&tb, &thy.assume(&fls)?)?)?),
            ("imp", true, true) => Some(self.disch(&ta, truth)?),
            ("=", x, y) if x == y => Some(thy.refl(&ta)?),
            _ => None,
        };
        if let Some(th) = holds {
            return self.eqt_intro(&th);
        }
        let f = match (op, a, b) {
            ("and", false, _) => self.conjunct1(&h()?)?,
            ("and", true, false) => self.conjunct2(&h()?)?,
            ("or", false, false) => {
                self.disj_cases(&h()?, &thy.assume(&fls)?, &thy.assume(&fls)?)?
            }
            ("imp", true, false) => self.mp(&h()?, truth)?,
            ("=", true, false) => thy.eq_mp(&h()?, truth)?,
            ("=", false, true) => thy.eq_mp(&self.sym(&h()?)?, truth)?,
            _ => return shape("bin_table: unknown operator"),
        };
        self.eqf_intro(&self.refute(&phi, &f)?)
    }

    /// `⊢ ~V = W` for a boolean constant `V`.
    fn not_table(&self, v: bool) -> R<Thm> {
        let thy = &self.thy;
        let fls = self.konst("F")?;
        if v {
            let phi = Term::comb(&self.konst("not")?, &self.tf(true)?)?;
            let f = self.mp(&self.not_elim(&thy.assume(&phi)?)?, self.truth())?;
            self.eqf_intro(&self.refute(&phi, &f)?)
        } else {
            self.eqt_intro(&self.not_intro(&self.disch(&fls, &thy.assume(&fls)?)?)?)
        }
    }

    /// From `(\x. body)` and a boolean constant, `⊢ (\x. body) V = body[V]`, returning `body[V]`.
    fn instance(&self, lam: &Term, v: bool) -> R<(Thm, Term)> {
        let red = self.head_beta(&Term::comb(lam, &self.tf(v)?)?)?;
        let (_, body) = red.concl().dest_eq().expect("equation");
        let body = body.clone();
        Ok((red, body))
    }

    /// From `{x = V}`, `⊢ body[x] = body[V]`, for `lam = \y. body[y]`.
    fn rewrite_case(&self, lam: &Term, x: &Term, v: bool, xv: &Thm) -> R<Thm> {
        let thy = &self.thy;
        let at_x = self.head_beta(&Term::comb(lam, x)?)?; // ⊢ lam x = body[x]
        let (at_v, _) = self.instance(lam, v)?; // ⊢ lam V = body[V]
        let ap = self.ap_term(lam, xv)?; // {x = V} ⊢ lam x = lam V
        Ok(thy.trans(&thy.trans(&self.sym(&at_x)?, &ap)?, &at_v)?)
    }

    /// `⊢ (! x:bool. body) = (body[T] /\ body[F])`.
    fn forall_bool(&self, t: &Term, lam: &Term) -> R<Thm> {
        let thy = &self.thy;
        let (_, a) = self.instance(lam, true)?;
        let (_, b) = self.instance(lam, false)?;
        let all = thy.assume(t)?;
        let dir1 = self.conj(
            &self.spec(&self.tf(true)?, &all)?,
            &self.spec(&self.tf(false)?, &all)?,
        )?;
        let ab = self.mk_binop("and", &a, &b)?;
        let hab = thy.assume(&ab)?;
        let x = self.fresh("x", &Type::bool(), &[t])?;
        let case = |v: bool, part: Thm| -> R<Thm> {
            let xv = thy.assume(&Term::mk_eq(&x, &self.tf(v)?)?)?;
            let eq = self.rewrite_case(lam, &x, v, &xv)?; // {x = V} ⊢ body[x] = body[V]
            Ok(thy.eq_mp(&self.sym(&eq)?, &part)?)
        };
        let ct = case(true, self.conjunct1(&hab)?)?;
        let cf = case(false, self.conjunct2(&hab)?)?;
        let body_x = self.disj_cases(&self.bool_cases(&x)?, &ct, &cf)?; // {a /\ b} ⊢ body[x]
        let dir2 = self.generalize(&x, &body_x)?; // {a /\ b} ⊢ ! x. body
        Ok(thy.deduct_antisym(&dir2, &dir1)?) // ⊢ t = rhs
    }

    /// `⊢ (? x:bool. body) = (body[T] \/ body[F])`.
    fn exists_bool(&self, t: &Term, lam: &Term) -> R<Thm> {
        let thy = &self.thy;
        let (_, a) = self.instance(lam, true)?;
        let (_, b) = self.instance(lam, false)?;
        let ab = self.mk_binop("or", &a, &b)?;
        let v = self.fresh("v", &Type::bool(), &[t, &ab])?;
        let (_, body_v) = self
            .head_beta(&Term::comb(lam, &v)?)?
            .concl()
            .dest_eq()
            .map(|(l, r)| (l.clone(), r.clone()))
            .expect("equation");
        let hv = thy.assume(&body_v)?;
        let case = |val: bool| -> R<Thm> {
            let xv = thy.assume(&Term::mk_eq(&v, &self.tf(val)?)?)?;
            let eq = self.rewrite_case(lam, &v, val, &xv)?; // {v = V} ⊢ body[v] = body[V]
            let got = thy.eq_mp(&eq, &hv)?; // {v = V, body[v]} ⊢ body[V]
            if val {
                self.disj1(&got, &b)
            } else {
                self.disj2(&a, &got)
            }
        };
        let inner = self.disj_cases(&self.bool_cases(&v)?, &case(true)?, &case(false)?)?;
        let dir1 = self.choose(&v, &thy.assume(t)?, &inner)?; // {t} ⊢ a \/ b
        let from_a = self.exists(t, &self.tf(true)?, &thy.assume(&a)?)?;
        let from_b = self.exists(t, &self.tf(false)?, &thy.assume(&b)?)?;
        let dir2 = self.disj_cases(&thy.assume(&ab)?, &from_a, &from_b)?; // {a \/ b} ⊢ t
        Ok(thy.deduct_antisym(&dir2, &dir1)?) // ⊢ t = rhs
    }

    /// Evaluate a closed formula built from T, F, ~, /\, \/, ==>, = (on booleans),
    /// quantifiers over bool and beta-redexes: returns `⊢ t = T` or `⊢ t = F`.
    pub fn eval(&self, t: &Term) -> R<Thm> {
        let thy = &self.thy;
        if let View::Const(n, _) = t.view()
            && (&**n == "T" || &**n == "F")
        {
            return Ok(thy.refl(t)?);
        }
        let hb = self.head_beta(t)?;
        let (_, r) = hb.concl().dest_eq().expect("equation");
        if r != t {
            let r = r.clone();
            return Ok(thy.trans(&hb, &self.eval(&r)?)?);
        }
        let mut args = Vec::new();
        let mut head = t;
        while let Some((f, x)) = head.dest_comb() {
            args.push(x.clone());
            head = f;
        }
        args.reverse();
        let View::Const(name, _) = head.view() else {
            return shape("eval: not a closed formula over the booleans");
        };
        let value = |th: &Thm| -> bool {
            matches!(th.concl().dest_eq().map(|(_, v)| v.view()), Some(View::Const(n, _)) if &**n == "T")
        };
        match (&**name, args.as_slice()) {
            ("not", [a]) => {
                let ta = self.eval(a)?;
                let step = self.ap_term(head, &ta)?;
                Ok(thy.trans(&step, &self.not_table(value(&ta))?)?)
            }
            (op @ ("and" | "or" | "imp" | "="), [a, b]) if a.ty().is_bool() => {
                let (ta, tb) = (self.eval(a)?, self.eval(b)?);
                let step = thy.mk_comb(&self.ap_term(head, &ta)?, &tb)?;
                Ok(thy.trans(&step, &self.bin_table(op, value(&ta), value(&tb))?)?)
            }
            (q @ ("forall" | "exists"), [lam]) if matches!(lam.view(), View::Abs(_, ty) if ty.is_bool()) =>
            {
                let conv = if q == "forall" {
                    self.forall_bool(t, lam)?
                } else {
                    self.exists_bool(t, lam)?
                };
                let (_, r) = conv.concl().dest_eq().expect("equation");
                let r = r.clone();
                Ok(thy.trans(&conv, &self.eval(&r)?)?)
            }
            _ => shape(
                "eval: unsupported construct (only T, F, ~, /\\, \\/, ==>, boolean =, and quantifiers over bool)",
            ),
        }
    }
}
