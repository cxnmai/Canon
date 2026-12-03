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
//! ```
//!
//! Predicates are free variables too: `var employee may_enter : 'person -> bool`.
//! A line starting with whitespace continues the previous statement. The exit
//! status is 0 iff every `claim` was proved and every `refute` got a certified
//! countermodel.

use canon_audit::{Outcome, Premise, countermodel, report};
use canon_kernel::{Term, Type};
use canon_logic::Logic;
use canon_syntax::parse_type;
use std::process::ExitCode;

const MAX_DOMAIN: usize = 3;

#[derive(Debug)]
enum Stmt {
    Var(Vec<String>, String),
    Premise(String, String),
    Claim(String, String),
    Refute(String, String),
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
                if label.is_empty() || label.contains(char::is_whitespace) {
                    return Err(format!("line {n}: a label is one word, got `{label}`"));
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
                "premise" => {
                    let (l, b) = labelled(rest)?;
                    Stmt::Premise(l, b)
                }
                "claim" => {
                    let (l, b) = labelled(rest)?;
                    Stmt::Claim(l, b)
                }
                "refute" => {
                    let (l, b) = labelled(rest)?;
                    Stmt::Refute(l, b)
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
            Stmt::Claim(label, body) | Stmt::Refute(label, body) => {
                let expect_proof = body_kind_is_claim(src, n);
                let goal = parse(&l, &frees, &body)?;
                if !goal.ty().is_bool() {
                    return Err(format!(
                        "line {n}: `{label}` is not a statement (type bool)"
                    ));
                }
                let stated: Vec<Term> = premises.iter().map(|p| p.statement.clone()).collect();
                writeln!(
                    out,
                    "== {} {label} (line {n}) ==",
                    if expect_proof { "claim" } else { "refute" }
                )
                .ok();
                let proved = l
                    .prove(&stated, &goal)
                    .map_err(|e| format!("line {n}: {e:?}"))?;
                match proved {
                    Some(th) => {
                        let r = report(&mut l, &th, &premises, MAX_DOMAIN)
                            .map_err(|e| format!("line {n}: {e:?}"))?;
                        writeln!(out, "Proved.\n{r}").ok();
                        if !expect_proof {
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
                                if expect_proof {
                                    all_ok = false;
                                }
                            }
                            Outcome::NoModel { searched_up_to } => {
                                writeln!(
                                    out,
                                    "Undecided: no proof found, and no countermodel with at most {searched_up_to} element(s)."
                                )
                                .ok();
                                all_ok = false;
                            }
                        }
                        if expect_proof {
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

/// Whether the statement starting at line `n` is a `claim` (else `refute`).
fn body_kind_is_claim(src: &str, n: usize) -> bool {
    src.lines()
        .nth(n - 1)
        .is_some_and(|l| l.trim_start().starts_with("claim"))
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
