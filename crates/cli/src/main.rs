//! `canon check <file.cn>`: prove each claim from the declared premises and
//! print its premise report, or show why it does not follow.
//!
//! File format v0 (core notation; controlled English is M5):
//!
//! ```text
//! -- a comment
//! var dana bob : 'person         -- declare free variables (bare names in formulas)
//! premise Rule: ! x : 'person. employee x ==> may_enter x
//! claim Dana: may_enter dana      -- expected to follow
//! refute Bob: may_enter bob       -- expected NOT to follow: show a countermodel
//! claim Short from Rule, Badge: may_enter dana   -- only these premises
//! def must := \r : 'w -> 'w -> bool. \p : 'w -> bool. \w : 'w. ! v : 'w. r w v ==> p v
//! ```
//!
//! Predicates are free variables too: `var employee may_enter : 'person -> bool`.
//! `def` makes a kernel definition (conservative, never a premise); reports list
//! the definitions a claim uses.
//! A line starting with whitespace continues the previous statement. The exit
//! status is 0 iff every `claim` was proved and every `refute` got a certified
//! countermodel.

use canon_audit::{Outcome, Premise, consistency, countermodel, report};
use canon_kernel::{Term, Type};
use canon_logic::Logic;
use canon_syntax::parse_type;
use std::process::ExitCode;

const MAX_DOMAIN: usize = 3;

#[derive(Debug)]
enum Stmt {
    Var(Vec<String>, String),
    Def(String, String),
    Premise(String, String),
    /// `claim` (refute = false) or `refute` (refute = true), optionally
    /// restricted to the premises named after `from`.
    Goal {
        refute: bool,
        label: String,
        from: Option<Vec<String>>,
        body: String,
    },
}

/// Split the file into statements: (first line number, statement).
fn statements(src: &str) -> Result<Vec<(usize, Stmt)>, String> {
    let mut joined: Vec<(usize, String)> = Vec::new();
    for (i, raw) in src.lines().enumerate() {
        let line = match raw.find("--") {
            Some(k) => &raw[..k],
            None => raw,
        };
        if line.trim().is_empty() {
            continue;
        }
        if line.starts_with(char::is_whitespace) {
            let Some(last) = joined.last_mut() else {
                return Err(format!(
                    "line {}: continuation with nothing to continue",
                    i + 1
                ));
            };
            last.1.push(' ');
            last.1.push_str(line.trim());
        } else {
            joined.push((i + 1, line.trim().to_string()));
        }
    }
    joined
        .into_iter()
        .map(|(n, s)| {
            let (kw, rest) = s.split_once(char::is_whitespace).unwrap_or((&s, ""));
            let labelled = |rest: &str| -> Result<(String, String), String> {
                let (label, body) = rest
                    .split_once(':')
                    .ok_or_else(|| format!("line {n}: expected `{kw} Label: formula`"))?;
                let label = label.trim();
                if label.is_empty() {
                    return Err(format!("line {n}: missing label"));
                }
                Ok((label.to_string(), body.trim().to_string()))
            };
            let stmt = match kw {
                "var" => {
                    let (names, ty) = rest
                        .split_once(':')
                        .ok_or_else(|| format!("line {n}: expected `var name ... : type`"))?;
                    let names: Vec<String> = names.split_whitespace().map(String::from).collect();
                    if names.is_empty() {
                        return Err(format!("line {n}: `var` needs at least one name"));
                    }
                    Stmt::Var(names, ty.trim().to_string())
                }
                "def" => {
                    let (name, body) = rest
                        .split_once(":=")
                        .ok_or_else(|| format!("line {n}: expected `def name := term`"))?;
                    let name = name.trim();
                    if name.is_empty() || name.contains(char::is_whitespace) {
                        return Err(format!(
                            "line {n}: a definition name is one word, got `{name}`"
                        ));
                    }
                    Stmt::Def(name.to_string(), body.trim().to_string())
                }
                "premise" => {
                    let (l, b) = labelled(rest)?;
                    if l.contains(char::is_whitespace) {
                        return Err(format!("line {n}: a label is one word, got `{l}`"));
                    }
                    Stmt::Premise(l, b)
                }
                "claim" | "refute" => {
                    let (head, body) = labelled(rest)?;
                    let (label, from) = match head.split_once(" from ") {
                        Some((label, names)) => (
                            label.trim().to_string(),
                            Some(names.split(',').map(|s| s.trim().to_string()).collect()),
                        ),
                        None => (head, None),
                    };
                    if label.is_empty() || label.contains(char::is_whitespace) {
                        return Err(format!("line {n}: a label is one word, got `{label}`"));
                    }
                    Stmt::Goal {
                        refute: kw == "refute",
                        label,
                        from,
                        body,
                    }
                }
                other => return Err(format!("line {n}: unknown statement `{other}`")),
            };
            Ok((n, stmt))
        })
        .collect()
}

fn check(src: &str, out: &mut String) -> Result<bool, String> {
    use std::fmt::Write;
    let mut l = Logic::new_classical().map_err(|e| format!("{e:?}"))?;
    let mut frees: Vec<(String, Type)> = Vec::new();
    let mut premises: Vec<Premise> = Vec::new();
    let mut all_ok = true;
    for (n, stmt) in statements(src)? {
        let parse = |l: &Logic, frees: &[(String, Type)], body: &str| -> Result<Term, String> {
            l.parse_with(body, frees)
                .map_err(|e| format!("line {n}: {e:?}"))
        };
        match stmt {
            Stmt::Var(names, ty) => {
                let ty = parse_type(&ty, &l.thy).map_err(|e| format!("line {n}: {e}"))?;
                for name in names {
                    if frees.iter().any(|(f, _)| *f == name) {
                        return Err(format!("line {n}: `{name}` is already declared"));
                    }
                    frees.push((name, ty.clone()));
                }
            }
            Stmt::Def(name, body) => {
                let rhs = parse(&l, &frees, &body)?;
                l.define(&name, &rhs).map_err(|e| {
                    format!("line {n}: definition `{name}`: {e:?} (the body must be closed)")
                })?;
            }
            Stmt::Premise(label, body) => {
                if premises.iter().any(|p| p.label == label) {
                    return Err(format!("line {n}: premise `{label}` is already declared"));
                }
                let t = parse(&l, &frees, &body)?;
                if !t.ty().is_bool() {
                    return Err(format!(
                        "line {n}: premise `{label}` is not a statement (type bool)"
                    ));
                }
                premises.push(Premise {
                    label,
                    statement: t,
                });
            }
            Stmt::Goal {
                refute,
                label,
                from,
                body,
            } => {
                let goal = parse(&l, &frees, &body)?;
                if !goal.ty().is_bool() {
                    return Err(format!(
                        "line {n}: `{label}` is not a statement (type bool)"
                    ));
                }
                let selected: Vec<Premise> = match &from {
                    None => premises.clone(),
                    Some(names) => names
                        .iter()
                        .map(|name| {
                            premises
                                .iter()
                                .find(|p| p.label == *name)
                                .cloned()
                                .ok_or_else(|| {
                                    format!(
                                        "line {n}: no premise `{name}` declared before this line"
                                    )
                                })
                        })
                        .collect::<Result<_, _>>()?,
                };
                let stated: Vec<Term> = selected.iter().map(|p| p.statement.clone()).collect();
                let scope = match &from {
                    None => String::new(),
                    Some(names) => format!(" from {}", names.join(", ")),
                };
                writeln!(
                    out,
                    "== {} {label}{scope} (line {n}) ==",
                    if refute { "refute" } else { "claim" }
                )
                .ok();
                let proved = l
                    .prove(&stated, &goal)
                    .map_err(|e| format!("line {n}: {e:?}"))?;
                match proved {
                    Some(th) => {
                        let r = report(&mut l, &th, &selected, MAX_DOMAIN)
                            .map_err(|e| format!("line {n}: {e:?}"))?;
                        writeln!(out, "Proved.\n{r}").ok();
                        if refute {
                            writeln!(out, "UNEXPECTED: marked `refute`, but it follows.").ok();
                            all_ok = false;
                        }
                    }
                    None => {
                        match countermodel(&mut l, &stated, &goal, MAX_DOMAIN)
                            .map_err(|e| format!("line {n}: {e:?}"))?
                        {
                            Outcome::Model(c) => {
                                writeln!(
                                    out,
                                    "Does not follow. Kernel-certified countermodel with {} element(s); all premises hold, the claim fails:",
                                    c.domain_size
                                )
                                .ok();
                                for (p, v) in &c.assignment {
                                    writeln!(out, "  {p} := {v}").ok();
                                }
                                if !refute {
                                    all_ok = false;
                                }
                            }
                            Outcome::NoModel {
                                searched_up_to,
                                capped_at,
                            } => {
                                writeln!(
                                    out,
                                    "Undecided: no proof found, and no countermodel with at most {searched_up_to} element(s){}.",
                                    match capped_at {
                                        Some(d) => format!(
                                            "; the search stopped at {d} element(s) because there are too many assignments (cap {})",
                                            canon_audit::MAX_ASSIGNMENTS
                                        ),
                                        None => String::new(),
                                    }
                                )
                                .ok();
                                // No countermodel may mean no model at all: say what we know.
                                match consistency(&mut l, &stated, MAX_DOMAIN)
                                    .map_err(|e| format!("line {n}: {e:?}"))?
                                {
                                    Outcome::Model(_) => writeln!(out, "The premises are consistent (certified model).").ok(),
                                    Outcome::NoModel { .. } => writeln!(
                                        out,
                                        "WARNING: no model of these premises either; they may be inconsistent."
                                    )
                                    .ok(),
                                };
                                all_ok = false;
                            }
                        }
                        if !refute {
                            writeln!(out, "UNEXPECTED: marked `claim`, but not proved.").ok();
                        }
                    }
                }
                writeln!(out).ok();
            }
        }
    }
    Ok(all_ok)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let (Some("check"), Some(path)) = (args.get(1).map(String::as_str), args.get(2)) else {
        eprintln!("usage: canon check <file.cn>");
        return ExitCode::from(2);
    };
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{path}: {e}");
            return ExitCode::from(2);
        }
    };
    let mut out = String::new();
    match check(&src, &mut out) {
        Ok(ok) => {
            print!("{out}");
            if ok {
                println!("{path}: all expectations met.");
                ExitCode::SUCCESS
            } else {
                println!("{path}: some expectations failed.");
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            print!("{out}");
            eprintln!("{path}: {e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statements_join_continuations_and_drop_comments() {
        let s =
            statements("-- c\nvar a b : 'p\npremise P: f a\n   ==> g b -- tail\nclaim C: g b\n")
                .unwrap();
        assert_eq!(s.len(), 3);
        assert!(matches!(&s[1].1, Stmt::Premise(l, b) if l == "P" && b == "f a ==> g b"));
        let s = statements("claim C from A, B: x\nrefute D: y\ndef d := \\x : bool. x\n").unwrap();
        assert!(
            matches!(&s[0].1, Stmt::Goal { refute: false, label, from: Some(f), .. } if label == "C" && f == &["A", "B"])
        );
        assert!(matches!(
            &s[1].1,
            Stmt::Goal {
                refute: true,
                from: None,
                ..
            }
        ));
        assert!(matches!(&s[2].1, Stmt::Def(name, _) if name == "d"));
    }

    #[test]
    fn bad_statements_are_errors_with_line_numbers() {
        assert!(statements("premise: x").unwrap_err().contains("line 1"));
        assert!(
            statements("frobnicate X: y")
                .unwrap_err()
                .contains("unknown statement")
        );
        assert!(
            statements("  dangling")
                .unwrap_err()
                .contains("continuation")
        );
    }
}
