use std::collections::BTreeSet;

use canon_kernel::{Term, Type, TypeKind};

use crate::{EnglishError, lg};

pub(crate) struct Pred {
    pub sym: Term,
    pub pos: Vec<String>,
    pub neg: Vec<String>,
    pub binary: bool,
}

/// Glosses (ADR 0014) bound to declared symbols.
pub struct Lexicon {
    pub(crate) preds: Vec<Pred>,
    pub(crate) nouns: Vec<(Vec<String>, Term)>,
    pub(crate) names: Vec<(Vec<String>, Term)>,
    pub(crate) bools: Vec<(Vec<String>, Term, Option<Vec<String>>)>,
    /// Domain nouns (`person` for `'person`) with their type, for `every person VP`.
    pub(crate) domains: Vec<(String, Type)>,
    pub(crate) glosses: Vec<String>,
    pub(crate) words: BTreeSet<String>,
    pub(crate) symbols: BTreeSet<String>,
}

/// Words and commas; one trailing period is dropped. Byte offsets kept.
pub(crate) fn tokenize(text: &str) -> Vec<(String, usize)> {
    let text = text.trim_end();
    let text = text.strip_suffix('.').unwrap_or(text);
    let mut out = Vec::new();
    let mut i = 0;
    let bytes = text.as_bytes();
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() {
            i += 1;
        } else if matches!(bytes[i], b',' | b'(' | b')') {
            out.push(((bytes[i] as char).to_string(), i));
            i += 1;
        } else {
            let start = i;
            while i < bytes.len()
                && !bytes[i].is_ascii_whitespace()
                && !matches!(bytes[i], b',' | b'(' | b')')
            {
                i += 1;
            }
            out.push((text[start..i].to_owned(), start));
        }
    }
    out
}

fn words(s: &str) -> Vec<String> {
    tokenize(s).into_iter().map(|(w, _)| w).collect()
}

/// `is X` -> `is not X`; `has X` -> `does not have X`; `Vs X` -> `does not V X`.
fn negate(gloss: &[String]) -> Result<Vec<String>, EnglishError> {
    let v = &gloss[0];
    let rest = &gloss[1..];
    let mut out = Vec::new();
    let lower = v.to_ascii_lowercase();
    if lower == "is" {
        out.extend([v.clone(), "not".into()]);
    } else {
        let base = if lower == "has" {
            "have".to_owned()
        } else if let Some(s) = lower.strip_suffix("ies") {
            format!("{s}y")
        } else if ["sses", "shes", "ches", "xes", "zes", "oes"]
            .iter()
            .any(|e| lower.ends_with(e))
        {
            lower[..lower.len() - 2].to_owned()
        } else if let Some(s) = lower.strip_suffix('s') {
            s.to_owned()
        } else {
            return Err(EnglishError::Logic(format!(
                "gloss `{}` must start with a third-person singular verb",
                gloss.join(" ")
            )));
        };
        let does = if v.starts_with(|c: char| c.is_uppercase()) {
            "Does"
        } else {
            "does"
        };
        out.extend([does.to_owned(), "not".into(), base]);
    }
    out.extend(rest.iter().cloned());
    Ok(out)
}

/// The domain noun of a type, as the verbalizer speaks it (`thing` if none).
fn type_word(ty: &Type) -> String {
    match ty.kind() {
        TypeKind::Var(n) => {
            let n = n.trim_start_matches('\'');
            if n.chars().count() >= 2 && n.chars().all(char::is_alphabetic) {
                return n.to_owned();
            }
        }
        TypeKind::App(op, args)
            if args.is_empty() && &**op != "bool" && op.chars().count() >= 2 =>
        {
            return op.to_string();
        }
        TypeKind::App(..) => {}
    }
    "thing".to_owned()
}

/// A bool sentence negated at its first auxiliary (`is` to `is not`, ...);
/// none when it contains a connective word.
fn negate_sentence(toks: &[String]) -> Option<Vec<String>> {
    let lower: Vec<String> = toks.iter().map(|t| t.to_ascii_lowercase()).collect();
    if lower
        .iter()
        .any(|w| ["and", "or", "if", "that", "then", ","].contains(&w.as_str()))
    {
        return None;
    }
    let i = (1..toks.len().saturating_sub(1))
        .find(|&i| ["is", "are", "has", "can", "will"].contains(&lower[i].as_str()))?;
    let repl: &[&str] = match lower[i].as_str() {
        "is" => &["is", "not"],
        "are" => &["are", "not"],
        "has" => &["does", "not", "have"],
        "can" => &["cannot"],
        _ => &["will", "not"],
    };
    let mut out = toks[..i].to_vec();
    out.extend(repl.iter().map(|s| (*s).to_owned()));
    out.extend(toks[i + 1..].iter().cloned());
    Some(out)
}

impl Lexicon {
    /// `glosses`: (symbol, gloss text). `frees`: the declared symbols and types.
    /// The symbol's type picks the gloss kind: `'a -> bool` verb phrase,
    /// `'a -> 'a -> bool` transitive verb phrase, `'a` name, `bool` sentence.
    pub fn new(
        glosses: &[(String, String)],
        frees: &[(String, Type)],
    ) -> Result<Lexicon, EnglishError> {
        let mut lex = Lexicon {
            preds: Vec::new(),
            nouns: Vec::new(),
            names: Vec::new(),
            bools: Vec::new(),
            domains: Vec::new(),
            glosses: Vec::new(),
            words: BTreeSet::new(),
            symbols: frees.iter().map(|(n, _)| n.clone()).collect(),
        };
        let mut seen: BTreeSet<Vec<String>> = BTreeSet::new();
        for (sym, gloss) in glosses {
            let ty = frees
                .iter()
                .find(|(n, _)| n == sym)
                .map(|(_, t)| t)
                .ok_or_else(|| {
                    EnglishError::Logic(format!("gloss for undeclared symbol `{sym}`"))
                })?;
            let toks = words(gloss);
            if toks.is_empty() {
                return Err(EnglishError::Logic(format!("empty gloss for `{sym}`")));
            }
            let term = Term::free(sym, ty.clone()).map_err(lg)?;
            lex.words
                .extend(toks.iter().map(|w| w.to_ascii_lowercase()));
            lex.glosses.push(toks.join(" "));
            let kind = match ty.dest_fun() {
                None if ty.is_bool() => Kind::Bool,
                None => Kind::Name,
                Some((_, c)) if c.is_bool() => Kind::Unary,
                Some((_, c)) if c.dest_fun().is_some_and(|(_, d)| d.is_bool()) => Kind::Binary,
                Some(_) => {
                    return Err(EnglishError::Logic(format!(
                        "symbol `{sym}` has a type with no gloss kind (want 'a, bool, 'a -> bool or 'a -> 'a -> bool)"
                    )));
                }
            };
            let key = {
                let mut k = toks.clone();
                k[0] = k[0].to_ascii_lowercase();
                k.insert(0, format!("{kind:?}"));
                k
            };
            if !seen.insert(key) {
                return Err(EnglishError::Logic(format!("duplicate gloss `{gloss}`")));
            }
            match kind {
                Kind::Bool => {
                    let neg = negate_sentence(&toks);
                    lex.bools.push((toks, term, neg));
                }
                Kind::Name => lex.names.push((toks, term)),
                Kind::Unary | Kind::Binary => {
                    let neg = negate(&toks)?;
                    if kind == Kind::Unary
                        && toks.len() > 2
                        && toks[0].eq_ignore_ascii_case("is")
                        && (toks[1].eq_ignore_ascii_case("a") || toks[1].eq_ignore_ascii_case("an"))
                    {
                        let noun = toks[2..].to_vec();
                        if lex.nouns.iter().any(|(n, _)| *n == noun) {
                            return Err(EnglishError::Logic(format!(
                                "noun `{}` is introduced by two glosses",
                                noun.join(" ")
                            )));
                        }
                        lex.nouns.push((noun, term.clone()));
                    }
                    if let Some((dom, _)) = ty.dest_fun() {
                        let w = type_word(dom);
                        if w != "thing" && !lex.domains.iter().any(|(d, _)| *d == w) {
                            lex.words.insert(w.clone());
                            lex.domains.push((w, dom.clone()));
                        }
                    }
                    lex.preds.push(Pred {
                        sym: term,
                        pos: toks,
                        neg,
                        binary: kind == Kind::Binary,
                    });
                }
            }
        }
        Ok(lex)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Bool,
    Name,
    Unary,
    Binary,
}
