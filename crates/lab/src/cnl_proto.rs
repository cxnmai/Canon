//! X2 prototype: a tiny controlled-English fragment whose parser enumerates
//! scope readings (`docs/experiments/X2-scope-readings.md`).
//!
//! Untrusted and dependency-free. A clause is parsed into a scope-underspecified
//! form: a list of scope bearers (quantifier NPs, `not`, a modal, disjunctions)
//! in surface order plus a core atom whose arguments refer to them by slot.
//! A reading is one admissible ordering of the bearers, built inside-out.
//!
//! Method for readings:
//! - all permutations of the clause's bearers, except that a modal that precedes
//!   `not` stays above it (`must not` = forbidden), and adjacent bearers of the
//!   same commuting kind (`every,every`; `some,some`; `no,no`; `or,or`) are only
//!   kept in surface order (they are logically equivalent);
//! - `if` antecedent/consequent and `that`-clauses are scope islands;
//! - a modal in the consequent of a conditional may also scope over the whole
//!   conditional (the two readings of fatalism's first premise);
//! - optionally, `may (A or B)` also yields the free-choice reading
//!   `may A and may B`;
//! - readings are deduplicated by structural equality of the formula tree.
//!
//! Output is a formula in Canon core notation (worlds are a sort `'w`,
//! `must P` at `w` is `! v. r w v ==> P v`, as in `crates/audit/examples/fatalism.rs`),
//! or a compact readable form used by the tests.

use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Every admissible ordering, plus modal raising out of a consequent.
    Free,
    /// Surface order only (the candidate controlled-English policy).
    Surface,
}

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub scope: Scope,
    /// Add `may A and may B` for `may (A or B)`.
    pub free_choice: bool,
}

impl Config {
    pub const FREE_FC: Config = Config {
        scope: Scope::Free,
        free_choice: true,
    };
    pub const FREE: Config = Config {
        scope: Scope::Free,
        free_choice: false,
    };
    pub const SURFACE: Config = Config {
        scope: Scope::Surface,
        free_choice: false,
    };
    pub const SURFACE_FC: Config = Config {
        scope: Scope::Surface,
        free_choice: true,
    };
}

// ---------------------------------------------------------------- formulas

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Quant {
    Every,
    Some,
    No,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Modal {
    Must,
    May,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tm {
    Name(String),
    Var(String),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum F {
    Atom(String, Vec<Tm>),
    Not(Box<F>),
    And(Box<F>, Box<F>),
    Or(Box<F>, Box<F>),
    Imp(Box<F>, Box<F>),
    Q(Quant, String, String, Box<F>),
    Mod(Modal, Box<F>),
    Know(Tm, Box<F>),
}

fn bx(f: F) -> Box<F> {
    Box::new(f)
}

/// Readable form, e.g. `(all x0:student. ~(pass(x0)))`.
pub fn compact(f: &F) -> String {
    let tm = |t: &Tm| match t {
        Tm::Name(n) | Tm::Var(n) => n.clone(),
    };
    match f {
        F::Atom(p, a) => format!("{p}({})", a.iter().map(tm).collect::<Vec<_>>().join(",")),
        F::Not(x) => format!("~({})", compact(x)),
        F::And(a, b) => format!("({} & {})", compact(a), compact(b)),
        F::Or(a, b) => format!("({} | {})", compact(a), compact(b)),
        F::Imp(a, b) => format!("({} -> {})", compact(a), compact(b)),
        F::Q(q, v, n, b) => {
            let k = match q {
                Quant::Every => "all",
                Quant::Some => "some",
                Quant::No => "no",
            };
            format!("({k} {v}:{n}. {})", compact(b))
        }
        F::Mod(Modal::Must, x) => format!("[]({})", compact(x)),
        F::Mod(Modal::May, x) => format!("<>({})", compact(x)),
        F::Know(s, x) => format!("knows({},{})", tm(s), compact(x)),
    }
}

/// Canon core notation; `w` is the current world term, `d` the nesting depth.
pub fn core(f: &F) -> String {
    let mut s = String::new();
    render_core(f, "(w0 : 'w)", 1, &mut s);
    s
}

fn core_tm(t: &Tm) -> String {
    match t {
        Tm::Name(n) => format!("({n} : 'e)"),
        Tm::Var(v) => v.clone(),
    }
}

fn render_core(f: &F, w: &str, d: usize, out: &mut String) {
    let pred = |p: &str, n: usize| {
        let tys = "'e -> ".repeat(n);
        format!("({p} : 'w -> {tys}bool)")
    };
    match f {
        F::Atom(p, a) => {
            let _ = write!(out, "{} {w}", pred(p, a.len()));
            for t in a {
                let _ = write!(out, " {}", core_tm(t));
            }
        }
        F::Not(x) => {
            out.push_str("~ (");
            render_core(x, w, d, out);
            out.push(')');
        }
        F::And(a, b) | F::Or(a, b) | F::Imp(a, b) => {
            let op = match f {
                F::And(..) => "/\\",
                F::Or(..) => "\\/",
                _ => "==>",
            };
            out.push('(');
            render_core(a, w, d, out);
            let _ = write!(out, ") {op} (");
            render_core(b, w, d, out);
            out.push(')');
        }
        F::Q(q, v, n, b) => {
            let restr = format!("{} {w} {v}", pred(n, 1));
            match q {
                Quant::Every => {
                    let _ = write!(out, "(! {v} : 'e. {restr} ==> (");
                }
                Quant::Some => {
                    let _ = write!(out, "(? {v} : 'e. {restr} /\\ (");
                }
                Quant::No => {
                    let _ = write!(out, "(! {v} : 'e. {restr} ==> ~ (");
                }
            }
            render_core(b, w, d, out);
            out.push_str("))");
        }
        F::Mod(m, x) => {
            let v = format!("v{d}");
            let acc = format!("(r : 'w -> 'w -> bool) {w} {v}");
            match m {
                Modal::Must => {
                    let _ = write!(out, "(! {v} : 'w. {acc} ==> (");
                }
                Modal::May => {
                    let _ = write!(out, "(? {v} : 'w. {acc} /\\ (");
                }
            }
            render_core(x, &v, d + 1, out);
            out.push_str("))");
        }
        F::Know(s, x) => {
            let v = format!("v{d}");
            let _ = write!(
                out,
                "((knows : 'w -> 'e -> ('w -> bool) -> bool) {w} {} (\\{v} : 'w. ",
                core_tm(s)
            );
            render_core(x, &v, d + 1, out);
            out.push_str("))");
        }
    }
}

// ----------------------------------------------------------------- lexicon

const NAMES: &[&str] = &["john", "mary", "god", "you", "tea", "coffee"];
const NOUNS: &[&str] = &["student", "employee", "man", "woman", "teacher", "book"];
/// (predicate, arity, surface forms)
const VERBS: &[(&str, usize, &[&str])] = &[
    ("sin", 1, &["sin", "sins", "sinned"]),
    ("pass", 1, &["pass", "passes", "passed"]),
    ("fail", 1, &["fail", "fails", "failed"]),
    ("enter", 1, &["enter", "enters", "entered"]),
    ("wait", 1, &["wait", "waits", "waited"]),
    ("sleep", 1, &["sleep", "sleeps", "slept"]),
    ("love", 2, &["love", "loves", "loved"]),
    ("have", 2, &["have", "has", "had"]),
    ("read", 2, &["read", "reads"]),
    ("see", 2, &["see", "sees", "saw"]),
];

fn verb(tok: &str) -> Option<(&'static str, usize)> {
    VERBS
        .iter()
        .find(|(_, _, forms)| forms.contains(&tok))
        .map(|(p, n, _)| (*p, *n))
}

fn is_name(tok: &str) -> bool {
    NAMES.contains(&tok)
}

/// Tokens that start a verb group (used to decide whether `or` joins NPs).
fn verbish(tok: &str) -> bool {
    matches!(tok, "did" | "does" | "do" | "must" | "may" | "knows") || verb(tok).is_some()
}

// ---------------------------------------------------------- underspecified

#[derive(Clone, Debug)]
enum Op {
    Q(Quant, &'static str),
    Neg,
    Modal(Modal),
    /// Disjunction of alternatives (names or predicates) filling a slot.
    Disj(Vec<String>),
}

#[derive(Clone, Debug)]
enum R {
    Lit(String),
    Slot(usize),
}

#[derive(Clone, Debug)]
enum Core {
    Atom(R, Vec<R>),
    Know(R, Box<Sent>),
}

#[derive(Clone, Debug)]
struct Clause {
    /// Scope bearers in surface order; slot `i` is `ops[i]`.
    ops: Vec<Op>,
    core: Core,
}

#[derive(Clone, Debug)]
pub struct Sent(SentKind);

#[derive(Clone, Debug)]
enum SentKind {
    Clause(Clause),
    If(Box<Sent>, Box<Sent>),
    And(Vec<Sent>),
    Or(Vec<Sent>),
}

// ------------------------------------------------------------------ parser

struct P {
    t: Vec<String>,
    i: usize,
}

type Res<T> = Result<T, String>;

impl P {
    fn peek(&self, k: usize) -> Option<&str> {
        self.t.get(self.i + k).map(String::as_str)
    }
    fn eat(&mut self, w: &str) -> bool {
        if self.peek(0) == Some(w) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn next(&mut self) -> Res<String> {
        let t = self.t.get(self.i).cloned().ok_or("unexpected end")?;
        self.i += 1;
        Ok(t)
    }

    fn sentence(&mut self) -> Res<Sent> {
        if self.eat("if") {
            let a = self.sentence()?;
            if self.eat(",") {
                self.eat("then");
            } else if !self.eat("then") {
                return Err("expected ',' or 'then'".into());
            }
            let b = self.sentence()?;
            return Ok(Sent(SentKind::If(Box::new(a), Box::new(b))));
        }
        let mut alts = vec![self.conj()?];
        while self.eat("or") {
            alts.push(self.conj()?);
        }
        Ok(if alts.len() == 1 {
            alts.pop().unwrap()
        } else {
            Sent(SentKind::Or(alts))
        })
    }

    fn conj(&mut self) -> Res<Sent> {
        let mut parts = vec![Sent(SentKind::Clause(self.clause()?))];
        while self.eat("and") {
            parts.push(Sent(SentKind::Clause(self.clause()?)));
        }
        Ok(if parts.len() == 1 {
            parts.pop().unwrap()
        } else {
            Sent(SentKind::And(parts))
        })
    }

    fn np(&mut self, ops: &mut Vec<Op>, subject: bool) -> Res<R> {
        let t = self.next()?;
        let q = match t.as_str() {
            "every" | "each" => Some(Quant::Every),
            "some" | "a" | "an" => Some(Quant::Some),
            "no" => Some(Quant::No),
            _ => None,
        };
        if let Some(q) = q {
            let n = self.next()?;
            let noun = NOUNS
                .iter()
                .find(|x| **x == n)
                .ok_or(format!("unknown noun {n:?}"))?;
            ops.push(Op::Q(q, noun));
            return Ok(R::Slot(ops.len() - 1));
        }
        let pron = match t.as_str() {
            "everyone" => Some(Quant::Every),
            "someone" => Some(Quant::Some),
            "noone" => Some(Quant::No),
            _ => None,
        };
        if let Some(q) = pron {
            ops.push(Op::Q(q, "person"));
            return Ok(R::Slot(ops.len() - 1));
        }
        if !is_name(&t) {
            return Err(format!("expected a noun phrase, found {t:?}"));
        }
        let mut names = vec![t];
        while self.peek(0) == Some("or")
            && self.peek(1).is_some_and(is_name)
            && (subject || !self.peek(2).is_some_and(verbish))
        {
            self.i += 1;
            names.push(self.next()?);
        }
        if names.len() == 1 {
            Ok(R::Lit(names.pop().unwrap()))
        } else {
            ops.push(Op::Disj(names));
            Ok(R::Slot(ops.len() - 1))
        }
    }

    fn clause(&mut self) -> Res<Clause> {
        let mut ops = Vec::new();
        let subj = self.np(&mut ops, true)?;
        if let Some(m @ ("must" | "may")) = self.peek(0) {
            ops.push(Op::Modal(if m == "must" {
                Modal::Must
            } else {
                Modal::May
            }));
            self.i += 1;
            if self.eat("not") {
                ops.push(Op::Neg);
            }
        } else if matches!(self.peek(0), Some("did" | "does" | "do")) {
            self.i += 1;
            if self.eat("not") {
                ops.push(Op::Neg);
            }
        }
        let first = self.next()?;
        if first == "knows" {
            if !self.eat("that") {
                return Err("expected 'that' after 'knows'".into());
            }
            let comp = self.sentence()?;
            return Ok(Clause {
                ops,
                core: Core::Know(subj, Box::new(comp)),
            });
        }
        let (p, arity) = verb(&first).ok_or(format!("unknown verb {first:?}"))?;
        let mut preds = vec![p.to_string()];
        while self.peek(0) == Some("or") && self.peek(1).and_then(verb).is_some() {
            self.i += 1;
            let (q, a) = verb(&self.next()?).unwrap();
            if a != arity {
                return Err("coordinated verbs differ in arity".into());
            }
            preds.push(q.to_string());
        }
        let pred = if preds.len() == 1 {
            R::Lit(preds.pop().unwrap())
        } else {
            ops.push(Op::Disj(preds));
            R::Slot(ops.len() - 1)
        };
        let mut args = vec![subj];
        if arity == 2 {
            args.push(self.np(&mut ops, false)?);
        }
        Ok(Clause {
            ops,
            core: Core::Atom(pred, args),
        })
    }
}

fn tokenize(src: &str) -> Vec<String> {
    let s = src
        .to_lowercase()
        .replace("no one", "noone")
        .replace(',', " , ")
        .replace('.', " ");
    s.split_whitespace().map(str::to_string).collect()
}

pub fn parse(src: &str) -> Res<Sent> {
    let mut p = P {
        t: tokenize(src),
        i: 0,
    };
    let s = p.sentence()?;
    if p.i != p.t.len() {
        return Err(format!("unparsed input from {:?}", p.t[p.i]));
    }
    Ok(s)
}

// ------------------------------------------------------------- enumeration

fn permutations(items: &[usize]) -> Vec<Vec<usize>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for k in 0..items.len() {
        let mut rest = items.to_vec();
        let x = rest.remove(k);
        for mut p in permutations(&rest) {
            p.insert(0, x);
            out.push(p);
        }
    }
    out
}

/// Kind tag of bearers that commute with a neighbour of the same kind.
fn commute_kind(op: &Op) -> Option<u8> {
    match op {
        Op::Q(Quant::Every, _) => Some(0),
        Op::Q(Quant::Some, _) => Some(1),
        Op::Q(Quant::No, _) => Some(2),
        Op::Disj(_) => Some(3),
        _ => None,
    }
}

fn admissible(c: &Clause, ord: &[usize]) -> bool {
    let pos = |pred: &dyn Fn(&Op) -> bool| ord.iter().position(|&i| pred(&c.ops[i]));
    if let (Some(m), Some(n)) = (
        pos(&|o| matches!(o, Op::Modal(_))),
        pos(&|o| matches!(o, Op::Neg)),
    ) && m > n
    {
        return false;
    }
    ord.windows(2).all(|w| {
        let (a, b) = (commute_kind(&c.ops[w[0]]), commute_kind(&c.ops[w[1]]));
        !(a.is_some() && a == b && w[0] > w[1])
    })
}

fn tm_of(r: &R, env: &[Tm]) -> Tm {
    match r {
        R::Lit(n) => Tm::Name(n.clone()),
        R::Slot(i) => env[*i].clone(),
    }
}

fn build(c: &Clause, ord: &[usize], env: &mut Vec<Tm>, cfg: Config) -> Vec<F> {
    let Some((&i, rest)) = ord.split_first() else {
        return match &c.core {
            Core::Atom(p, args) => {
                let Tm::Name(p) = tm_of(p, env) else {
                    unreachable!("predicate slots hold names")
                };
                vec![F::Atom(p, args.iter().map(|a| tm_of(a, env)).collect())]
            }
            Core::Know(s, comp) => sent_readings(comp, cfg)
                .into_iter()
                .map(|f| F::Know(tm_of(s, env), bx(f)))
                .collect(),
        };
    };
    match &c.ops[i] {
        Op::Neg => build(c, rest, env, cfg)
            .into_iter()
            .map(|f| F::Not(bx(f)))
            .collect(),
        Op::Modal(m) => build(c, rest, env, cfg)
            .into_iter()
            .map(|f| F::Mod(*m, bx(f)))
            .collect(),
        Op::Q(q, noun) => {
            let v = format!("x{i}");
            env[i] = Tm::Var(v.clone());
            build(c, rest, env, cfg)
                .into_iter()
                .map(|f| F::Q(*q, v.clone(), noun.to_string(), bx(f)))
                .collect()
        }
        Op::Disj(alts) => {
            // Alternatives never change how many readings the body has.
            let per: Vec<Vec<F>> = alts
                .iter()
                .map(|a| {
                    env[i] = Tm::Name(a.clone());
                    build(c, rest, env, cfg)
                })
                .collect();
            (0..per[0].len())
                .map(|j| {
                    per.iter()
                        .map(|v| v[j].clone())
                        .reduce(|a, b| F::Or(bx(a), bx(b)))
                        .unwrap()
                })
                .collect()
        }
    }
}

fn push_new(out: &mut Vec<F>, f: F) {
    if !out.contains(&f) {
        out.push(f);
    }
}

fn clause_readings(c: &Clause, cfg: Config, skip: Option<usize>) -> Vec<F> {
    let idx: Vec<usize> = (0..c.ops.len()).filter(|&i| Some(i) != skip).collect();
    let orders = match cfg.scope {
        Scope::Surface => vec![idx],
        Scope::Free => permutations(&idx)
            .into_iter()
            .filter(|o| admissible(c, o))
            .collect(),
    };
    let mut out = Vec::new();
    let mut env = vec![Tm::Name(String::new()); c.ops.len()];
    for o in orders {
        for f in build(c, &o, &mut env, cfg) {
            push_new(&mut out, f);
        }
    }
    out
}

fn cross(a: &[F], b: &[F], f: impl Fn(F, F) -> F) -> Vec<F> {
    let mut out = Vec::new();
    for x in a {
        for y in b {
            push_new(&mut out, f(x.clone(), y.clone()));
        }
    }
    out
}

fn sent_readings(s: &Sent, cfg: Config) -> Vec<F> {
    match &s.0 {
        SentKind::Clause(c) => clause_readings(c, cfg, None),
        SentKind::If(a, b) => {
            let ra = sent_readings(a, cfg);
            let mut out = cross(&ra, &sent_readings(b, cfg), |x, y| F::Imp(bx(x), bx(y)));
            if cfg.scope == Scope::Free
                && let SentKind::Clause(c) = &b.0
                && let Some(j) = c.ops.iter().position(|o| matches!(o, Op::Modal(_)))
            {
                let Op::Modal(m) = c.ops[j] else {
                    unreachable!()
                };
                let inner = clause_readings(c, cfg, Some(j));
                for f in cross(&ra, &inner, |x, y| F::Mod(m, bx(F::Imp(bx(x), bx(y))))) {
                    push_new(&mut out, f);
                }
            }
            out
        }
        SentKind::And(parts) | SentKind::Or(parts) => {
            let is_and = matches!(s.0, SentKind::And(_));
            let mut it = parts.iter().map(|p| sent_readings(p, cfg));
            let first = it.next().unwrap();
            it.fold(first, |acc, r| {
                cross(&acc, &r, |x, y| {
                    if is_and {
                        F::And(bx(x), bx(y))
                    } else {
                        F::Or(bx(x), bx(y))
                    }
                })
            })
        }
    }
}

/// All variants of `f` where `may (A or B)` may be strengthened to
/// `may A and may B` (the unchanged formula comes first).
fn free_choice(f: &F) -> Vec<F> {
    match f {
        F::Atom(..) => vec![f.clone()],
        F::Not(x) => free_choice(x).into_iter().map(|v| F::Not(bx(v))).collect(),
        F::And(a, b) => cross(&free_choice(a), &free_choice(b), |x, y| {
            F::And(bx(x), bx(y))
        }),
        F::Or(a, b) => cross(&free_choice(a), &free_choice(b), |x, y| F::Or(bx(x), bx(y))),
        F::Imp(a, b) => cross(&free_choice(a), &free_choice(b), |x, y| {
            F::Imp(bx(x), bx(y))
        }),
        F::Q(q, v, n, b) => free_choice(b)
            .into_iter()
            .map(|x| F::Q(*q, v.clone(), n.clone(), bx(x)))
            .collect(),
        F::Know(s, x) => free_choice(x)
            .into_iter()
            .map(|v| F::Know(s.clone(), bx(v)))
            .collect(),
        F::Mod(m, x) => {
            let mut out: Vec<F> = free_choice(x)
                .into_iter()
                .map(|v| F::Mod(*m, bx(v)))
                .collect();
            if let (Modal::May, F::Or(a, b)) = (m, &**x) {
                for (va, vb) in free_choice(a)
                    .into_iter()
                    .flat_map(|va| free_choice(b).into_iter().map(move |vb| (va.clone(), vb)))
                {
                    out.push(F::And(
                        bx(F::Mod(Modal::May, bx(va))),
                        bx(F::Mod(Modal::May, bx(vb))),
                    ));
                }
            }
            out
        }
    }
}

/// Every distinct reading of `src` as formula trees.
pub fn readings_tree(src: &str, cfg: Config) -> Res<Vec<F>> {
    let s = parse(src)?;
    let base = sent_readings(&s, cfg);
    if !cfg.free_choice {
        return Ok(base);
    }
    let mut out = Vec::new();
    for f in &base {
        for v in free_choice(f) {
            push_new(&mut out, v);
        }
    }
    Ok(out)
}

/// Every distinct reading in compact form.
pub fn readings(src: &str, cfg: Config) -> Res<Vec<String>> {
    Ok(readings_tree(src, cfg)?.iter().map(compact).collect())
}

/// Every distinct reading in Canon core notation.
pub fn readings_core(src: &str, cfg: Config) -> Res<Vec<String>> {
    Ok(readings_tree(src, cfg)?.iter().map(core).collect())
}

// ------------------------------------------------------------------ corpus

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Literature,
    Control,
}

pub struct Entry {
    pub text: &'static str,
    pub origin: Origin,
    /// Number of scope bearers in the clause with the most (conditional excluded).
    pub bearers: usize,
}

const L: Origin = Origin::Literature;
const C: Origin = Origin::Control;

pub const CORPUS: &[Entry] = &[
    // literature (13)
    Entry {
        text: "if God knows that you sin, you must sin",
        origin: L,
        bearers: 1,
    },
    Entry {
        text: "every student did not pass",
        origin: L,
        bearers: 2,
    },
    Entry {
        text: "someone loves everyone",
        origin: L,
        bearers: 2,
    },
    Entry {
        text: "every man loves some woman",
        origin: L,
        bearers: 2,
    },
    Entry {
        text: "you may have tea or coffee",
        origin: L,
        bearers: 2,
    },
    Entry {
        text: "every employee may enter or wait",
        origin: L,
        bearers: 3,
    },
    Entry {
        text: "every employee must not enter",
        origin: L,
        bearers: 3,
    },
    Entry {
        text: "some student must pass",
        origin: L,
        bearers: 2,
    },
    Entry {
        text: "John must not sleep",
        origin: L,
        bearers: 2,
    },
    Entry {
        text: "no student passed or failed",
        origin: L,
        bearers: 2,
    },
    Entry {
        text: "if every man sleeps then John must wait",
        origin: L,
        bearers: 2,
    },
    Entry {
        text: "every man must love some woman",
        origin: L,
        bearers: 3,
    },
    Entry {
        text: "John or Mary did not sleep",
        origin: L,
        bearers: 2,
    },
    // controls (13)
    Entry {
        text: "John sleeps",
        origin: C,
        bearers: 0,
    },
    Entry {
        text: "every student passed",
        origin: C,
        bearers: 1,
    },
    Entry {
        text: "no student passed",
        origin: C,
        bearers: 1,
    },
    Entry {
        text: "John loves Mary",
        origin: C,
        bearers: 0,
    },
    Entry {
        text: "John did not pass",
        origin: C,
        bearers: 1,
    },
    Entry {
        text: "you must sin",
        origin: C,
        bearers: 1,
    },
    Entry {
        text: "if John sleeps then Mary waits",
        origin: C,
        bearers: 0,
    },
    Entry {
        text: "John sleeps and Mary waits",
        origin: C,
        bearers: 0,
    },
    Entry {
        text: "John sleeps or Mary waits",
        origin: C,
        bearers: 0,
    },
    Entry {
        text: "God knows that you sin",
        origin: C,
        bearers: 0,
    },
    Entry {
        text: "every student loves John",
        origin: C,
        bearers: 1,
    },
    Entry {
        text: "John loves some woman",
        origin: C,
        bearers: 1,
    },
    Entry {
        text: "someone sleeps",
        origin: C,
        bearers: 1,
    },
];
