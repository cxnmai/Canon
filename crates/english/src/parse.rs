use canon_kernel::{Term, Type};

use crate::EnglishError;
use crate::lexicon::{Lexicon, tokenize};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Q {
    Every,
    Some,
    No,
}

pub(crate) enum Obj {
    Name(Term),
    Refl,
    Quant(Q, Term, Option<Vec<Vp>>),
}

pub(crate) struct Vp {
    pub pred: Term,
    pub neg: bool,
    pub obj: Option<Obj>,
}

/// The noun of a subject quantifier.
pub(crate) enum Noun {
    /// A glossed noun: the predicate that restricts the domain.
    Pred(Term),
    /// `every person`: a whole domain, named by its type word.
    Domain(Type),
    /// `everything` / `nothing` / `something`: domain from the verb phrase.
    Any,
}

pub(crate) enum Subj {
    Name(Term),
    Quant {
        q: Q,
        noun: Noun,
        rel: Option<Vec<Vp>>,
    },
}

pub(crate) enum Ast {
    Atom(Term),
    Svo(Subj, Vp),
    /// `There is a N that VP.`: one existential, no scope choice.
    There {
        noun: Noun,
        rel: Option<Vec<Vp>>,
    },
    If(Box<Ast>, Box<Ast>),
    And(Box<Ast>, Box<Ast>),
    Or(Box<Ast>, Box<Ast>),
    /// `A exactly when B`, as the verbalizer prints `A = B` on sentences.
    Iff(Box<Ast>, Box<Ast>),
    Not(Box<Ast>),
}

const KEYWORDS: [&str; 34] = [
    "there",
    "a",
    "an",
    "exists",
    "both",
    "all",
    "of",
    "at",
    "least",
    "one",
    "everything",
    "nothing",
    "something",
    "(",
    ")",
    "exactly",
    "when",
    "every",
    "no",
    "some",
    "that",
    "if",
    "then",
    "and",
    "either",
    "or",
    "it",
    "is",
    "not",
    "the",
    "case",
    "itself",
    "himself",
    "herself",
];

struct P<'a> {
    lex: &'a Lexicon,
    toks: Vec<(String, usize)>,
    far: usize,
    expect: Vec<String>,
}

type Res<T> = Option<(T, usize)>;

fn tok_eq(text: &str, word: &str, first: bool) -> bool {
    if first {
        let mut a = text.chars();
        let mut b = word.chars();
        match (a.next(), b.next()) {
            (Some(x), Some(y)) => x.to_lowercase().eq(y.to_lowercase()) && a.as_str() == b.as_str(),
            _ => false,
        }
    } else {
        text == word
    }
}

pub(crate) fn parse(lex: &Lexicon, text: &str) -> Result<Ast, EnglishError> {
    let mut p = P {
        lex,
        toks: tokenize(text),
        far: 0,
        expect: Vec::new(),
    };
    if let Some((ast, e)) = p.expr(0) {
        if e == p.toks.len() {
            return Ok(ast);
        }
        p.note(e, "end of sentence");
    }
    Err(p.error(text))
}

fn fold_right(mut items: Vec<Ast>, and: bool) -> Option<Ast> {
    let mut acc = items.pop()?;
    while let Some(u) = items.pop() {
        acc = if and {
            Ast::And(Box::new(u), Box::new(acc))
        } else {
            Ast::Or(Box::new(u), Box::new(acc))
        };
    }
    Some(acc)
}

fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = (prev + usize::from(ca != *cb)).min(row[j] + 1).min(cur + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

impl P<'_> {
    fn note(&mut self, pos: usize, what: &str) {
        if pos > self.far {
            self.far = pos;
            self.expect.clear();
        }
        if pos == self.far && self.expect.len() < 8 && !self.expect.iter().any(|e| e == what) {
            self.expect.push(what.to_owned());
        }
    }

    fn error(&self, text: &str) -> EnglishError {
        let expected = self
            .expect
            .iter()
            .map(|e| format!("`{e}`"))
            .collect::<Vec<_>>()
            .join(", ");
        let Some((word, start)) = self.toks.get(self.far) else {
            return EnglishError::Unsupported(format!(
                "the sentence ends too early: {text:?}; expected {expected}"
            ));
        };
        let lower = word.to_ascii_lowercase();
        if self.lex.words.contains(&lower) || KEYWORDS.contains(&lower.as_str()) || word == "," {
            return EnglishError::Unsupported(format!(
                "unexpected `{word}` at byte {start}; expected {expected}"
            ));
        }
        let near: Vec<String> = self
            .lex
            .glosses
            .iter()
            .filter(|g| {
                g.split(' ')
                    .any(|w| edit_distance(&w.to_ascii_lowercase(), &lower) <= 2)
            })
            .map(|g| format!("`{g}`"))
            .collect();
        let hint = if !near.is_empty() {
            format!("did you mean a gloss like {}?", near.join(", "))
        } else if !expected.is_empty() {
            format!("expected {expected}")
        } else {
            let all: Vec<String> = self.lex.glosses.iter().map(|g| format!("`{g}`")).collect();
            format!("known glosses: {}", all.join(", "))
        };
        EnglishError::Unknown {
            word: word.clone(),
            pos: *start,
            hint,
        }
    }

    /// Match `words` at `pos` (first token case-insensitive in its first letter).
    fn seq<S: AsRef<str>>(&mut self, pos: usize, words: &[S]) -> Option<usize> {
        for (k, w) in words.iter().enumerate() {
            let ok = self
                .toks
                .get(pos + k)
                .is_some_and(|(t, _)| tok_eq(t, w.as_ref(), k == 0));
            if !ok {
                let what = words
                    .iter()
                    .map(AsRef::as_ref)
                    .collect::<Vec<_>>()
                    .join(" ");
                self.note(pos + k, &what);
                return None;
            }
        }
        Some(pos + words.len())
    }

    fn kw(&mut self, pos: usize, w: &str) -> Option<usize> {
        if self
            .toks
            .get(pos)
            .is_some_and(|(t, _)| t.eq_ignore_ascii_case(w))
        {
            Some(pos + 1)
        } else {
            self.note(pos, w);
            None
        }
    }

    fn kws(&mut self, pos: usize, ws: &[&str]) -> Option<usize> {
        let mut p = pos;
        for w in ws {
            p = self.kw(p, w)?;
        }
        Some(p)
    }

    fn longest(&mut self, pos: usize, items: &[(Vec<String>, Term)]) -> Res<Term> {
        let mut best: Res<Term> = None;
        for (w, t) in items {
            if let Some(e) = self.seq(pos, w)
                && best.as_ref().is_none_or(|(_, b)| e > *b)
            {
                best = Some((t.clone(), e));
            }
        }
        best
    }

    fn expr(&mut self, pos: usize) -> Res<Ast> {
        if let Some(p) = self.kw(pos, "if") {
            let (a, p) = self.antecedent(p)?;
            let p = self.kw(p, ",")?;
            let p = self.kw(p, "then")?;
            let (c, p) = self.expr(p)?;
            return Some((Ast::If(Box::new(a), Box::new(c)), p));
        }
        // `A exactly when B`: the verbalizer parenthesizes a compound left
        // side and leaves a conjunction on the right bare. Checked without
        // recording expectations, so other errors read as before.
        if let Some((a, p)) = self.unit(pos)
            && self
                .toks
                .get(p)
                .is_some_and(|(t, _)| t.eq_ignore_ascii_case("exactly"))
            && self
                .toks
                .get(p + 1)
                .is_some_and(|(t, _)| t.eq_ignore_ascii_case("when"))
        {
            let (b, q) = self.conj(p + 2, true)?;
            return Some((Ast::Iff(Box::new(a), Box::new(b)), q));
        }
        self.conj(pos, true)
    }

    /// `A and B`, or the verbalizer's list `A, B, and C`, after `if`.
    fn antecedent(&mut self, pos: usize) -> Res<Ast> {
        let (first, mut p) = self.unit(pos)?;
        let mut items = vec![first];
        loop {
            let q = if let Some(q) = self.kw(p, "and") {
                q
            } else if self.kw(p, ",").is_some()
                && !self
                    .toks
                    .get(p + 1)
                    .is_some_and(|(t, _)| t.eq_ignore_ascii_case("then"))
            {
                let q = p + 1;
                self.kw(q, "and").unwrap_or(q)
            } else {
                break;
            };
            let (u, q) = self.unit(q)?;
            items.push(u);
            p = q;
        }
        Some((fold_right(items, true)?, p))
    }

    /// `unit, unit, ... , and|or unit` after `all of` / `at least one of`.
    fn list(&mut self, pos: usize, and: bool) -> Res<Ast> {
        let (first, mut p) = self.unit(pos)?;
        let mut items = vec![first];
        while let Some(q) = self.kw(p, ",") {
            let q = self.kw(q, if and { "and" } else { "or" }).unwrap_or(q);
            let (u, q) = self.unit(q)?;
            items.push(u);
            p = q;
        }
        if items.len() < 2 {
            return None;
        }
        Some((fold_right(items, and)?, p))
    }

    /// `comma_and`: also read `S, and S` (not inside `either`, where `, and`
    /// belongs to an enclosing `both`).
    fn conj(&mut self, pos: usize, comma_and: bool) -> Res<Ast> {
        let (first, mut p) = self.unit(pos)?;
        let mut items = vec![first];
        loop {
            let q = if let Some(q) = self.kw(p, "and") {
                q
            } else if comma_and && self.kw(p, ",").is_some() {
                self.kw(p + 1, "and")?
            } else {
                break;
            };
            let (u, q) = self.unit(q)?;
            items.push(u);
            p = q;
        }
        Some((fold_right(items, true)?, p))
    }

    fn unit(&mut self, pos: usize) -> Res<Ast> {
        if let Some(p) = self.kw(pos, "(") {
            let (a, p) = self.expr(p)?;
            let p = self.kw(p, ")")?;
            return Some((a, p));
        }
        if let Some(p) = self.kw(pos, "both") {
            let (a, p) = self.unit(p)?;
            let p = self.kw(p, ",").unwrap_or(p);
            let p = self.kw(p, "and")?;
            let (b, p) = self.unit(p)?;
            return Some((Ast::And(Box::new(a), Box::new(b)), p));
        }
        if let Some(p) = self.kws(pos, &["all", "of"]) {
            return self.list(p, true);
        }
        if let Some(p) = self.kws(pos, &["at", "least", "one", "of"]) {
            return self.list(p, false);
        }
        if let Some(p) = self.kw(pos, "either") {
            let (a, p) = self.conj(p, false)?;
            let p = self.kw(p, ",").unwrap_or(p);
            let p = self.kw(p, "or")?;
            let (b, p) = self.conj(p, false)?;
            return Some((Ast::Or(Box::new(a), Box::new(b)), p));
        }
        if let Some(p) = self.kws(pos, &["it", "is", "not", "the", "case", "that"]) {
            if self.kw(p, "if").is_some() {
                let (a, p) = self.expr(p)?;
                return Some((Ast::Not(Box::new(a)), p));
            }
            let (a, p) = self.unit(p)?;
            if self
                .toks
                .get(p)
                .is_some_and(|(t, _)| t.eq_ignore_ascii_case("and"))
            {
                // Reported as a parse failure at `and`: scope would be a silent choice.
                self.far = p;
                self.expect.clear();
                self.expect
                    .push("a sentence not joined by `and` after `it is not the case that` (rewrite with `either`/`if`, or put the negation last)".into());
                return None;
            }
            return Some((Ast::Not(Box::new(a)), p));
        }
        self.clause(pos)
    }

    fn clause(&mut self, pos: usize) -> Res<Ast> {
        let lex = self.lex;
        let mut best: Res<Ast> = None;
        for (w, t, neg) in &lex.bools {
            let forms = std::iter::once((w, false)).chain(neg.iter().map(|n| (n, true)));
            for (words, negated) in forms {
                if let Some(e) = self.seq(pos, words)
                    && best.as_ref().is_none_or(|(_, b)| e > *b)
                {
                    let a = Ast::Atom(t.clone());
                    best = Some((if negated { Ast::Not(Box::new(a)) } else { a }, e));
                }
            }
        }
        if best.is_some() {
            return best;
        }
        if let Some(r) = self.there(pos) {
            return Some(r);
        }
        let (s, p) = self.subj(pos)?;
        let (v, p) = self.vp(p)?;
        Some((Ast::Svo(s, v), p))
    }

    /// `There is a|an N [that VP]` / `There is something that VP`.
    fn there(&mut self, pos: usize) -> Res<Ast> {
        let p = self.kws(pos, &["there", "is"])?;
        let (noun, mut p) = if let Some(q) = self.kw(p, "a").or_else(|| self.kw(p, "an")) {
            self.subj_noun(q)?
        } else {
            (Noun::Any, self.kw(p, "something")?)
        };
        let mut rel = None;
        if let Some(q) = self.kw(p, "that") {
            let (v, q) = self.rel_vps(q)?;
            rel = Some(v);
            p = q;
        }
        match (&noun, &rel) {
            (Noun::Any, None) | (Noun::Domain(_), None) => {
                self.note(p, "that");
                None
            }
            _ => Some((Ast::There { noun, rel }, p)),
        }
    }

    fn quant(&mut self, pos: usize) -> Res<Q> {
        for (w, q) in [("every", Q::Every), ("some", Q::Some), ("no", Q::No)] {
            if let Some(p) = self.kw(pos, w) {
                return Some((q, p));
            }
        }
        None
    }

    fn noun(&mut self, pos: usize) -> Res<Term> {
        self.longest(pos, &self.lex.nouns)
    }

    /// A subject noun: glossed noun, else domain word (`person`).
    fn subj_noun(&mut self, pos: usize) -> Res<Noun> {
        if let Some((t, e)) = self.noun(pos) {
            return Some((Noun::Pred(t), e));
        }
        let lex = self.lex;
        for (w, ty) in &lex.domains {
            if let Some(e) = self.kw(pos, w) {
                return Some((Noun::Domain(ty.clone()), e));
            }
        }
        None
    }

    fn subj(&mut self, pos: usize) -> Res<Subj> {
        if let Some((t, e)) = self.longest(pos, &self.lex.names) {
            return Some((Subj::Name(t), e));
        }
        let (q, noun, mut p) = if let Some((q, p)) = self.quant(pos) {
            let (noun, p) = self.subj_noun(p)?;
            (q, noun, p)
        } else {
            let mut found = None;
            for (w, q) in [
                ("everything", Q::Every),
                ("nothing", Q::No),
                ("something", Q::Some),
            ] {
                if let Some(p) = self.kw(pos, w) {
                    found = Some((q, Noun::Any, p));
                    break;
                }
            }
            found?
        };
        let mut rel = None;
        if let Some(q) = self.kw(p, "that") {
            let (v, q) = self.rel_vps(q)?;
            rel = Some(v);
            p = q;
        }
        Some((Subj::Quant { q, noun, rel }, p))
    }

    fn obj(&mut self, pos: usize) -> Res<Obj> {
        for w in ["itself", "himself", "herself"] {
            if let Some(p) = self.kw(pos, w) {
                return Some((Obj::Refl, p));
            }
        }
        if let Some((t, e)) = self.longest(pos, &self.lex.names) {
            return Some((Obj::Name(t), e));
        }
        let (q, p) = self.quant(pos)?;
        let (noun, mut p) = self.noun(p)?;
        let mut rel = None;
        if let Some(q) = self.kw(p, "that") {
            let (v, q) = self.rel_vps(q)?;
            rel = Some(v);
            p = q;
        }
        Some((Obj::Quant(q, noun, rel), p))
    }

    /// `VP [and VP]...` inside a relative clause.
    fn rel_vps(&mut self, pos: usize) -> Res<Vec<Vp>> {
        let (first, mut p) = self.vp(pos)?;
        let mut vps = vec![first];
        while let Some(q) = self.kw(p, "and") {
            let Some((v, q)) = self.vp(q) else { break };
            vps.push(v);
            p = q;
        }
        Some((vps, p))
    }

    fn vp(&mut self, pos: usize) -> Res<Vp> {
        let lex = self.lex;
        let mut best: Res<Vp> = None;
        for pr in &lex.preds {
            for neg in [false, true] {
                let words = if neg { &pr.neg } else { &pr.pos };
                let Some(e) = self.seq(pos, words) else {
                    continue;
                };
                let cand = if pr.binary {
                    self.obj(e).map(|(o, e)| (Some(o), e))
                } else {
                    Some((None, e))
                };
                if let Some((obj, e)) = cand
                    && best.as_ref().is_none_or(|(_, b)| e > *b)
                {
                    best = Some((
                        Vp {
                            pred: pr.sym.clone(),
                            neg,
                            obj,
                        },
                        e,
                    ));
                }
            }
        }
        best
    }
}
