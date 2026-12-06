//! Lexer and Pratt parser for core notation.

use crate::{Assoc, Notation, instance_from_args};
use canon_kernel::{Term, Theory, Type};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    /// Byte offset in the source.
    pub pos: usize,
    pub msg: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at byte {}: {}", self.pos, self.msg)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Tok {
    Ident(String),
    TyVar(String),
    Sym(String),
}

const PUNCT: [&str; 8] = ["::", "->", "(", ")", ":", ".", "\\", "λ"];

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '\''
}

fn lex(src: &str, nota: &Notation) -> Result<Vec<(Tok, usize)>, ParseError> {
    let mut syms: Vec<&str> = PUNCT.to_vec();
    syms.extend(nota.symbols());
    syms.sort_by_key(|s| std::cmp::Reverse(s.len()));
    let mut out = Vec::new();
    let mut i = 0;
    while i < src.len() {
        let rest = &src[i..];
        let c = rest.chars().next().expect("non-empty");
        if c.is_whitespace() {
            i += c.len_utf8();
        } else if c.is_alphabetic() || c == '_' {
            let len = rest
                .find(|ch: char| !is_ident_char(ch))
                .unwrap_or(rest.len());
            let word = &rest[..len];
            let tok = if nota.symbols().contains(&word) {
                Tok::Sym(word.into())
            } else {
                Tok::Ident(word.into())
            };
            out.push((tok, i));
            i += len;
        } else if c == '\'' {
            let body = &rest[1..];
            let len = body
                .find(|ch: char| !is_ident_char(ch))
                .unwrap_or(body.len());
            if len == 0 {
                return Err(ParseError {
                    pos: i,
                    msg: "expected a type variable name after '".into(),
                });
            }
            out.push((Tok::TyVar(body[..len].into()), i));
            i += 1 + len;
        } else if let Some(s) = syms.iter().find(|s| rest.starts_with(**s)) {
            out.push((Tok::Sym((*s).into()), i));
            i += s.len();
        } else {
            return Err(ParseError {
                pos: i,
                msg: format!("unexpected character {c:?}"),
            });
        }
    }
    Ok(out)
}

struct Parser<'a> {
    toks: Vec<(Tok, usize)>,
    pos: usize,
    end: usize,
    thy: &'a Theory,
    nota: &'a Notation,
    /// Enclosing binders, innermost last.
    bound: Vec<(String, Type)>,
    /// Declared free variables: a bare name resolves to `(name : ty)` unless a
    /// binder shadows it. Checked after binders, before constants.
    frees: &'a [(String, Type)],
    /// Current recursion depth of `expr`/`ty`, bounded by `MAX_NEST`.
    nest: u32,
}

type R<T> = Result<T, ParseError>;

/// Parser recursion bound: deeply nested input fails cleanly instead of
/// overflowing the stack. The kernel's own bound (`MAX_DEPTH`) is lower anyway.
const MAX_NEST: u32 = 2500;

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos).map(|(t, _)| t)
    }

    fn here(&self) -> usize {
        self.toks.get(self.pos).map_or(self.end, |(_, p)| *p)
    }

    fn enter(&mut self) -> R<()> {
        self.nest += 1;
        if self.nest > MAX_NEST {
            return self.err("input is nested too deeply");
        }
        Ok(())
    }

    fn err<T>(&self, msg: impl Into<String>) -> R<T> {
        Err(ParseError {
            pos: self.here(),
            msg: msg.into(),
        })
    }

    fn kernel<T>(&self, r: Result<T, canon_kernel::KernelError>) -> R<T> {
        r.or_else(|e| self.err(format!("ill-formed term: {e:?}")))
    }

    fn is_sym(&self, s: &str) -> bool {
        matches!(self.peek(), Some(Tok::Sym(x)) if x == s)
    }

    fn expect_sym(&mut self, s: &str) -> R<()> {
        if self.is_sym(s) {
            self.pos += 1;
            Ok(())
        } else {
            self.err(format!("expected '{s}'"))
        }
    }

    fn ident(&mut self) -> R<String> {
        match self.peek() {
            Some(Tok::Ident(n)) => {
                let n = n.clone();
                self.pos += 1;
                Ok(n)
            }
            _ => self.err("expected a name"),
        }
    }

    // ---- types ----

    /// A type abbreviation for `name`, unless a type operator has that name.
    fn abbreviation(&self, name: &str) -> Option<Type> {
        if self.thy.type_arity(name).is_some() {
            return None;
        }
        self.nota
            .types
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.clone())
    }

    fn ty(&mut self) -> R<Type> {
        self.enter()?;
        let dom = self.ty_app()?;
        let out = if self.is_sym("->") {
            self.pos += 1;
            let cod = self.ty()?;
            self.kernel(Type::fun(dom, cod))
        } else {
            Ok(dom)
        };
        self.nest -= 1;
        out
    }

    fn ty_app(&mut self) -> R<Type> {
        if let Some(Tok::Ident(op)) = self.peek() {
            let op = op.clone();
            if let Some(t) = self.abbreviation(&op) {
                self.pos += 1;
                return Ok(t);
            }
            let Some(arity) = self.thy.type_arity(&op) else {
                return self.err(format!("unknown type operator {op}"));
            };
            self.pos += 1;
            let args = (0..arity).map(|_| self.ty_atom()).collect::<R<Vec<_>>>()?;
            return self.kernel(Type::app(&op, args));
        }
        self.ty_atom()
    }

    fn ty_atom(&mut self) -> R<Type> {
        match self.peek().cloned() {
            Some(Tok::TyVar(v)) => {
                self.pos += 1;
                Ok(Type::var(&v))
            }
            Some(Tok::Ident(op)) => {
                if let Some(t) = self.abbreviation(&op) {
                    self.pos += 1;
                    return Ok(t);
                }
                if self.thy.type_arity(&op) != Some(0) {
                    return self.err(format!(
                        "type operator {op} needs arguments; parenthesize it"
                    ));
                }
                self.pos += 1;
                self.kernel(Type::app(&op, Vec::new()))
            }
            Some(Tok::Sym(s)) if s == "(" => {
                self.pos += 1;
                let t = self.ty()?;
                self.expect_sym(")")?;
                Ok(t)
            }
            _ => self.err("expected a type"),
        }
    }

    // ---- terms ----

    fn expr(&mut self, min: u8) -> R<Term> {
        self.enter()?;
        let out = self.expr_inner(min);
        self.nest -= 1;
        out
    }

    fn expr_inner(&mut self, min: u8) -> R<Term> {
        let mut lhs = self.prefix_expr()?;
        let mut last_nonassoc: Option<u8> = None;
        while let Some(Tok::Sym(s)) = self.peek().cloned() {
            let Some((c, p, assoc)) = self.nota.infix_of_symbol(&s) else {
                break;
            };
            let c = c.to_owned();
            if p < min {
                break;
            }
            if last_nonassoc == Some(p) {
                return self.err(format!("'{s}' is non-associative; add parentheses"));
            }
            self.pos += 1;
            let rmin = if assoc == Assoc::Right { p } else { p + 1 };
            let rhs = self.expr(rmin)?;
            lhs = self.apply_notation(&c, &[lhs, rhs])?;
            last_nonassoc = (assoc == Assoc::None).then_some(p);
        }
        Ok(lhs)
    }

    fn apply_notation(&self, c: &str, args: &[Term]) -> R<Term> {
        let Some(generic) = self.thy.const_type(c) else {
            return self.err(format!("notation refers to undeclared constant {c}"));
        };
        let tys: Vec<&Type> = args.iter().map(Term::ty).collect();
        let Some(inst) = instance_from_args(generic, &tys) else {
            return self.err(format!(
                "argument types do not fit {c}, or do not determine its type"
            ));
        };
        let mut t = self.kernel(Term::constant(c, inst))?;
        for a in args {
            t = self.kernel(Term::comb(&t, a))?;
        }
        Ok(t)
    }

    /// `x1 … xn : ty. body`. Several names abbreviate nested binders of one
    /// type: `! x y : 'a. p` is `! x : 'a. ! y : 'a. p`. Returns the outermost
    /// abstraction; inner ones are wrapped in `binder` (if any) here.
    fn binder_tail(&mut self, binder: Option<&str>) -> R<Term> {
        let mut names = vec![self.ident()?];
        while matches!(self.peek(), Some(Tok::Ident(_))) {
            names.push(self.ident()?);
        }
        self.expect_sym(":")?;
        let ty = self.ty()?;
        self.expect_sym(".")?;
        for name in &names {
            self.bound.push((name.clone(), ty.clone()));
        }
        let body = self.expr(0);
        for _ in &names {
            self.bound.pop();
        }
        let mut t = body?;
        for (i, name) in names.iter().enumerate().rev() {
            let v = self.kernel(Term::free(name, ty.clone()))?;
            t = self.kernel(Term::abs(&v, &t))?;
            if i > 0
                && let Some(c) = binder
            {
                t = self.apply_notation(c, &[t])?;
            }
        }
        Ok(t)
    }

    fn prefix_expr(&mut self) -> R<Term> {
        if let Some(Tok::Sym(s)) = self.peek().cloned() {
            if s == "\\" || s == "λ" {
                self.pos += 1;
                return self.binder_tail(None);
            }
            if let Some(c) = self.nota.binder_of_symbol(&s) {
                let c = c.to_owned();
                self.pos += 1;
                let lam = self.binder_tail(Some(&c))?;
                return self.apply_notation(&c, &[lam]);
            }
            if let Some((c, p)) = self.nota.prefix_of_symbol(&s) {
                let c = c.to_owned();
                self.pos += 1;
                let arg = self.expr(p)?;
                return self.apply_notation(&c, &[arg]);
            }
        }
        // A bare polymorphic constant applied to arguments: infer its instance
        // from the argument types (`must r p w`), as notation does.
        if let Some(Tok::Ident(n)) = self.peek().cloned()
            && !self.bound.iter().any(|(b, _)| *b == n)
            && !self.frees.iter().any(|(f, _)| *f == n)
            && let Some(generic) = self.thy.const_type(&n)
            && {
                let mut vars = std::collections::BTreeSet::new();
                generic.tyvars(&mut vars);
                !vars.is_empty()
            }
        {
            let generic = generic.clone();
            self.pos += 1;
            let mut args = Vec::new();
            while matches!(self.peek(), Some(Tok::Ident(_))) || self.is_sym("(") {
                args.push(self.atom()?);
            }
            let tys: Vec<&Type> = args.iter().map(Term::ty).collect();
            let Some(inst) = instance_from_args(&generic, &tys) else {
                return self.err(format!(
                    "polymorphic constant {n} needs its type: its arguments do not determine it; write ({n} :: ty)"
                ));
            };
            let mut t = self.kernel(Term::constant(&n, inst))?;
            for a in &args {
                t = self.kernel(Term::comb(&t, a))?;
            }
            return Ok(t);
        }
        let mut head = self.atom()?;
        while matches!(self.peek(), Some(Tok::Ident(_))) || self.is_sym("(") {
            let arg = self.atom()?;
            head = self.kernel(Term::comb(&head, &arg))?;
        }
        Ok(head)
    }

    fn atom(&mut self) -> R<Term> {
        match self.peek().cloned() {
            Some(Tok::Ident(n)) => {
                self.pos += 1;
                if let Some((_, ty)) = self.bound.iter().rev().find(|(b, _)| *b == n) {
                    return self.kernel(Term::free(&n, ty.clone()));
                }
                if let Some((_, ty)) = self.frees.iter().find(|(f, _)| *f == n) {
                    return self.kernel(Term::free(&n, ty.clone()));
                }
                match self.thy.const_type(&n) {
                    Some(g) => {
                        let mut vars = std::collections::BTreeSet::new();
                        g.tyvars(&mut vars);
                        if !vars.is_empty() {
                            return self.err(format!(
                                "polymorphic constant {n} needs its type: ({n} :: ty)"
                            ));
                        }
                        self.kernel(Term::constant(&n, g.clone()))
                    }
                    None => self.err(format!(
                        "unknown name {n}; free variables are written ({n} : ty)"
                    )),
                }
            }
            Some(Tok::Sym(s)) if s == "(" => {
                self.pos += 1;
                let annotated = matches!(
                    (self.toks.get(self.pos), self.toks.get(self.pos + 1)),
                    (Some((Tok::Ident(_) | Tok::Sym(_), _)), Some((Tok::Sym(k), _))) if k == ":" || k == "::"
                ) && !self.is_sym("(")
                    && !self.is_sym("\\")
                    && !self.is_sym("λ");
                if annotated {
                    let name = match self.peek().cloned() {
                        Some(Tok::Ident(n) | Tok::Sym(n)) => n,
                        _ => unreachable!("checked above"),
                    };
                    self.pos += 1;
                    let is_const = self.is_sym("::");
                    self.pos += 1;
                    let ty = self.ty()?;
                    self.expect_sym(")")?;
                    if is_const {
                        if self.thy.const_type(&name).is_none() {
                            return self.err(format!("unknown constant {name}"));
                        }
                        return self.kernel(Term::constant(&name, ty));
                    }
                    if self.bound.iter().any(|(b, t)| *b == name && *t == ty) {
                        return self.err(format!(
                            "free variable ({name} : ...) would be captured by an enclosing binder; rename the binder"
                        ));
                    }
                    return self.kernel(Term::free(&name, ty));
                }
                let t = self.expr(0)?;
                self.expect_sym(")")?;
                Ok(t)
            }
            _ => self.err("expected a term"),
        }
    }
}

fn parser<'a>(
    src: &str,
    thy: &'a Theory,
    nota: &'a Notation,
    frees: &'a [(String, Type)],
) -> R<Parser<'a>> {
    Ok(Parser {
        toks: lex(src, nota)?,
        pos: 0,
        end: src.len(),
        thy,
        nota,
        bound: Vec::new(),
        frees,
        nest: 0,
    })
}

pub fn parse_term(src: &str, thy: &Theory, nota: &Notation) -> R<Term> {
    parse_term_with(src, thy, nota, &[])
}

/// Parse with declared free variables: a bare `name` from `frees` means
/// `(name : ty)`. Binders shadow declared names; constants come last.
pub fn parse_term_with(
    src: &str,
    thy: &Theory,
    nota: &Notation,
    frees: &[(String, Type)],
) -> R<Term> {
    let mut p = parser(src, thy, nota, frees)?;
    let t = p.expr(0)?;
    if p.pos != p.toks.len() {
        return p.err("unexpected input after the term");
    }
    Ok(t)
}

pub fn parse_type(src: &str, thy: &Theory) -> R<Type> {
    parse_type_with(src, thy, &Notation::default())
}

/// A type, with the notation's type abbreviations.
pub fn parse_type_with(src: &str, thy: &Theory, nota: &Notation) -> R<Type> {
    let mut p = parser(src, thy, nota, &[])?;
    let t = p.ty()?;
    if p.pos != p.toks.len() {
        return p.err("unexpected input after the type");
    }
    Ok(t)
}
