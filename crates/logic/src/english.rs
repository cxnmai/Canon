//! Verbalizer: core-notation terms to English, so audit output and premise
//! confirmations are readable by non-logicians. Untrusted presentation only;
//! it never touches the kernel's trust boundary.
//!
//! # Glosses
//! A [`Glosses`] map says how to speak a vocabulary word:
//! - unary predicate `p`: `x <phrase>` (`"is a detainee"`, `"deserves POW status"`);
//! - relation `r`: `x <phrase> y` (`"shaves"`);
//! - bool atom: the whole sentence (`"the theory is true"`);
//! - individual: its name (`"Dana"`).
//! - a constant with shape `m r p w` (a modal such as `must`): the verb, read
//!   `it <gloss> be that <p at w>`.
//!
//! # Defaults (no gloss)
//! - bool atom `some_flag`: `some flag holds` (`_` becomes a space);
//! - predicate / relation / function `f` applied to `a, b`: `f(a, b)`, verbatim;
//! - individuals: their name; bound variables: the binder's name, primed when
//!   it would clash with a free name or an enclosing binder;
//! - a lambda `\x. x = c \/ x = d` is the set `{c, d}`; `\x. F` is `nobody`,
//!   `\x. T` is `everybody`; any other bool lambda is `{x | sentence}`.
//!
//! # Quantifiers
//! A predicate-guarded `! x. P x ==> Q` with glossed `P`, `Q` reads
//! `every detainee is a lawful combatant` (when `P`'s gloss is `is a(n) N`) or
//! `everything that deserves POW status is a lawful combatant`; with a negated
//! `Q`, `no detainee is a lawful combatant` (never the scope-ambiguous
//! "every ... is not"). Existentials read `some detainee is a lawful
//! combatant`. Anything else is `for every x, ...` / `for every N x, ...` /
//! `for every x such that G, ...` / `there is some x such that ...`.
//! The domain noun is the type variable's name when it is a word (`'person`),
//! else `thing`.
//!
//! # Grouping
//! Connectives are always explicit: `both A and B`, `either A or B`,
//! `A, B, and C` (antecedents), `all of A, B, and C`, `at least one of ...`,
//! `if A, then B`, `A exactly when B`. A group whose operands are themselves
//! groups is delimited with a comma on the left operand
//! (`both either A or B, and C`); anything deeper, and every `if`/`exactly
//! when`/quantifier/modal sentence used as an operand, goes in parentheses.
//! Negation of a glossed predicate is spoken on its verb phrase ([`negate_vp`]:
//! `is not a detainee`, `does not deserve POW status`); bool-atom sentences are
//! negated at their first `is`/`are`/`has`/`can`/`will`; anything else is
//! `it is not the case that ...`. Glosses follow ADR 0014.
//!
//! The first word of a bool sentence is capitalized when it is a lowercase
//! word of two or more letters, or the article `a` (not a symbol named `a`), and the sentence ends
//! with a period.

use crate::Logic;
use canon_kernel::{Term, Type, TypeKind, View};
use std::collections::{BTreeMap, BTreeSet};

/// How to say a vocabulary word. Unary predicate `p`: `x <phrase>` ("is a
/// detainee", "deserves POW status"). Relation `r`: `x <phrase> y` ("shaves").
/// Bool atom: the whole sentence ("the theory is true"). Individual: its name
/// ("Dana").
#[derive(Clone, Debug, Default)]
pub struct Glosses(pub BTreeMap<String, String>);

/// Verbalize `t`: a bool term becomes a capitalized sentence ending in a
/// period; any other term becomes a noun phrase.
pub fn english(l: &Logic, t: &Term, g: &Glosses) -> String {
    let mut fv = BTreeSet::new();
    t.free_vars(&mut fv);
    let mut cx = Cx {
        l,
        g,
        frees: fv.into_iter().map(|(n, _)| n.to_string()).collect(),
        scope: Vec::new(),
    };
    if t.ty().is_bool() {
        let symbol_a = cx.frees.iter().any(|f| f == "a");
        finish(&cx.sent(t).s, symbol_a)
    } else {
        cx.text(t)
    }
}

/// `symbol_a`: the formula has a symbol named `a`, so a leading `a` may be
/// that symbol (kept as written) rather than the article.
fn finish(s: &str, symbol_a: bool) -> String {
    let first: String = s.chars().take_while(|c| !c.is_whitespace()).collect();
    let cap = first == "a" && !symbol_a
        || first.chars().count() >= 2
            && first.chars().all(|c| c.is_alphabetic() && c.is_lowercase());
    let mut out = String::with_capacity(s.len() + 1);
    let mut cs = s.chars();
    if let (true, Some(c)) = (cap, cs.next()) {
        out.extend(c.to_uppercase());
        out.push_str(cs.as_str());
    } else {
        out.push_str(s);
    }
    out.push('.');
    out
}

/// A rendered sentence. `lv`: 0 = self-delimiting atom; 1 = a group of atoms;
/// 2 = anything else (parenthesized when used as an operand). `open`: the text
/// runs to the end of the sentence (`if ..., then ...`, quantifiers, modals).
#[derive(Clone)]
struct Frag {
    s: String,
    lv: u8,
    open: bool,
}

fn atomf(s: String) -> Frag {
    Frag {
        s,
        lv: 0,
        open: false,
    }
}

/// An atomic sentence and, when it has one, its negation spoken on the verb.
struct Atom {
    f: Frag,
    neg: Option<String>,
}

enum K<'a> {
    And(&'a Term, &'a Term),
    Or(&'a Term, &'a Term),
    Imp(&'a Term, &'a Term),
    Iff(&'a Term, &'a Term),
    Not(&'a Term),
    All(&'a Term),
    Ex(&'a Term),
    True,
    False,
    Other,
}

/// How a quantified body speaks about the bound variable.
struct Guard {
    noun: Option<String>,
    vp: Option<String>,
}

enum Qf {
    Pos(String),
    Neg(String),
    Gen,
}

struct Cx<'a> {
    l: &'a Logic,
    g: &'a Glosses,
    frees: BTreeSet<String>,
    scope: Vec<String>,
}

fn spine(t: &Term) -> (&Term, Vec<&Term>) {
    let mut args = Vec::new();
    let mut h = t;
    while let Some((f, x)) = h.dest_comb() {
        args.push(x);
        h = f;
    }
    args.reverse();
    (h, args)
}

fn is_var(t: &Term, name: &str) -> bool {
    matches!(t.view(), View::Free(n, _) if &**n == name)
}

fn mentions(t: &Term, v: &Term) -> bool {
    match v.view() {
        View::Free(n, ty) => t.has_free(n, ty),
        _ => false,
    }
}

fn paren(s: &str) -> String {
    format!("({s})")
}

fn wrap(f: &Frag) -> String {
    if f.lv == 2 { paren(&f.s) } else { f.s.clone() }
}

/// No connective words that would make a textual negation insertion unsafe.
fn simple_phrase(s: &str) -> bool {
    [" and ", " or ", " if ", " that ", " then ", ","]
        .iter()
        .all(|w| !s.contains(w))
}

/// Negate a third-person singular verb phrase that follows its subject:
/// `is X` gives `is not X`, `has X` gives `does not have X`, `can X` gives
/// `cannot X`, `will X` gives `will not X`, and any other `Vs X` gives
/// `does not V X` (`deserves POW status` gives `does not deserve POW status`).
pub fn negate_vp(vp: &str) -> String {
    let (verb, rest) = vp.split_once(' ').map_or((vp, ""), |(v, r)| (v, r));
    let tail = if rest.is_empty() {
        String::new()
    } else {
        format!(" {rest}")
    };
    match verb {
        "is" | "are" | "was" | "were" => return format!("{verb} not{tail}"),
        "has" => return format!("does not have{tail}"),
        "can" => return format!("cannot{tail}"),
        "will" | "would" | "should" | "must" | "may" | "might" => {
            return format!("{verb} not{tail}");
        }
        "does" => return format!("does not do{tail}"),
        "goes" => return format!("does not go{tail}"),
        _ => {}
    }
    let base = if let Some(stem) = verb.strip_suffix("ies") {
        format!("{stem}y")
    } else if ["sses", "shes", "ches", "xes", "zes", "oes"]
        .iter()
        .any(|e| verb.ends_with(e))
    {
        verb[..verb.len() - 2].to_string()
    } else if let Some(stem) = verb.strip_suffix('s') {
        stem.to_string()
    } else {
        verb.to_string()
    };
    format!("does not {base}{tail}")
}

/// Negate a whole sentence by its first auxiliary verb.
fn negate_sentence(s: &str) -> Option<String> {
    if !simple_phrase(s) {
        return None;
    }
    let (at, head, repl) = [
        (" is ", " is not "),
        (" are ", " are not "),
        (" has ", " does not have "),
        (" can ", " cannot "),
        (" will ", " will not "),
    ]
    .into_iter()
    .filter_map(|(h, r)| s.find(h).map(|i| (i, h, r)))
    .min_by_key(|(i, _, _)| *i)?;
    Some(format!("{}{}{}", &s[..at], repl, &s[at + head.len()..]))
}

fn noun_of(vp: &str) -> Option<&str> {
    vp.strip_prefix("is a ")
        .or_else(|| vp.strip_prefix("is an "))
}

fn type_word(ty: &Type) -> String {
    match ty.kind() {
        TypeKind::Var(n) => {
            let n = n.trim_start_matches('\'');
            if n.chars().count() >= 2 && n.chars().all(char::is_alphabetic) {
                return n.to_string();
            }
        }
        TypeKind::App(op, args)
            if args.is_empty() && &**op != "bool" && op.chars().count() >= 2 =>
        {
            return op.to_string();
        }
        TypeKind::App(..) => {}
    }
    "thing".to_string()
}

fn article(w: &str) -> &'static str {
    if w.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}

/// ("every ...", "no ...", "some ...") for a domain word.
fn dets(word: &str) -> (String, String, String) {
    if word == "thing" {
        ("everything".into(), "nothing".into(), "something".into())
    } else {
        (
            format!("every {word}"),
            format!("no {word}"),
            format!("some {word}"),
        )
    }
}

impl<'a> Cx<'a> {
    fn kind<'t>(&self, t: &'t Term) -> K<'t> {
        if let Some((l, r)) = t.dest_eq() {
            return if l.ty().is_bool() {
                K::Iff(l, r)
            } else {
                K::Other
            };
        }
        let (h, args) = spine(t);
        let View::Const(n, _) = h.view() else {
            return K::Other;
        };
        if self.l.user_definition(n).is_some() {
            return K::Other;
        }
        match (&**n, args.as_slice()) {
            ("and", [a, b]) => K::And(a, b),
            ("or", [a, b]) => K::Or(a, b),
            ("imp", [a, b]) => K::Imp(a, b),
            ("not", [a]) => K::Not(a),
            ("forall", [f]) => K::All(f),
            ("exists", [f]) => K::Ex(f),
            ("T", []) => K::True,
            ("F", []) => K::False,
            _ => K::Other,
        }
    }

    fn gloss(&self, name: &str) -> Option<&'a str> {
        if self.scope.iter().any(|s| s == name) {
            return None;
        }
        self.g.0.get(name).map(String::as_str)
    }

    /// Open a binder with a fresh name: `(name, body)`. Pushes the scope; the
    /// caller pops it.
    fn open(&mut self, abs: &Term) -> Option<(String, Term, Term)> {
        let View::Abs(h, _) = abs.view() else {
            return None;
        };
        let mut name = if h.is_empty() {
            "x".to_string()
        } else {
            h.to_string()
        };
        while self.frees.contains(&name) || self.scope.contains(&name) {
            name.push('\'');
        }
        let (v, body) = abs.dest_abs(&name)?.ok()?;
        self.scope.push(name.clone());
        Some((name, v, body))
    }

    fn fallback(&self, t: &Term) -> Frag {
        atomf(self.l.print(t))
    }

    fn flatten<'t>(&self, t: &'t Term, and: bool, out: &mut Vec<&'t Term>) {
        match (self.kind(t), and) {
            (K::And(a, b), true) | (K::Or(a, b), false) => {
                self.flatten(a, and, out);
                self.flatten(b, and, out);
            }
            _ => out.push(t),
        }
    }

    fn sent(&mut self, t: &Term) -> Frag {
        match self.kind(t) {
            K::And(..) => self.group(t, true),
            K::Or(..) => self.group(t, false),
            K::Imp(a, b) => self.imp(a, b),
            K::Iff(a, b) => {
                let l = self.sent(a);
                let r = self.sent(b);
                let ls = if l.lv >= 1 { paren(&l.s) } else { l.s };
                Frag {
                    s: format!("{ls} exactly when {}", wrap(&r)),
                    lv: 2,
                    open: false,
                }
            }
            K::Not(a) => self.not(a),
            K::All(f) => self.quant(f, true),
            K::Ex(f) => self.quant(f, false),
            K::True => atomf("the trivial truth holds".into()),
            K::False => atomf("the absurdity holds".into()),
            K::Other => self.atom(t).f,
        }
    }

    fn group(&mut self, t: &Term, and: bool) -> Frag {
        let mut items = Vec::new();
        self.flatten(t, and, &mut items);
        let fr: Vec<Frag> = items.iter().map(|i| self.sent(i)).collect();
        let (first, word, list) = if and {
            ("both", "and", "all of")
        } else {
            ("either", "or", "at least one of")
        };
        let lv = if fr.iter().all(|f| f.lv == 0) { 1 } else { 2 };
        let s = if let [l, r] = fr.as_slice() {
            let comma = if l.lv == 1 { "," } else { "" };
            format!("{first} {}{comma} {word} {}", wrap(l), wrap(r))
        } else {
            let (last, init) = fr.split_last().expect("a group has operands");
            let p = |f: &Frag| if f.lv >= 1 { paren(&f.s) } else { f.s.clone() };
            let init: Vec<String> = init.iter().map(p).collect();
            format!("{list} {}, {word} {}", init.join(", "), p(last))
        };
        Frag { s, lv, open: false }
    }

    fn imp(&mut self, a: &Term, b: &Term) -> Frag {
        let ante = self.antecedent(a);
        let cons = self.sent(b);
        let cons_s = if matches!(self.kind(b), K::Iff(..)) {
            paren(&cons.s)
        } else {
            cons.s
        };
        Frag {
            s: format!("if {ante}, then {cons_s}"),
            lv: 2,
            open: true,
        }
    }

    /// Conjunctions of atoms read as a bare list after `if`.
    fn antecedent(&mut self, a: &Term) -> String {
        if matches!(self.kind(a), K::And(..)) {
            let mut items = Vec::new();
            self.flatten(a, true, &mut items);
            let fr: Vec<Frag> = items.iter().map(|i| self.sent(i)).collect();
            if fr.iter().all(|f| f.lv == 0) {
                let mut ss: Vec<String> = fr.into_iter().map(|f| f.s).collect();
                return match ss.len() {
                    2 => format!("{} and {}", ss[0], ss[1]),
                    _ => {
                        let last = ss.pop().expect("a conjunction has operands");
                        format!("{}, and {last}", ss.join(", "))
                    }
                };
            }
        }
        wrap(&self.sent(a))
    }

    fn not(&mut self, a: &Term) -> Frag {
        if matches!(self.kind(a), K::Other) {
            let at = self.atom(a);
            if let Some(neg) = at.neg {
                return atomf(neg);
            }
            let inner = if at.f.lv == 2 && !at.f.open {
                paren(&at.f.s)
            } else {
                at.f.s.clone()
            };
            return Frag {
                s: format!("it is not the case that {inner}"),
                lv: if at.f.lv == 0 { 1 } else { 2 },
                open: at.f.open,
            };
        }
        let f = self.sent(a);
        let inner = if f.lv == 2 && !f.open {
            paren(&f.s)
        } else {
            f.s.clone()
        };
        Frag {
            s: format!("it is not the case that {inner}"),
            lv: if f.lv == 0 { 1 } else { 2 },
            open: f.open,
        }
    }

    /// The verb phrase a unary glossed predicate or a reflexive glossed
    /// relation (`R x x`: `<gloss> itself`) says about the variable `x`.
    fn unary_vp(&self, t: &Term, x: &str) -> Option<String> {
        let (f, a) = t.dest_comb()?;
        if !is_var(a, x) {
            return None;
        }
        match f.view() {
            View::Free(n, _) | View::Const(n, _) => self.gloss(n).map(str::to_string),
            View::Comb(r, a0) if is_var(a0, x) => match r.view() {
                View::Free(n, _) | View::Const(n, _) => {
                    self.gloss(n).map(|g| format!("{g} itself"))
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn qform(&self, q: &Term, x: &str) -> Qf {
        if let Some(vp) = self.unary_vp(q, x) {
            return Qf::Pos(vp);
        }
        if let K::Not(a) = self.kind(q)
            && let Some(vp) = self.unary_vp(a, x)
        {
            return Qf::Neg(vp);
        }
        Qf::Gen
    }

    /// A restriction on `x` that reads as `N`, `that VP`, or `N that VP`.
    fn guard(&self, g: &Term, x: &str) -> Option<Guard> {
        let vp_of = |t: &Term| -> Option<String> {
            if let Some(vp) = self.unary_vp(t, x) {
                return Some(vp);
            }
            if let K::Not(a) = self.kind(t) {
                return self.unary_vp(a, x).map(|vp| negate_vp(&vp));
            }
            None
        };
        if let K::And(a, b) = self.kind(g)
            && let Some(n) = self
                .unary_vp(a, x)
                .as_deref()
                .and_then(noun_of)
                .map(str::to_string)
            && let Some(vp) = vp_of(b)
        {
            return Some(Guard {
                noun: Some(n),
                vp: Some(vp),
            });
        }
        let vp = vp_of(g)?;
        Some(match noun_of(&vp) {
            Some(n) if self.unary_vp(g, x).is_some() => Guard {
                noun: Some(n.to_string()),
                vp: None,
            },
            _ => Guard {
                noun: None,
                vp: Some(vp),
            },
        })
    }

    /// `every N that VP` / `no thing that VP` / ... for a restriction.
    fn np(det: &str, word: &str, gd: &Guard) -> String {
        let (every, no, some) = dets(word);
        let d = match det {
            "every" => every,
            "no" => no,
            _ => some,
        };
        match gd {
            Guard {
                noun: Some(n),
                vp: None,
            } => format!("{} {n}", det),
            Guard {
                noun: Some(n),
                vp: Some(vp),
            } => format!("{} {n} that {vp}", det),
            Guard {
                noun: None,
                vp: Some(vp),
            } => format!("{d} that {vp}"),
            Guard {
                noun: None,
                vp: None,
            } => d,
        }
    }

    fn quant(&mut self, abs: &Term, all: bool) -> Frag {
        let Some((x, v, body)) = self.open(abs) else {
            return self.fallback(abs);
        };
        let word = type_word(v.ty());
        let s = if all {
            self.forall_text(&x, &word, &body)
        } else {
            self.exists_text(&x, &word, &body)
        };
        self.scope.pop();
        Frag {
            s,
            lv: 2,
            open: true,
        }
    }

    fn forall_text(&mut self, x: &str, word: &str, body: &Term) -> String {
        let (every, no, _) = dets(word);
        if let K::Iff(a, b) = self.kind(body)
            && let (Some(ga), Some(gb)) = (self.guard(a, x), self.guard(b, x))
            && let (Some(qa), Some(qb)) = (self.guard_vp(&ga), self.guard_vp(&gb))
        {
            let one = |gd: &Guard, vp: &str| format!("{} {vp}", Self::np("every", word, gd));
            return format!("{}, and {}", one(&ga, &qb), one(&gb, &qa));
        }
        if let K::Imp(g, q) = self.kind(body) {
            let qf = self.qform(q, x);
            if let Some(gd) = self.guard(g, x) {
                match qf {
                    Qf::Pos(vp) => return format!("{} {vp}", Self::np("every", word, &gd)),
                    Qf::Neg(vp) => return format!("{} {vp}", Self::np("no", word, &gd)),
                    Qf::Gen => {
                        if let Guard {
                            noun: Some(n),
                            vp: None,
                        } = &gd
                        {
                            return format!("for every {n} {x}, {}", self.sent(q).s);
                        }
                    }
                }
            }
            let gs = self.sent(g).s;
            return format!("for every {x} such that {gs}, {}", self.sent(q).s);
        }
        match self.qform(body, x) {
            Qf::Pos(vp) => format!("{every} {vp}"),
            Qf::Neg(vp) => format!("{no} {vp}"),
            Qf::Gen => format!("for every {x}, {}", self.sent(body).s),
        }
    }

    /// The verb phrase a restriction stands for when it is the right side of a
    /// biconditional (`N` alone is `is a N`).
    fn guard_vp(&self, gd: &Guard) -> Option<String> {
        match gd {
            Guard {
                noun: Some(n),
                vp: None,
            } => Some(format!("is {} {n}", article(n))),
            Guard {
                noun: None,
                vp: Some(vp),
            } => Some(vp.clone()),
            _ => None,
        }
    }

    fn exists_text(&mut self, x: &str, word: &str, body: &Term) -> String {
        let (_, _, some) = dets(word);
        let thing = if word == "thing" {
            "something".to_string()
        } else {
            format!("{} {word}", article(word))
        };
        if let K::And(g, q) = self.kind(body)
            && let Some(gd) = self.guard(g, x)
        {
            match self.qform(q, x) {
                Qf::Pos(vp) => return format!("{} {vp}", Self::np("some", word, &gd)),
                Qf::Neg(vp) => {
                    let neg = negate_vp(&vp);
                    return match &gd {
                        Guard {
                            noun: Some(n),
                            vp: None,
                        } => {
                            format!("there is {} {n} that {neg}", article(n))
                        }
                        Guard {
                            noun: Some(n),
                            vp: Some(g),
                        } => {
                            format!("there is {} {n} that {g} and {neg}", article(n))
                        }
                        Guard {
                            noun: None,
                            vp: Some(g),
                        } => {
                            format!("there is {thing} that {g} and {neg}")
                        }
                        Guard {
                            noun: None,
                            vp: None,
                        } => unreachable!("a guard says something"),
                    };
                }
                Qf::Gen => {
                    if let Guard {
                        noun: Some(n),
                        vp: None,
                    } = &gd
                    {
                        return format!("there is some {n} {x} such that {}", self.sent(q).s);
                    }
                }
            }
        } else {
            match self.qform(body, x) {
                Qf::Pos(vp) => return format!("{some} {vp}"),
                Qf::Neg(vp) => return format!("there is {thing} that {}", negate_vp(&vp)),
                Qf::Gen => {}
            }
        }
        format!("there is some {x} such that {}", self.sent(body).s)
    }

    fn atom(&mut self, t: &Term) -> Atom {
        let plain = |s: String| Atom {
            f: atomf(s),
            neg: None,
        };
        if let Some((l, r)) = t.dest_eq() {
            let (a, b) = (self.text(l), self.text(r));
            return Atom {
                f: atomf(format!("{a} is {b}")),
                neg: Some(format!("{a} is not {b}")),
            };
        }
        let (h, args) = spine(t);
        let (View::Free(n, _) | View::Const(n, _)) = h.view() else {
            if let (1, true) = (args.len(), matches!(h.view(), View::Abs(..))) {
                let (a, set) = (self.text(args[0]), self.text(h));
                return Atom {
                    f: atomf(format!("{a} is in {set}")),
                    neg: Some(format!("{a} is not in {set}")),
                };
            }
            return plain(self.l.print(t));
        };
        let n: &str = n;
        let gloss = self.gloss(n);
        match (args.as_slice(), gloss) {
            ([], _) => {
                let s =
                    gloss.map_or_else(|| format!("{} holds", n.replace('_', " ")), str::to_string);
                let neg = negate_sentence(&s);
                Atom { f: atomf(s), neg }
            }
            ([a], Some(g)) => {
                let a = self.text(a);
                Atom {
                    f: atomf(format!("{a} {g}")),
                    neg: Some(format!("{a} {}", negate_vp(g))),
                }
            }
            ([a, b], Some(g)) => {
                let (a, b) = (self.text(a), self.text(b));
                Atom {
                    f: atomf(format!("{a} {g} {b}")),
                    neg: Some(format!("{a} {} {b}", negate_vp(g))),
                }
            }
            ([_, p, w], Some(g)) if p.ty().dest_fun().is_some() => {
                let inner = self.apply(p, w);
                let body = if inner.lv == 2 && !inner.open {
                    paren(&inner.s)
                } else {
                    inner.s
                };
                Atom {
                    f: Frag {
                        s: format!("it {g} be that {body}"),
                        lv: 2,
                        open: true,
                    },
                    neg: (g == "must").then(|| format!("it need not be that {body}")),
                }
            }
            _ => {
                let name = gloss.unwrap_or(n);
                let args: Vec<String> = args.iter().map(|a| self.text(a)).collect();
                plain(format!("{name}({})", args.join(", ")))
            }
        }
    }

    /// The sentence `p w`, opening a lambda `p` over `w` itself when `w` is a variable.
    fn apply(&mut self, p: &Term, w: &Term) -> Frag {
        if let (View::Abs(..), View::Free(wn, _)) = (p.view(), w.view())
            && let Some(Ok((_, body))) = p.dest_abs(wn)
        {
            return self.sent(&body);
        }
        match Term::comb(p, w) {
            Ok(t) => self.sent(&t),
            Err(_) => self.fallback(p),
        }
    }

    /// A term as a noun phrase.
    fn text(&mut self, t: &Term) -> String {
        match t.view() {
            View::Free(n, ty) | View::Const(n, ty) => {
                if ty.dest_fun().is_some() {
                    n.to_string()
                } else {
                    self.gloss(n).map_or_else(|| n.to_string(), str::to_string)
                }
            }
            View::Abs(..) => self.lambda(t),
            View::Comb(..) if t.ty().is_bool() => paren(&self.sent(t).s),
            View::Comb(..) => {
                let (h, args) = spine(t);
                match h.view() {
                    View::Free(n, _) | View::Const(n, _) => {
                        let name = self.gloss(n).unwrap_or(n);
                        let args: Vec<String> = args.iter().map(|a| self.text(a)).collect();
                        format!("{name}({})", args.join(", "))
                    }
                    _ => self.l.print(t),
                }
            }
        }
    }

    /// A lambda as a set (bool body) or a described function.
    fn lambda(&mut self, t: &Term) -> String {
        let mut vars: Vec<(String, Term)> = Vec::new();
        let mut body = t.clone();
        while matches!(body.view(), View::Abs(..)) {
            let Some((name, v, b)) = self.open(&body) else {
                break;
            };
            vars.push((name, v));
            body = b;
        }
        let out = self.lambda_body(&vars, &body);
        self.scope.truncate(self.scope.len() - vars.len());
        out
    }

    fn lambda_body(&mut self, vars: &[(String, Term)], body: &Term) -> String {
        let names: Vec<&str> = vars.iter().map(|(n, _)| n.as_str()).collect();
        if !body.ty().is_bool() {
            return format!(
                "the function taking {} to {}",
                names.join(", "),
                self.text(body)
            );
        }
        match self.kind(body) {
            K::False => {
                return if names.len() == 1 {
                    "nobody".into()
                } else {
                    "{}".into()
                };
            }
            K::True if names.len() == 1 => return "everybody".into(),
            _ => {}
        }
        if let [(x, v)] = vars {
            let mut items = Vec::new();
            self.flatten(body, false, &mut items);
            let elems: Option<Vec<&Term>> = items
                .iter()
                .map(|i| {
                    let (l, r) = i.dest_eq()?;
                    if !matches!(self.kind(i), K::Other) {
                        return None;
                    }
                    if is_var(l, x) && !mentions(r, v) {
                        Some(r)
                    } else if is_var(r, x) && !mentions(l, v) {
                        Some(l)
                    } else {
                        None
                    }
                })
                .collect();
            if let Some(es) = elems {
                let es: Vec<String> = es.into_iter().map(|e| self.text(e)).collect();
                return format!("{{{}}}", es.join(", "));
            }
        }
        let binder = if let [n] = names.as_slice() {
            n.to_string()
        } else {
            format!("({})", names.join(", "))
        };
        format!("{{{binder} | {}}}", self.sent(body).s)
    }
}
