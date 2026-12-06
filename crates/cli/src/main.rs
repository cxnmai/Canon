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
//! premise Link [A]: must r (\w : 'w. know w ==> sin w) w0   -- reading A only
//! premise Link [B]: know w0 ==> must r sin w0                  -- reading B only
//! claim Fatal: must r sin w0          -- checked under each reading
//! refute Fatal2 [A]: must r sin w0    -- only under reading A
//! question Fatal3: must r sin w0      -- report under each reading, expect nothing
//! ```
//!
//! Readings: a premise tagged `[R]` belongs only to reading `R`; untagged
//! premises belong to every reading. An untagged claim is checked under every
//! reading declared so far, and if the verdicts differ Canon prints
//! INTERPRETATION-SENSITIVE: the conclusion depends on how the text is read.
//!
//! `background L: formula` declares an assumption the author grants rather
//! than argues for (X13): it is used like a premise, and every report marks
//! it `(background)`. When a claim does not follow, Canon prints the step the
//! argument takes and the assumptions it would need; grant the harmless ones
//! as background, and what remains is the crux.
//!
//! Defeasible layer (ADR 0015): `rule L: φ` is a presumptive rule, `unless L: E`
//! an exception to it (a critical question answered against the rule defeats
//! it), `objection L: φ` an attackable counter-premise, and
//! `objection L against R: E` an undercutter: `E` defeats rule `R`, and the
//! attack stands or falls with `L` (X16). `prefer A over B` makes item `A`
//! strictly stronger than `B`: an attack from weaker on stronger is reversed
//! (ABA+). `equivocation O: word in A and B` objects that `word` means one
//! thing in statement `A` and another in `B` (X19): defeasible goals then
//! read `word` in `B` as its own symbol, linked to `word` by the attackable
//! rule `Same(word)`, which `O` undercuts with `shift_word`; reply with
//! `objection D: ~ shift_word`. `defend L: φ` expects
//! the claim to be accepted under grounded semantics; `assess L: φ` just
//! reports. Ordinary premises are attackable there, `background` is not.
//! Deductive goals (`claim`, `refute`, `question`) ignore rules, exceptions and
//! objections.
//!
//! After `kind person`, core notation may write `person` for the type
//! `'person` (`! x : person. ...`, `var x : person`).
//! Predicates are free variables too: `var employee may_enter : 'person -> bool`.
//! `gloss employee: is an employee` says how to read a symbol in English
//! (ADR 0014): a verb phrase for a predicate or relation, a name for an
//! individual, a sentence for a bool. Once a file has glosses, claims,
//! suggested assumptions and alternative readings are also printed in English.
//! `def` makes a kernel definition (conservative, never a premise); reports list
//! the definitions a claim uses.
//! A line starting with whitespace continues the previous statement. The exit
//! status is 0 iff every `claim` was proved and every `refute` got a certified
//! countermodel (`question`s never fail).

use canon_argue::{Exception, Item, Kind, Status, Theory, assess, explain};
use canon_audit::bridges::{bridges, step};
use canon_audit::readings::variants;
use canon_audit::{Outcome, Premise, consistency, countermodel, report};
use canon_english::{EnglishError, Lexicon, parse_sentence};
use canon_kernel::{Term, Type};
use canon_logic::Logic;
use canon_logic::english::{Glosses, english};
use canon_syntax::parse_type_with;
use std::process::ExitCode;

/// Bridge suggestions shown for a claim that does not follow.
const MAX_BRIDGES: usize = 3;

const MAX_DOMAIN: usize = 3;

#[derive(Debug)]
enum Stmt {
    Var(Vec<String>, String),
    /// `kind person`: a sort of individuals, used by `property ... of person`.
    Kind(String),
    /// `sentence/property/relation/individual NAME [of KIND]: gloss`:
    /// `var` and `gloss` in one plain declaration. `ty` is core notation
    /// built from the kind; `kind` is checked against declared kinds.
    Word {
        name: String,
        ty: String,
        kind: Option<String>,
        gloss: String,
    },
    /// `gloss symbol: phrase`.
    Gloss(String, String),
    Def(String, String),
    /// A premise, optionally belonging to one reading (`premise L [A]: ...`);
    /// `background` marks one the author grants rather than argues for.
    Premise {
        label: String,
        reading: Option<String>,
        body: String,
        background: bool,
    },
    /// `claim` (refute = false) or `refute` (refute = true), optionally
    /// restricted to one reading and to the premises named after `from`.
    Goal {
        refute: bool,
        /// `question`: report the verdict(s), expect nothing.
        question: bool,
        label: String,
        reading: Option<String>,
        from: Option<Vec<String>>,
        body: String,
    },
    /// `rule L: φ` or `objection L: φ` (ADR 0015): attackable, used only by
    /// `defend`/`assess` goals. `objection L against R: E` also makes `E` an
    /// exception to rule `R` (an undercutter that stands or falls with `L`).
    Defeasible {
        kind: Kind,
        label: String,
        body: String,
        against: Option<String>,
    },
    /// `unless R: E`: an exception (undercutter) to rule `R`.
    Unless {
        rule: String,
        body: String,
    },
    /// `equivocation O: word in A and B`: objection `O` says `word` means
    /// one thing in statement `A` and another in `B` (X19). For defeasible
    /// goals, `word` in `B` becomes its own symbol, linked to `word` by an
    /// attackable rule `Same(word)` that `O` undercuts.
    Equivocation {
        label: String,
        word: String,
        first: String,
        second: String,
    },
    /// `prefer A over B`: item `A` is strictly stronger than item `B` (ABA+).
    Prefer {
        stronger: String,
        weaker: String,
    },
    /// `defend L: φ` (expects accepted) or `assess L: φ` (expects nothing).
    Assess {
        defend: bool,
        label: String,
        body: String,
    },
}

/// `Label` or `Label [R]` (reading `R`).
fn split_reading(head: &str, n: usize) -> Result<(String, Option<String>), String> {
    let head = head.trim();
    let (label, reading) = match head.split_once('[') {
        Some((label, rest)) => {
            let r = rest
                .strip_suffix(']')
                .ok_or_else(|| format!("line {n}: expected `Label [Reading]`"))?
                .trim();
            if r.is_empty() || r.contains(char::is_whitespace) {
                return Err(format!("line {n}: a reading name is one word, got `{r}`"));
            }
            (label.trim(), Some(r.to_string()))
        }
        None => (head, None),
    };
    if label.is_empty() || label.contains(char::is_whitespace) {
        return Err(format!("line {n}: a label is one word, got `{label}`"));
    }
    Ok((label.to_string(), reading))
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
                "kind" => {
                    let k = rest.trim();
                    if k.is_empty() || !k.chars().all(|c| c.is_alphanumeric() || c == '_') {
                        return Err(format!("line {n}: expected `kind name` (one word)"));
                    }
                    Stmt::Kind(k.to_string())
                }
                "sentence" | "property" | "relation" | "individual" => {
                    let (head, gloss) = labelled(rest)?;
                    let (name, kind) = match head.split_once(" of ") {
                        Some((nm, k)) => (nm.trim().to_string(), Some(k.trim().to_string())),
                        None => (head.trim().to_string(), None),
                    };
                    if name.contains(char::is_whitespace) || gloss.is_empty() {
                        return Err(format!(
                            "line {n}: expected `{kw} name{}: phrase`",
                            if kw == "sentence" { "" } else { " of kind" }
                        ));
                    }
                    let ty = match (kw, &kind) {
                        ("sentence", None) => "bool".to_string(),
                        ("sentence", Some(_)) => {
                            return Err(format!("line {n}: a `sentence` has no kind"));
                        }
                        (_, None) => {
                            return Err(format!("line {n}: expected `{kw} {name} of <kind>: ...`"));
                        }
                        ("property", Some(k)) => format!("'{k} -> bool"),
                        ("relation", Some(k)) => format!("'{k} -> '{k} -> bool"),
                        (_, Some(k)) => format!("'{k}"),
                    };
                    Stmt::Word {
                        name,
                        ty,
                        kind,
                        gloss,
                    }
                }
                "gloss" => {
                    let (sym, phrase) = labelled(rest)?;
                    if sym.contains(char::is_whitespace) || phrase.is_empty() {
                        return Err(format!("line {n}: expected `gloss symbol: phrase`"));
                    }
                    Stmt::Gloss(sym, phrase)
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
                "premise" | "background" => {
                    let (head, body) = labelled(rest)?;
                    let (label, reading) = split_reading(&head, n)?;
                    Stmt::Premise {
                        label,
                        reading,
                        body,
                        background: kw == "background",
                    }
                }
                "claim" | "refute" | "question" => {
                    let (head, body) = labelled(rest)?;
                    let (head, from) = match head.split_once(" from ") {
                        Some((h, names)) => (
                            h.to_string(),
                            Some(names.split(',').map(|s| s.trim().to_string()).collect()),
                        ),
                        None => (head, None),
                    };
                    let (label, reading) = split_reading(&head, n)?;
                    Stmt::Goal {
                        refute: kw == "refute",
                        question: kw == "question",
                        label,
                        reading,
                        from,
                        body,
                    }
                }
                "rule" | "objection" => {
                    let (head, body) = labelled(rest)?;
                    let (head, against) = match head.split_once(" against ") {
                        Some((h, r)) if kw == "objection" => {
                            (h.to_string(), Some(r.trim().to_string()))
                        }
                        _ => (head, None),
                    };
                    let (label, reading) = split_reading(&head, n)?;
                    if reading.is_some() {
                        return Err(format!(
                            "line {n}: `{kw}` cannot belong to a reading (ADR 0015 v1)"
                        ));
                    }
                    Stmt::Defeasible {
                        kind: if kw == "rule" {
                            Kind::Rule
                        } else {
                            Kind::Objection
                        },
                        label,
                        body,
                        against,
                    }
                }
                "unless" => {
                    let (rule, body) = labelled(rest)?;
                    Stmt::Unless { rule, body }
                }
                "equivocation" => {
                    let (label, body) = labelled(rest)?;
                    let bad = || format!("line {n}: expected `equivocation O: word in A and B`");
                    let (word, sites) = body.split_once(" in ").ok_or_else(bad)?;
                    let (first, second) = sites.split_once(" and ").ok_or_else(bad)?;
                    let (word, first, second) = (word.trim(), first.trim(), second.trim());
                    if [word, first, second]
                        .iter()
                        .any(|s| s.is_empty() || s.contains(char::is_whitespace))
                    {
                        return Err(bad());
                    }
                    if first == second {
                        return Err(format!(
                            "line {n}: `equivocation`: name two different statements"
                        ));
                    }
                    Stmt::Equivocation {
                        label,
                        word: word.to_string(),
                        first: first.to_string(),
                        second: second.to_string(),
                    }
                }
                "prefer" => {
                    let (stronger, weaker) = rest
                        .split_once(" over ")
                        .ok_or_else(|| format!("line {n}: expected `prefer A over B`"))?;
                    let (stronger, weaker) = (stronger.trim(), weaker.trim());
                    if [stronger, weaker]
                        .iter()
                        .any(|s| s.is_empty() || s.contains(char::is_whitespace))
                    {
                        return Err(format!(
                            "line {n}: expected `prefer A over B` with two labels"
                        ));
                    }
                    Stmt::Prefer {
                        stronger: stronger.to_string(),
                        weaker: weaker.to_string(),
                    }
                }
                "defend" | "assess" => {
                    let (head, body) = labelled(rest)?;
                    if head.contains(" from ") || head.contains('[') {
                        return Err(format!(
                            "line {n}: `{kw}` takes no reading or `from` list (ADR 0015 v1)"
                        ));
                    }
                    let (label, _) = split_reading(&head, n)?;
                    Stmt::Assess {
                        defend: kw == "defend",
                        label,
                        body,
                    }
                }
                other => return Err(format!("line {n}: unknown statement `{other}`")),
            };
            Ok((n, stmt))
        })
        .collect()
}

/// A declared premise and the reading it belongs to (`None`: every reading).
struct Declared {
    label: String,
    reading: Option<String>,
    statement: Term,
    /// Granted by the author rather than argued for (`background`).
    background: bool,
}

/// The outcome of checking one goal under one reading.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Verdict {
    Proved,
    Refuted,
    Undecided,
}

impl Verdict {
    fn describe(self) -> &'static str {
        match self {
            Verdict::Proved => "follows",
            Verdict::Refuted => "does not follow (certified countermodel)",
            Verdict::Undecided => "undecided",
        }
    }
}

/// `t` in English on its own indented line, if the file has glosses.
fn say(l: &Logic, g: &Glosses, t: &Term) -> String {
    if g.0.is_empty() {
        String::new()
    } else {
        format!("\n      {}", english(l, t, g))
    }
}

/// A premise or claim body: a core-notation formula, or a quoted
/// controlled-English sentence read with the file's glosses (ADR 0014).
/// English is echoed as the formula Canon understood, and with `echo` a
/// formula is echoed in English; an ambiguous sentence is an error that
/// lists every reading.
fn parse_body(
    l: &Logic,
    frees: &[(String, Type)],
    g: &Glosses,
    body: &str,
    n: usize,
    echo: bool,
    out: &mut String,
) -> Result<Term, String> {
    use std::fmt::Write;
    let Some(text) = body.strip_prefix('"').and_then(|b| b.strip_suffix('"')) else {
        let t = l
            .parse_with(body, frees)
            .map_err(|e| format!("line {n}: {e:?}"))?;
        // The English echo: a formula written in core notation, read back
        // with the file's glosses, so the author can see what it says.
        if echo && !g.0.is_empty() && t.ty().is_bool() {
            writeln!(
                out,
                "line {n}: {} reads as: {}",
                l.print_plain(&t),
                english(l, &t, g)
            )
            .ok();
        }
        return Ok(t);
    };
    let pairs: Vec<(String, String)> = g.0.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    let lex = Lexicon::new(&pairs, frees).map_err(|e| format!("line {n}: {e}"))?;
    match parse_sentence(l, &lex, text) {
        Ok(t) => {
            writeln!(
                out,
                "line {n}: \"{text}\" is read as: {}",
                l.print_plain(&t)
            )
            .ok();
            Ok(t)
        }
        Err(EnglishError::Ambiguous { readings }) => {
            let listed: Vec<String> = readings
                .iter()
                .map(|r| format!("  - {}\n      {}", english(l, r, g), l.print_plain(r)))
                .collect();
            Err(format!(
                "line {n}: \"{text}\" has {} readings. Write the one you mean, or declare each with `premise Label [Reading]:`\n{}",
                readings.len(),
                listed.join("\n")
            ))
        }
        Err(e) => Err(format!("line {n}: {e}")),
    }
}

/// Prove `goal` from `selected`, or find a certified countermodel; print the result.
fn run_goal(
    l: &mut Logic,
    selected: &[Premise],
    goal: &Term,
    g: &Glosses,
    out: &mut String,
) -> Result<(Verdict, Vec<String>), String> {
    use std::fmt::Write;
    let stated: Vec<Term> = selected.iter().map(|p| p.statement.clone()).collect();
    if let Some(th) = l.prove(&stated, goal).map_err(|e| format!("{e:?}"))? {
        let r = report(l, &th, selected, MAX_DOMAIN).map_err(|e| format!("{e:?}"))?;
        writeln!(out, "Proved.\n{r}").ok();
        return Ok((Verdict::Proved, r.used));
    }
    match countermodel(l, &stated, goal, MAX_DOMAIN).map_err(|e| format!("{e:?}"))? {
        Outcome::Model(c) => {
            let size = match c.domain_size {
                0 => String::new(),
                n => format!(" with {n} individual(s)"),
            };
            writeln!(
                out,
                "Does not follow. Kernel-certified countermodel{size}: all premises hold, the claim fails:"
            )
            .ok();
            for (p, v) in &c.assignment {
                writeln!(out, "  {p} := {v}").ok();
            }
            let whole = step(l, &stated, goal, MAX_DOMAIN).map_err(|e| format!("{e:?}"))?;
            if let Some(s) = &whole {
                writeln!(
                    out,
                    "The step the argument takes (certified: with it the claim is proved, and the premises plus it have a model):\n  * {}{}",
                    l.print_plain(&s.assumptions[0]),
                    say(l, g, &s.assumptions[0])
                )
                .ok();
            }
            let mut found =
                bridges(l, &stated, goal, MAX_DOMAIN, MAX_BRIDGES).map_err(|e| format!("{e:?}"))?;
            found.retain(|b| {
                whole
                    .as_ref()
                    .is_none_or(|s| s.assumptions != b.assumptions)
            });
            if !found.is_empty() {
                writeln!(
                    out,
                    "Where it can fail: unstated assumptions that would make it follow (each certified the same way):"
                )
                .ok();
                for b in &found {
                    let shown: Vec<String> =
                        b.assumptions.iter().map(|a| l.print_plain(a)).collect();
                    let said: String = b.assumptions.iter().map(|a| say(l, g, a)).collect();
                    writeln!(out, "  + {}{said}", shown.join("  and  ")).ok();
                }
            }
            Ok((Verdict::Refuted, Vec::new()))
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
                        "; the search stopped at {d} element(s): grounding the problem there needs more than {} propositional variables",
                        canon_audit::MAX_GROUND_VARS
                    ),
                    None => String::new(),
                }
            )
            .ok();
            // No countermodel may mean no model at all: say what we know.
            match consistency(l, &stated, MAX_DOMAIN).map_err(|e| format!("{e:?}"))? {
                Outcome::Model(_) => {
                    writeln!(out, "The premises are consistent (certified model).").ok()
                }
                Outcome::NoModel { .. } => writeln!(
                    out,
                    "WARNING: no model of these premises either; they may be inconsistent."
                )
                .ok(),
            };
            Ok((Verdict::Undecided, Vec::new()))
        }
    }
}

/// Same-meaning presumptions (Walton 2000, Rule 5: a term that occurs
/// twice is presumed to mean the same at both occurrences). A pivot is a
/// symbol the argument needs to mean the same in several statements:
/// renaming it in one of them alone, keeping the others, leaves a certified
/// countermodel. Equivocation is that presumption failing on a pivot.
/// `sites`: the statements of one proof or line of support, with labels;
/// the claim is a site too. Returns each pivot with the sites it links.
fn pivots(
    l: &mut Logic,
    sites: &[(String, Term)],
    claim: &Term,
) -> Result<Vec<(String, Vec<String>)>, String> {
    let err = |e: canon_logic::LogicError| format!("{e:?}");
    let kerr = |e: canon_kernel::KernelError| format!("{e:?}");
    let mut all: Vec<(String, Term)> = sites.to_vec();
    all.push(("the claim".to_string(), claim.clone()));
    let mut symbols = std::collections::BTreeSet::new();
    for (_, t) in &all {
        t.free_vars(&mut symbols);
    }
    let mut found = Vec::new();
    for (name, ty) in symbols {
        let var = Term::free(&name, ty.clone()).map_err(kerr)?;
        let holding: Vec<usize> = (0..all.len())
            .filter(|&i| all[i].1.has_free(&name, &ty))
            .collect();
        if holding.len() < 2 {
            continue;
        }
        let other = Term::free(&format!("{name}·other sense"), ty.clone()).map_err(kerr)?;
        let mut needed = Vec::new();
        for &i in &holding {
            let renamed = rename(l, &all[i].1, &var, &other).map_err(kerr)?;
            let mut premises: Vec<Term> = all[..all.len() - 1]
                .iter()
                .map(|(_, t)| t.clone())
                .collect();
            let mut goal = claim.clone();
            if i == all.len() - 1 {
                goal = renamed;
            } else {
                premises[i] = renamed;
            }
            if l.prove(&premises, &goal).map_err(err)?.is_some() {
                continue;
            }
            if let Outcome::Model(_) =
                countermodel(l, &premises, &goal, MAX_DOMAIN).map_err(|e| format!("{e:?}"))?
            {
                needed.push(i);
            }
        }
        if needed.is_empty() {
            continue;
        }
        // The sites the presumption links: the ones that each need it, or,
        // if only one does, every site that uses the term.
        let linked = if needed.len() >= 2 { needed } else { holding };
        found.push((
            name.to_string(),
            linked.iter().map(|&i| all[i].0.clone()).collect(),
        ));
    }
    Ok(found)
}

/// Print the pivots of a proof or line of support.
fn write_pivots(pv: &[(String, Vec<String>)], g: &Glosses, out: &mut String) {
    use std::fmt::Write;
    if pv.is_empty() {
        return;
    }
    writeln!(
        out,
        "Same meaning presumed (Walton 2000, rule 5): the argument needs each word below to mean the same wherever it occurs. If it shifts between these places (equivocation), the argument fails:"
    )
    .ok();
    for (name, sites) in pv {
        let word = match g.0.get(name) {
            Some(phrase) => format!("`{name}` ({phrase})"),
            None => format!("`{name}`"),
        };
        writeln!(out, "  = {word}: in {}", sites.join(", ")).ok();
    }
    writeln!(
        out,
        "  (To object that a word shifts: `equivocation O: word in A and B`.)"
    )
    .ok();
}

/// Merge pivots of several lines of support (by word; sites unioned).
fn merge_pivots(into: &mut Vec<(String, Vec<String>)>, more: Vec<(String, Vec<String>)>) {
    for (name, sites) in more {
        match into.iter_mut().find(|(n, _)| *n == name) {
            Some((_, have)) => {
                for s in sites {
                    if !have.contains(&s) {
                        have.push(s);
                    }
                }
            }
            None => into.push((name, sites)),
        }
    }
}

/// Arguments for the claim that are the argument's own lines of support:
/// built from its rules and premises, not from a party's objections.
fn support_args(a: &canon_argue::Assessment) -> Vec<usize> {
    let objection = |u: &String| {
        a.kinds
            .iter()
            .any(|(k, kind)| k == u && *kind == Kind::Objection)
    };
    a.for_claim
        .iter()
        .copied()
        .filter(|&i| !a.arguments[i].uses.iter().any(objection))
        .collect()
}

/// Critical questions still open: the engine's standing exceptions (rules in
/// play, nothing stated answers them, no live argument contests them). They
/// count in the argument's favour until someone answers them.
fn open_questions<'e>(
    a: &canon_argue::Assessment,
    exceptions: &'e [Exception],
) -> Vec<&'e Exception> {
    exceptions
        .iter()
        .filter(|e| a.standing_exceptions.contains(&e.label))
        .collect()
}

/// The open critical questions of a defeasible goal as a checklist: each
/// standing exception, in English, with the exact line that answers it either
/// way. Open questions are presumed answered in the argument's favour, so the
/// current verdict holds only until someone answers them. Then the
/// same-meaning questions: one per pivot word (Walton 2000, rule 5).
#[allow(clippy::too_many_arguments)]
fn write_questions(
    l: &Logic,
    a: &canon_argue::Assessment,
    exceptions: &[Exception],
    glosses: &Glosses,
    pivots: &[(String, Vec<String>)],
    label: &str,
    n: usize,
    out: &mut String,
) {
    use std::fmt::Write;
    let verdict = match a.status {
        Status::In => "accepted",
        Status::Out => "rejected",
        Status::Undec => "undecided",
    };
    let open = open_questions(a, exceptions);
    writeln!(out, "== questions for {label} (line {n}) ==").ok();
    if open.is_empty() {
        writeln!(out, "Verdict: {verdict}. No open questions: every critical question is answered by what the file states.").ok();
        write_same_meaning(pivots, glosses, out);
        writeln!(out).ok();
        return;
    }
    let which = if open.len() == 1 {
        "this question stays".to_string()
    } else {
        format!("these {} questions stay", open.len())
    };
    writeln!(
        out,
        "Verdict: {verdict}, but only while {which} open (open questions count in the argument's favour)."
    )
    .ok();
    writeln!(
        out,
        "For each, decide whether it holds, and paste one of the two lines before the goal:"
    )
    .ok();
    for (k, e) in open.iter().enumerate() {
        let said = if glosses.0.is_empty() {
            l.print_plain(&e.statement)
        } else {
            english(l, &e.statement, glosses)
        };
        let f = l.print_plain(&e.statement);
        let neg = if f.contains(char::is_whitespace) {
            format!("~ ({f})")
        } else {
            format!("~ {f}")
        };
        let q = k + 1;
        writeln!(out, "[ ] Q{q} (rule {}): {said}", e.rule).ok();
        writeln!(out, "      yes, it holds  ->  objection Q{q}: {f}").ok();
        writeln!(out, "      no, it fails   ->  premise A{q}: {neg}").ok();
    }
    write_same_meaning(pivots, glosses, out);
    writeln!(out).ok();
}

/// One question per pivot word: is there one sense in which every statement
/// that uses it is true? (Walton 2000, pp. 264-265: equivocation is each
/// premise being plausible only under a different sense.)
fn write_same_meaning(pivots: &[(String, Vec<String>)], glosses: &Glosses, out: &mut String) {
    use std::fmt::Write;
    if pivots.is_empty() {
        return;
    }
    writeln!(
        out,
        "Same meaning? The argument presumes each word below means the same in every place it is used:"
    )
    .ok();
    for (k, (name, sites)) in pivots.iter().enumerate() {
        let word = match glosses.0.get(name) {
            Some(phrase) => format!("\"{phrase}\" (`{name}`)"),
            None => format!("`{name}`"),
        };
        let places = match sites.as_slice() {
            [a, b] => format!("{a} and {b} are both"),
            [init @ .., last] => format!("{} and {last} are all", init.join(", ")),
            [] => continue,
        };
        writeln!(
            out,
            "[ ] M{}: is there one sense of {word} in which {places} true?",
            k + 1
        )
        .ok();
        // An objection the reader can paste: the word shifts between the
        // first two statements (the claim cannot be renamed).
        let named: Vec<&String> = sites.iter().filter(|s| *s != "the claim").collect();
        if let [a, b, ..] = named.as_slice() {
            writeln!(
                out,
                "      if not  ->  equivocation M{}: {name} in {a} and {b}",
                k + 1
            )
            .ok();
        } else {
            writeln!(
                out,
                "      if not: the claim uses it in another sense; state the claim in the sense the premises support"
            )
            .ok();
        }
    }
}

/// After a defeasible assessment (X17): which line of support each
/// objection takes out, and which objections decide the outcome. An
/// objection is decisive when removing it (and its preferences) changes the
/// claim's status; the counterfactual is assessed by the same engine.
fn report_lines_and_decisiveness(
    l: &mut Logic,
    theory: &Theory,
    claim: &Term,
    a: &canon_argue::Assessment,
    exceptions: &[Exception],
    out: &mut String,
) -> Result<(), String> {
    use std::fmt::Write;
    let kind = |label: &str| a.kinds.iter().find(|(k, _)| k == label).map(|(_, k)| *k);
    let word = |s: Status| match s {
        Status::In => "accepted",
        Status::Out => "rejected",
        Status::Undec => "undecided",
    };
    // Lines of support: each argument for the claim, by the rules it uses.
    // Arguments that rest on an objection are ex falso artifacts (an
    // objection plus its denial prove anything) and are not lines of support.
    let support = support_args(a);
    if support.len() > 1 || support.iter().any(|&i| a.arguments[i].status != Status::In) {
        let lines: Vec<String> = support
            .iter()
            .map(|&i| {
                let arg = &a.arguments[i];
                let rules: Vec<&str> = arg
                    .uses
                    .iter()
                    .filter(|u| kind(u) == Some(Kind::Rule))
                    .map(String::as_str)
                    .collect();
                let by: Vec<String> = a
                    .attacks
                    .iter()
                    // An OUT line is taken out by IN attackers; an
                    // UNDEC line is contested by UNDEC ones.
                    .filter(|(x, y)| {
                        *y == i
                            && a.arguments[*x].status
                                == if arg.status == Status::Out {
                                    Status::In
                                } else {
                                    Status::Undec
                                }
                    })
                    .map(|(x, _)| {
                        let att = &a.arguments[*x];
                        let mut who: Vec<String> = att
                            .uses
                            .iter()
                            .filter(|u| kind(u) == Some(Kind::Objection))
                            .cloned()
                            .collect();
                        if who.is_empty() {
                            who = att
                                .background
                                .iter()
                                .chain(&att.exceptions)
                                .cloned()
                                .collect();
                        }
                        who.join(" + ")
                    })
                    .collect::<std::collections::BTreeSet<String>>()
                    .into_iter()
                    .collect();
                let via = if rules.is_empty() {
                    "premises only".to_string()
                } else {
                    rules.join(", ")
                };
                let fate = match arg.status {
                    Status::In => "stands".to_string(),
                    s if by.is_empty() => word(s).to_string(),
                    Status::Out => format!("taken out by {}", by.join(" and by ")),
                    Status::Undec => format!("contested by {}", by.join(" and by ")),
                };
                format!("via {via}: {fate}")
            })
            .collect();
        writeln!(out, "Lines of support: {}.", lines.join("; ")).ok();
    }
    // Decisiveness: re-assess without each objection.
    let objections: Vec<&str> = theory
        .items
        .iter()
        .filter(|i| i.kind == Kind::Objection)
        .map(|i| i.label.as_str())
        .collect();
    let mut parts = Vec::new();
    let mut decisive = Vec::new();
    for o in objections {
        let mut t = theory.clone();
        t.items.retain(|i| i.label != o);
        t.preferences.retain(|(x, y)| x != o && y != o);
        let b = assess(l, &t, claim, MAX_DOMAIN).map_err(|e| format!("{e:?}"))?;
        parts.push(if b.status == a.status {
            format!("{o}: not decisive (without it, still {})", word(b.status))
        } else {
            decisive.push(o);
            format!("{o}: decisive (without it, {})", word(b.status))
        });
    }
    if !parts.is_empty() {
        writeln!(
            out,
            "Objections, each removed in turn: {}.",
            parts.join("; ")
        )
        .ok();
    }
    // Objections that only matter together (each alone is redundant).
    let mut joint = false;
    if !parts.is_empty() && decisive.is_empty() {
        let mut t = theory.clone();
        t.items.retain(|i| i.kind != Kind::Objection);
        t.preferences.retain(|(x, y)| {
            [x, y].iter().all(|l| {
                theory
                    .items
                    .iter()
                    .any(|i| i.label == **l && i.kind != Kind::Objection)
            })
        });
        let b = assess(l, &t, claim, MAX_DOMAIN).map_err(|e| format!("{e:?}"))?;
        if b.status != a.status {
            joint = true;
            writeln!(
                out,
                "No single objection is decisive, but together they are: without any objection, the claim is {}.",
                word(b.status)
            )
            .ok();
        }
    }
    // One plain sentence to end on.
    let open = match open_questions(a, exceptions).len() {
        0 => String::new(),
        1 => " 1 critical question is still open and counts in its favour (`canon questions` lists it).".to_string(),
        k => format!(" {k} critical questions are still open and count in its favour (`canon questions` lists them)."),
    };
    let alive = support
        .iter()
        .filter(|&&i| a.arguments[i].status == Status::In)
        .count();
    let why = match a.status {
        Status::In => format!(
            "accepted: {alive} line{} of support stand{}.{open}",
            if alive == 1 { "" } else { "s" },
            if alive == 1 { "s" } else { "" }
        ),
        Status::Out if support.is_empty() => "rejected: nothing stated supports it.".to_string(),
        Status::Out if !decisive.is_empty() => {
            format!("rejected because of {}.", decisive.join(", "))
        }
        Status::Out if joint => "rejected because of the objections taken together.".to_string(),
        Status::Out => "rejected: every line of support is taken out.".to_string(),
        Status::Undec => format!(
            "undecided: objections and replies stand off, and no preference settles them (`prefer A over B` would).{open}"
        ),
    };
    writeln!(out, "Bottom line: {why}").ok();
    Ok(())
}

/// Automatic alternative readings (X10): replace one premise at a time by a
/// standard variant (`canon_audit::readings`) and report each variant that
/// changes a certified verdict. A flip to "follows" counts only if the
/// variant premises have a certified model, so it is never vacuous.
/// Converse readings are not tried on proved claims: there they break
/// almost every proof that uses the conditional (23 of 27 proved corpus
/// claims, X10), which says only that the premise is needed.
fn auto_readings(
    l: &mut Logic,
    selected: &[Premise],
    goal: &Term,
    v: Verdict,
    g: &Glosses,
    out: &mut String,
) -> Result<(), String> {
    use std::fmt::Write;
    let err = |e: canon_audit::AuditError| format!("{e:?}");
    if v == Verdict::Undecided {
        return Ok(());
    }
    let stated: Vec<Term> = selected.iter().map(|p| p.statement.clone()).collect();
    let mut flips = Vec::new();
    for (i, p) in selected.iter().enumerate() {
        for var in variants(l, &p.statement).map_err(err)? {
            if v == Verdict::Proved && var.kind == "converse" {
                continue;
            }
            let mut alt = stated.clone();
            alt[i] = var.term.clone();
            let flipped = if v == Verdict::Proved {
                l.prove(&alt, goal).map_err(|e| format!("{e:?}"))?.is_none()
                    && matches!(
                        countermodel(l, &alt, goal, MAX_DOMAIN).map_err(err)?,
                        Outcome::Model(_)
                    )
            } else {
                l.prove(&alt, goal).map_err(|e| format!("{e:?}"))?.is_some()
                    && matches!(
                        consistency(l, &alt, MAX_DOMAIN).map_err(err)?,
                        Outcome::Model(_)
                    )
            };
            if flipped {
                flips.push(format!(
                    "  ~ {}: {}\n      {}{}",
                    p.label,
                    var.description,
                    l.print_plain(&var.term),
                    say(l, g, &var.term)
                ));
            }
        }
    }
    if !flips.is_empty() {
        writeln!(
            out,
            "AUTO-READINGS: under these alternative readings of one premise the claim {} (certified):\n{}",
            if v == Verdict::Proved {
                "does not follow"
            } else {
                "follows, and the premises stay consistent"
            },
            flips.join("\n")
        )
        .ok();
    }
    Ok(())
}

#[cfg(test)]
fn check(src: &str, out: &mut String) -> Result<bool, String> {
    check_mode(src, out, false)
}

/// `questions`: for defeasible goals, print the verdict and the checklist of
/// open critical questions (with the line that answers each) instead of the
/// full report. Deductive goals are reported as usual.
#[cfg(test)]
fn check_mode(src: &str, out: &mut String, questions: bool) -> Result<bool, String> {
    check_with(src, out, questions, false)
}

/// `full`: print the whole argument tree of defeasible goals, not only the
/// verdict, lines of support, decisive objections and bottom line.
fn check_with(src: &str, out: &mut String, questions: bool, full: bool) -> Result<bool, String> {
    use std::fmt::Write;
    let mut l = Logic::new_classical().map_err(|e| format!("{e:?}"))?;
    let mut frees: Vec<(String, Type)> = Vec::new();
    let mut premises: Vec<Declared> = Vec::new();
    let mut glosses = Glosses::default();
    let mut kinds: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut checklist = String::new();
    let mut all_ok = true;
    // Defeasible material (ADR 0015): never seen by deductive goals.
    let mut defeasible: Vec<Item> = Vec::new();
    let mut exceptions: Vec<Exception> = Vec::new();
    let mut preferences: Vec<(String, String)> = Vec::new();
    // Equivocations: (statement label, word, the word's other sense).
    let mut shifts: Vec<(String, Term, Term)> = Vec::new();
    // Goals see only what is declared before them; remember the last goal
    // and later declarations, which no goal ever considers (X15).
    let mut last_goal = 0;
    let mut declared_at: Vec<(usize, String)> = Vec::new();
    // Translation checks (X18): items some proof or argument uses, whether
    // any goal produced one, and rules already reported as never applying.
    let mut used: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut any_support = false;
    let mut dead_rules: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for (n, stmt) in statements(src)? {
        match &stmt {
            Stmt::Goal { .. } | Stmt::Assess { .. } => last_goal = n,
            Stmt::Premise { label, .. } | Stmt::Defeasible { label, .. } => {
                declared_at.push((n, label.clone()))
            }
            Stmt::Unless { rule, .. } => declared_at.push((n, format!("unless {rule}"))),
            Stmt::Equivocation { label, .. } => declared_at.push((n, label.clone())),
            _ => {}
        }
        let parse = |l: &Logic, frees: &[(String, Type)], body: &str| -> Result<Term, String> {
            l.parse_with(body, frees)
                .map_err(|e| format!("line {n}: {e:?}"))
        };
        match stmt {
            Stmt::Var(names, ty) => {
                let ty =
                    parse_type_with(&ty, &l.thy, &l.nota).map_err(|e| format!("line {n}: {e}"))?;
                for name in names {
                    if frees.iter().any(|(f, _)| *f == name) {
                        return Err(format!("line {n}: `{name}` is already declared"));
                    }
                    frees.push((name, ty.clone()));
                }
            }
            Stmt::Kind(k) => {
                if !kinds.insert(k.clone()) {
                    return Err(format!("line {n}: kind `{k}` is already declared"));
                }
                // In core notation, `person` then means the type `'person`.
                l.nota.types.push((k.clone(), Type::var(&k)));
            }
            Stmt::Word {
                name,
                ty,
                kind,
                gloss,
            } => {
                if let Some(k) = &kind
                    && !kinds.contains(k)
                {
                    return Err(format!(
                        "line {n}: unknown kind `{k}`; declare it first with `kind {k}`"
                    ));
                }
                if frees.iter().any(|(f, _)| *f == name) {
                    return Err(format!("line {n}: `{name}` is already declared"));
                }
                let ty =
                    parse_type_with(&ty, &l.thy, &l.nota).map_err(|e| format!("line {n}: {e}"))?;
                frees.push((name.clone(), ty));
                glosses.0.insert(name, gloss);
            }
            Stmt::Gloss(sym, phrase) => {
                if !frees.iter().any(|(f, _)| *f == sym) && l.user_definition(&sym).is_none() {
                    return Err(format!(
                        "line {n}: `gloss {sym}`: declare `{sym}` with `var` or `def` first"
                    ));
                }
                if glosses.0.insert(sym.clone(), phrase).is_some() {
                    return Err(format!("line {n}: `{sym}` already has a gloss"));
                }
            }
            Stmt::Def(name, body) => {
                let rhs = parse(&l, &frees, &body)?;
                l.define(&name, &rhs).map_err(|e| {
                    format!("line {n}: definition `{name}`: {e:?} (the body must be closed)")
                })?;
            }
            Stmt::Premise {
                label,
                reading,
                body,
                background,
            } => {
                if premises.iter().any(|p| {
                    p.label == label
                        && (p.reading.is_none() || reading.is_none() || p.reading == reading)
                }) {
                    return Err(format!(
                        "line {n}: premise `{label}` is already declared for this reading"
                    ));
                }
                let t = parse_body(&l, &frees, &glosses, &body, n, !questions, out)?;
                if !t.ty().is_bool() {
                    return Err(format!(
                        "line {n}: premise `{label}` is not a statement (type bool)"
                    ));
                }
                premises.push(Declared {
                    label,
                    reading,
                    statement: t,
                    background,
                });
            }
            Stmt::Goal {
                refute,
                question,
                label,
                reading,
                from,
                body,
            } => {
                let goal = parse_body(&l, &frees, &glosses, &body, n, false, out)?;
                if !goal.ty().is_bool() {
                    return Err(format!(
                        "line {n}: `{label}` is not a statement (type bool)"
                    ));
                }
                // The readings this goal is checked under.
                let mut readings: Vec<Option<String>> = Vec::new();
                match &reading {
                    Some(r) => {
                        if !premises.iter().any(|p| p.reading.as_ref() == Some(r)) {
                            return Err(format!("line {n}: no premise belongs to reading `{r}`"));
                        }
                        readings.push(Some(r.clone()));
                    }
                    None => {
                        for p in &premises {
                            if p.reading.is_some() && !readings.contains(&p.reading) {
                                readings.push(p.reading.clone());
                            }
                        }
                        if readings.is_empty() {
                            readings.push(None);
                        }
                    }
                }
                let mut verdicts = Vec::new();
                for r in &readings {
                    let in_reading: Vec<&Declared> = premises
                        .iter()
                        .filter(|p| p.reading.is_none() || p.reading == *r)
                        .collect();
                    let selected: Vec<Premise> = match &from {
                        None => in_reading.iter().map(|p| premise_of(p)).collect(),
                        Some(names) => names
                            .iter()
                            .map(|name| {
                                in_reading
                                    .iter()
                                    .find(|p| p.label == *name)
                                    .map(|p| premise_of(p))
                                    .ok_or_else(|| {
                                        format!("line {n}: no premise `{name}` in this reading before this line")
                                    })
                            })
                            .collect::<Result<_, _>>()?,
                    };
                    let scope = match &from {
                        None => String::new(),
                        Some(names) => format!(" from {}", names.join(", ")),
                    };
                    let under = match r {
                        Some(r) => format!(" [reading {r}]"),
                        None => String::new(),
                    };
                    writeln!(
                        out,
                        "== {} {label}{under}{scope} (line {n}) ==",
                        if question {
                            "question"
                        } else if refute {
                            "refute"
                        } else {
                            "claim"
                        }
                    )
                    .ok();
                    if !glosses.0.is_empty() {
                        writeln!(out, "In English: {}", english(&l, &goal, &glosses)).ok();
                    }
                    let (v, rests_on) = run_goal(&mut l, &selected, &goal, &glosses, out)
                        .map_err(|e| format!("line {n}: {e}"))?;
                    if v == Verdict::Proved {
                        any_support = true;
                        used.extend(rests_on.iter().map(|u| bare_label(u).to_string()));
                        let sites: Vec<(String, Term)> = selected
                            .iter()
                            .filter(|p| rests_on.contains(&p.label))
                            .map(|p| (p.label.clone(), p.statement.clone()))
                            .collect();
                        let pv =
                            pivots(&mut l, &sites, &goal).map_err(|e| format!("line {n}: {e}"))?;
                        write_pivots(&pv, &glosses, out);
                    } else {
                        let stated: Vec<&Term> = selected.iter().map(|p| &p.statement).collect();
                        new_words(&goal, &stated, &glosses, out);
                    }
                    auto_readings(&mut l, &selected, &goal, v, &glosses, out)
                        .map_err(|e| format!("line {n}: {e}"))?;
                    let expected = if refute {
                        Verdict::Refuted
                    } else {
                        Verdict::Proved
                    };
                    if !question && v != expected {
                        all_ok = false;
                        writeln!(
                            out,
                            "UNEXPECTED: marked `{}`, but it {}.",
                            if refute { "refute" } else { "claim" },
                            v.describe()
                        )
                        .ok();
                    }
                    writeln!(out).ok();
                    verdicts.push((r.clone().unwrap_or_default(), v));
                }
                if verdicts.iter().any(|(_, v)| *v != verdicts[0].1) {
                    let summary: Vec<String> = verdicts
                        .iter()
                        .map(|(r, v)| format!("reading {r}: {}", v.describe()))
                        .collect();
                    writeln!(
                        out,
                        "INTERPRETATION-SENSITIVE: `{label}` {}.\n",
                        summary.join("; ")
                    )
                    .ok();
                }
            }
            Stmt::Defeasible {
                kind,
                label,
                body,
                against,
            } => {
                if defeasible.iter().any(|d| d.label == label)
                    || premises.iter().any(|p| p.label == label)
                {
                    return Err(format!("line {n}: `{label}` is already declared"));
                }
                let statement = parse_body(&l, &frees, &glosses, &body, n, !questions, out)?;
                if !statement.ty().is_bool() {
                    return Err(format!(
                        "line {n}: `{label}` is not a statement (type bool)"
                    ));
                }
                // `objection L against R: E` = `objection L: E` + `unless R: E`.
                if let Some(rule) = against {
                    if !defeasible
                        .iter()
                        .any(|d| d.label == rule && matches!(d.kind, Kind::Rule))
                    {
                        return Err(format!(
                            "line {n}: `objection {label} against {rule}`: no rule `{rule}` declared before this line"
                        ));
                    }
                    let k = exceptions.iter().filter(|e| e.rule == rule).count() + 1;
                    exceptions.push(Exception {
                        label: format!("{rule}#{k}"),
                        rule,
                        statement: statement.clone(),
                    });
                }
                defeasible.push(Item {
                    label,
                    kind,
                    statement,
                });
            }
            Stmt::Equivocation {
                label,
                word,
                first,
                second,
            } => {
                let taken = |name: &str, frees: &[(String, Type)]| {
                    frees.iter().any(|(f, _)| f == name)
                        || premises.iter().any(|p| p.label == name)
                        || defeasible.iter().any(|d| d.label == name)
                };
                if taken(&label, &[]) {
                    return Err(format!("line {n}: `{label}` is already declared"));
                }
                let Some((_, ty)) = frees.iter().find(|(f, _)| *f == word).cloned() else {
                    return Err(format!(
                        "line {n}: `equivocation`: `{word}` is not a declared word"
                    ));
                };
                let var = Term::free(&word, ty.clone()).map_err(|e| format!("line {n}: {e:?}"))?;
                for site in [&first, &second] {
                    let stmt = premises
                        .iter()
                        .find(|p| p.label == *site)
                        .map(|p| &p.statement)
                        .or_else(|| {
                            defeasible
                                .iter()
                                .find(|d| d.label == *site)
                                .map(|d| &d.statement)
                        })
                        .ok_or_else(|| {
                            format!("line {n}: `equivocation`: no statement `{site}` declared before this line")
                        })?;
                    if !stmt.has_free(&var_name(&var), &ty) {
                        return Err(format!(
                            "line {n}: `equivocation`: `{word}` does not occur in `{site}`"
                        ));
                    }
                }
                let link = format!("Same({word})");
                if defeasible.iter().any(|d| d.label == link) {
                    return Err(format!(
                        "line {n}: `{word}` already has an equivocation objection; v1 allows one per word"
                    ));
                }
                let fresh_name = format!("{word}_in_{second}");
                let shift_name = format!("shift_{word}");
                for name in [&fresh_name, &shift_name] {
                    if taken(name, &frees) {
                        return Err(format!("line {n}: `{name}` is already declared"));
                    }
                }
                let err = |e: canon_kernel::KernelError| format!("line {n}: {e:?}");
                let fresh = Term::free(&fresh_name, ty.clone()).map_err(err)?;
                let shift = Term::free(&shift_name, Type::bool()).map_err(err)?;
                frees.push((fresh_name.clone(), ty.clone()));
                frees.push((shift_name.clone(), Type::bool()));
                let said = glosses.0.get(&word).cloned();
                if let Some(phrase) = &said {
                    glosses.0.insert(
                        fresh_name.clone(),
                        format!("{phrase} in the sense of {second}"),
                    );
                }
                let shown = said.unwrap_or_else(|| word.clone());
                glosses.0.insert(
                    shift_name.clone(),
                    format!("\"{shown}\" means one thing in {first} and another in {second}"),
                );
                defeasible.push(Item {
                    label: link.clone(),
                    kind: Kind::Rule,
                    statement: same_meaning(&fresh, &var).map_err(err)?,
                });
                exceptions.push(Exception {
                    label: format!("{link}#1"),
                    rule: link,
                    statement: shift.clone(),
                });
                defeasible.push(Item {
                    label,
                    kind: Kind::Objection,
                    statement: shift,
                });
                shifts.push((second, var, fresh));
            }
            Stmt::Prefer { stronger, weaker } => {
                for label in [&stronger, &weaker] {
                    if !premises.iter().any(|p| p.label == *label && !p.background)
                        && !defeasible.iter().any(|d| d.label == *label)
                    {
                        return Err(format!(
                            "line {n}: `prefer`: no attackable premise, rule or objection `{label}` declared before this line"
                        ));
                    }
                }
                preferences.push((stronger, weaker));
            }
            Stmt::Unless { rule, body } => {
                if !defeasible
                    .iter()
                    .any(|d| d.label == rule && matches!(d.kind, Kind::Rule))
                {
                    return Err(format!(
                        "line {n}: `unless {rule}`: no rule `{rule}` declared before this line"
                    ));
                }
                let statement = parse_body(&l, &frees, &glosses, &body, n, !questions, out)?;
                if !statement.ty().is_bool() {
                    return Err(format!(
                        "line {n}: the exception is not a statement (type bool)"
                    ));
                }
                let k = exceptions.iter().filter(|e| e.rule == rule).count() + 1;
                exceptions.push(Exception {
                    label: format!("{rule}#{k}"),
                    rule,
                    statement,
                });
            }
            Stmt::Assess {
                defend,
                label,
                body,
            } => {
                if premises.iter().any(|p| p.reading.is_some()) {
                    return Err(format!(
                        "line {n}: `{label}`: defeasible goals do not support readings yet (ADR 0015 v1)"
                    ));
                }
                let claim = parse_body(&l, &frees, &glosses, &body, n, false, out)?;
                writeln!(
                    out,
                    "== {} {label} (line {n}) ==",
                    if defend { "defend" } else { "assess" }
                )
                .ok();
                if !glosses.0.is_empty() {
                    writeln!(out, "In English: {}", english(&l, &claim, &glosses)).ok();
                }
                // Equivocations: the word takes its other sense in the
                // statement the objection names.
                let sense = |label: &str, t: &Term| -> Result<Term, String> {
                    let mut t = t.clone();
                    for (site, var, fresh) in &shifts {
                        if site == label {
                            t = rename(&l, &t, var, fresh)
                                .map_err(|e| format!("line {n}: {e:?}"))?;
                        }
                    }
                    Ok(t)
                };
                let theory = Theory {
                    background: premises
                        .iter()
                        .filter(|p| p.background)
                        .map(|p| Ok((p.label.clone(), sense(&p.label, &p.statement)?)))
                        .collect::<Result<_, String>>()?,
                    items: premises
                        .iter()
                        .filter(|p| !p.background)
                        .map(|p| {
                            Ok(Item {
                                label: p.label.clone(),
                                kind: Kind::Premise,
                                statement: sense(&p.label, &p.statement)?,
                            })
                        })
                        .chain(defeasible.iter().map(|d| {
                            Ok(Item {
                                label: d.label.clone(),
                                kind: d.kind,
                                statement: sense(&d.label, &d.statement)?,
                            })
                        }))
                        .collect::<Result<_, String>>()?,
                    exceptions: exceptions.clone(),
                    preferences: preferences.clone(),
                };
                let a = assess(&mut l, &theory, &claim, MAX_DOMAIN)
                    .map_err(|e| format!("line {n}: {e:?}"))?;
                let report = explain(&l, &a);
                if full {
                    writeln!(out, "{report}").ok();
                } else {
                    // The verdict and the exception summaries; the argument
                    // tree only with `--full`.
                    for line in report.lines() {
                        if !line.starts_with(char::is_whitespace)
                            && !line.starts_with("Argument ")
                            && !line.is_empty()
                        {
                            writeln!(out, "{line}").ok();
                        }
                    }
                }
                // Every exception the report names (standing, answered or
                // defeating), in English.
                if !glosses.0.is_empty() {
                    for e in &exceptions {
                        if report.contains(&e.label) {
                            writeln!(
                                out,
                                "  {} (exception to rule {}): {}",
                                e.label,
                                e.rule,
                                english(&l, &e.statement, &glosses)
                            )
                            .ok();
                        }
                    }
                }
                report_lines_and_decisiveness(&mut l, &theory, &claim, &a, &exceptions, out)
                    .map_err(|e| format!("line {n}: {e}"))?;
                for (_, by) in &a.answered_exceptions {
                    used.extend(by.iter().cloned());
                }
                // Same-meaning presumptions of every line of support still
                // in play.
                let mut pv = Vec::new();
                for i in support_args(&a) {
                    let arg = &a.arguments[i];
                    if arg.status == Status::Out {
                        continue;
                    }
                    let mut sites: Vec<(String, Term)> = theory
                        .items
                        .iter()
                        .filter(|it| arg.uses.contains(&it.label))
                        .map(|it| (it.label.clone(), it.statement.clone()))
                        .chain(
                            theory
                                .background
                                .iter()
                                .filter(|(b, _)| arg.background.contains(b))
                                .cloned(),
                        )
                        .collect();
                    // In declaration order, as the file reads.
                    sites
                        .sort_by_key(|(label, _)| declared_at.iter().position(|(_, d)| d == label));
                    merge_pivots(
                        &mut pv,
                        pivots(&mut l, &sites, &claim).map_err(|e| format!("line {n}: {e}"))?,
                    );
                }
                write_pivots(&pv, &glosses, out);
                for arg in &a.arguments {
                    any_support = true;
                    used.extend(arg.uses.iter().cloned());
                    used.extend(arg.background.iter().cloned());
                }
                if a.status != Status::In {
                    let stated: Vec<&Term> = premises
                        .iter()
                        .map(|p| &p.statement)
                        .chain(defeasible.iter().map(|d| &d.statement))
                        .collect();
                    new_words(&claim, &stated, &glosses, out);
                }
                dead_rule_check(&mut l, &theory, &glosses, &mut dead_rules, out)
                    .map_err(|e| format!("line {n}: {e}"))?;
                if defend && a.status != Status::In {
                    all_ok = false;
                    writeln!(
                        out,
                        "UNEXPECTED: marked `defend`, but the claim is not accepted."
                    )
                    .ok();
                }
                if questions {
                    write_questions(
                        &l,
                        &a,
                        &exceptions,
                        &glosses,
                        &pv,
                        &label,
                        n,
                        &mut checklist,
                    );
                }
                writeln!(out).ok();
            }
        }
    }
    if questions {
        // Keep deductive reports; replace each defeasible report by its checklist.
        let mut kept = String::new();
        let mut skip = false;
        for line in out.lines() {
            if line.starts_with("== ") {
                skip = line.starts_with("== defend ") || line.starts_with("== assess ");
            }
            if !skip {
                kept.push_str(line);
                kept.push('\n');
            }
        }
        *out = kept + &checklist;
    }
    let unused: Vec<String> = declared_at
        .iter()
        .filter(|(n, _)| last_goal > 0 && *n > last_goal)
        .map(|(n, label)| format!("{label} (line {n})"))
        .collect();
    if !unused.is_empty() {
        writeln!(
            out,
            "WARNING: declared after every goal, so no goal considered them: {}. Goals see only earlier lines.",
            unused.join(", ")
        )
        .ok();
    }
    let mut idle: Vec<&str> = Vec::new();
    for (n, label) in &declared_at {
        if *n < last_goal
            && !label.starts_with("unless ")
            && !used.contains(label)
            && !idle.contains(&label.as_str())
        {
            idle.push(label);
        }
    }
    if any_support && !idle.is_empty() {
        writeln!(
            out,
            "NOTE: no proof or argument in this file uses: {}. Each either plays no part in these goals or was translated so that it cannot connect.",
            idle.join(", ")
        )
        .ok();
    }
    Ok(all_ok)
}

/// The name of a free variable.
fn var_name(v: &Term) -> canon_kernel::Name {
    match v.view() {
        canon_kernel::View::Free(n, _) => n.clone(),
        _ => unreachable!("var_name: not a variable"),
    }
}

/// `t` with the free variable `var` replaced by `by` (kernel instantiation
/// of an assumed `t`; the result's conclusion is the renamed term).
fn rename(l: &Logic, t: &Term, var: &Term, by: &Term) -> Result<Term, canon_kernel::KernelError> {
    let assumed = l.thy.assume(t)?;
    Ok(l.thy
        .inst(&[(var.clone(), by.clone())], &assumed)?
        .concl()
        .clone())
}

/// `! x1 .. xk. a x1 .. xk = b x1 .. xk` for two symbols of one type (`a = b`
/// when the type takes no arguments): the two senses of a word coincide.
fn same_meaning(a: &Term, b: &Term) -> Result<Term, canon_kernel::KernelError> {
    let mut args = Vec::new();
    let mut ty = a.ty().clone();
    while let Some((dom, cod)) = ty.dest_fun().map(|(d, c)| (d.clone(), c.clone())) {
        args.push(Term::free(&format!("x{}", args.len() + 1), dom)?);
        ty = cod;
    }
    let (mut lhs, mut rhs) = (a.clone(), b.clone());
    for x in &args {
        lhs = Term::comb(&lhs, x)?;
        rhs = Term::comb(&rhs, x)?;
    }
    let mut body = Term::mk_eq(&lhs, &rhs)?;
    for x in args.iter().rev() {
        let lam = Term::abs(x, &body)?;
        let all = Term::constant(
            "forall",
            Type::fun(Type::fun(x.ty().clone(), Type::bool())?, Type::bool())?,
        )?;
        body = Term::comb(&all, &lam)?;
    }
    Ok(body)
}

/// A report label without its reading or background marker.
fn bare_label(label: &str) -> &str {
    label.split(['[', ' ']).next().unwrap_or(label)
}

/// Translation check: words in a claim that no stated premise mentions. A
/// claim about something nothing stated talks about cannot be supported.
fn new_words(claim: &Term, stated: &[&Term], g: &Glosses, out: &mut String) {
    use std::fmt::Write;
    let mut mine = std::collections::BTreeSet::new();
    claim.free_vars(&mut mine);
    let mut theirs = std::collections::BTreeSet::new();
    for t in stated {
        t.free_vars(&mut theirs);
    }
    let fresh: Vec<String> = mine
        .iter()
        .filter(|(n, _)| !theirs.iter().any(|(m, _)| m == n))
        .map(|(n, _)| match g.0.get(&**n) {
            Some(phrase) => format!("`{n}` ({phrase})"),
            None => format!("`{n}`"),
        })
        .collect();
    if !fresh.is_empty() {
        writeln!(
            out,
            "TRANSLATION: the claim mentions {}, which no premise mentions, so nothing stated can support it.",
            fresh.join(", ")
        )
        .ok();
    }
}

/// `(variables, condition)` of a rule `! x1 .. xk. condition ==> conclusion`.
fn rule_condition(t: &Term) -> Option<(Vec<Term>, Term)> {
    let mut vars = Vec::new();
    let mut body = t.clone();
    loop {
        if let Some((k, lam)) = body.dest_comb()
            && matches!(k.view(), canon_kernel::View::Const(c, _) if &**c == "forall")
            && let Some(Ok((v, open))) = lam.dest_abs(&format!("rule·{}", vars.len()))
        {
            vars.push(v);
            body = open;
            continue;
        }
        break;
    }
    let (f, _) = body.dest_comb()?;
    let (imp, cond) = f.dest_comb()?;
    matches!(imp.view(), canon_kernel::View::Const(c, _) if &**c == "imp")
        .then(|| (vars, cond.clone()))
}

/// Split a conjunction into its conjuncts.
fn conjuncts(t: &Term, out: &mut Vec<Term>) {
    if let Some((f, b)) = t.dest_comb()
        && let Some((k, a)) = f.dest_comb()
        && matches!(k.view(), canon_kernel::View::Const(c, _) if &**c == "and")
    {
        conjuncts(a, out);
        conjuncts(b, out);
    } else {
        out.push(t.clone());
    }
}

/// Translation check (X18 R20): a rule whose condition nothing stated can
/// establish never applies, so it supports nothing. "Stated" is every
/// premise, background fact and rule, plus at most one objection (a
/// consistent set). Reported only with a kernel-certified model of all that
/// in which the condition fails, so prover incompleteness never raises it.
fn dead_rule_check(
    l: &mut Logic,
    th: &Theory,
    g: &Glosses,
    reported: &mut std::collections::BTreeSet<String>,
    out: &mut String,
) -> Result<(), String> {
    use std::fmt::Write;
    let err = |e: canon_logic::LogicError| format!("{e:?}");
    let base: Vec<Term> = th
        .background
        .iter()
        .map(|(_, t)| t.clone())
        .chain(
            th.items
                .iter()
                .filter(|i| i.kind != Kind::Objection)
                .map(|i| i.statement.clone()),
        )
        .collect();
    for rule in th.items.iter().filter(|i| i.kind == Kind::Rule) {
        if reported.contains(&rule.label) {
            continue;
        }
        let Some((vars, cond)) = rule_condition(&rule.statement) else {
            continue;
        };
        // Some instance of the condition holds: `? x1 .. xk. condition`.
        let mut target = cond.clone();
        for v in vars.iter().rev() {
            let canon_kernel::View::Free(_, ty) = v.view() else {
                continue;
            };
            let lam = Term::abs(v, &target).map_err(|e| format!("{e:?}"))?;
            let ex = Term::constant(
                "exists",
                Type::fun(
                    Type::fun(ty.clone(), Type::bool()).map_err(|e| format!("{e:?}"))?,
                    Type::bool(),
                )
                .map_err(|e| format!("{e:?}"))?,
            )
            .map_err(|e| format!("{e:?}"))?;
            target = Term::comb(&ex, &lam).map_err(|e| format!("{e:?}"))?;
        }
        if l.prove(&base, &target).map_err(err)?.is_some() {
            continue;
        }
        let mut via_objection = false;
        for o in th.items.iter().filter(|i| i.kind == Kind::Objection) {
            let mut with = base.clone();
            with.push(o.statement.clone());
            let falsum = l.konst("F").map_err(err)?;
            if l.prove(&with, &target).map_err(err)?.is_some()
                && l.prove(&with, &falsum).map_err(err)?.is_none()
            {
                via_objection = true;
                break;
            }
        }
        if via_objection {
            continue;
        }
        let Outcome::Model(_) =
            countermodel(l, &base, &target, MAX_DOMAIN).map_err(|e| format!("{e:?}"))?
        else {
            continue;
        };
        reported.insert(rule.label.clone());
        writeln!(
            out,
            "TRANSLATION: rule {} can never apply: nothing stated establishes its condition (certified: everything stated holds in a model where it fails).",
            rule.label
        )
        .ok();
        if vars.is_empty() {
            let mut parts = Vec::new();
            conjuncts(&cond, &mut parts);
            writeln!(out, "  Missing (state it, or argue for it with a rule):").ok();
            for c in parts {
                if l.prove(&base, &c).map_err(err)?.is_none() {
                    writeln!(out, "  - {}{}", l.print_plain(&c), say(l, g, &c)).ok();
                }
            }
        } else {
            writeln!(
                out,
                "  Missing: {}{}",
                l.print_plain(&target),
                say(l, g, &target)
            )
            .ok();
        }
    }
    Ok(())
}

/// The audit's view of a declared premise: reading-specific labels say so.
fn premise_of(p: &Declared) -> Premise {
    let label = match &p.reading {
        Some(r) => format!("{}[{r}]", p.label),
        None => p.label.clone(),
    };
    Premise {
        label: if p.background {
            format!("{label} (background)")
        } else {
            label
        },
        statement: p.statement.clone(),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let full = args.iter().any(|a| a == "--full");
    let rest: Vec<&String> = args.iter().skip(1).filter(|a| *a != "--full").collect();
    let (Some(cmd @ ("check" | "questions")), Some(path)) = (
        rest.first().map(|s| s.as_str()),
        rest.get(1).map(|s| s.as_str()),
    ) else {
        eprintln!(
            "usage: canon check [--full] <file.cn>\n       canon questions <file.cn>   (open critical questions as a checklist)"
        );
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
    match check_with(&src, &mut out, cmd == "questions", full) {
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
        assert!(
            matches!(&s[1].1, Stmt::Premise { label, reading: None, body, background: false } if label == "P" && body == "f a ==> g b")
        );
        let r = statements("premise L [A]: x\nclaim C [B] from L: y\n").unwrap();
        assert!(matches!(&r[0].1, Stmt::Premise { reading: Some(a), .. } if a == "A"));
        assert!(
            matches!(&r[1].1, Stmt::Goal { reading: Some(b), from: Some(f), .. } if b == "B" && f == &["L"])
        );
        assert!(statements("premise L [two words]: x").is_err());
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

    const POW: &str = "var detainee lawful pow : 'p -> bool\nvar dana : 'p\n\
        gloss detainee: is a detainee\ngloss lawful: is a lawful combatant\n\
        gloss pow: deserves POW status\ngloss dana: Dana\n";

    /// English premises are read with the glosses, and the claim's outcome
    /// and the suggested assumption come back in English.
    #[test]
    fn english_premises_and_claims_are_checked() {
        let src = format!(
            "{POW}premise NotLawful: \"No detainee is a lawful combatant.\"\n\
             premise Dana: \"Dana is a detainee.\"\n\
             refute NoPOW: \"Dana does not deserve POW status.\"\n"
        );
        let mut out = String::new();
        assert!(check(&src, &mut out).unwrap(), "{out}");
        assert!(
            out.contains("is read as: ! x. detainee x ==> ~ lawful x"),
            "{out}"
        );
        assert!(
            out.contains("Everything that deserves POW status is a lawful combatant."),
            "{out}"
        );
    }

    /// A claim that does not follow shows the step the argument takes;
    /// granting it as `background` proves the claim, and the report marks it.
    #[test]
    fn background_premises_are_granted_and_marked() {
        let base = "var a b c : bool\npremise A: a\npremise B: b\n";
        let mut out = String::new();
        assert!(
            check(&format!("{base}refute C: c\n"), &mut out).unwrap(),
            "{out}"
        );
        assert!(out.contains("The step the argument takes"), "{out}");
        assert!(out.contains("  * a /\\ b ==> c"), "{out}");
        let mut out = String::new();
        let src = format!("{base}background Step: a /\\ b ==> c\nclaim C: c\n");
        assert!(check(&src, &mut out).unwrap(), "{out}");
        assert!(out.contains("Rests on: A, B, Step (background)."), "{out}");
    }

    const TWEETY: &str = "var bird flies penguin : 'p -> bool\nvar tweety : 'p\n\
        premise Bird: bird tweety\nrule Birds: ! x : 'p. bird x ==> flies x\n\
        unless Birds: penguin tweety\n";

    /// A defeasible rule supports a defended claim, an exception that holds
    /// defeats it, and deductive goals never use the rule.
    #[test]
    fn defeasible_rules_exceptions_and_deductive_isolation() {
        let mut out = String::new();
        let src = format!("{TWEETY}defend Flies: flies tweety\nrefute Strictly: flies tweety\n");
        assert!(check(&src, &mut out).unwrap(), "{out}");
        assert!(out.contains("Accepted (grounded semantics"), "{out}");
        let mut out = String::new();
        let src = format!("{TWEETY}premise Penguin: penguin tweety\nassess Flies: flies tweety\n");
        assert!(check(&src, &mut out).unwrap(), "{out}");
        assert!(out.contains("Rejected (grounded semantics"), "{out}");
        let mut out = String::new();
        let src = format!("{TWEETY}premise Penguin: penguin tweety\ndefend Flies: flies tweety\n");
        assert!(!check(&src, &mut out).unwrap(), "{out}");
        assert!(out.contains("UNEXPECTED: marked `defend`"), "{out}");
    }

    /// Material declared after the last goal is never considered; say so.
    #[test]
    fn declarations_after_every_goal_are_reported() {
        let mut out = String::new();
        let src = format!("{TWEETY}defend Flies: flies tweety\nobjection Late: penguin tweety\n");
        assert!(check(&src, &mut out).unwrap(), "{out}");
        assert!(out.contains("WARNING: declared after every goal"), "{out}");
        assert!(out.contains("Late (line 7)"), "{out}");
    }

    /// An undercutting objection defeats its rule, and is itself defeated
    /// (reinstating the rule) when a reply refutes it.
    #[test]
    fn undercutting_objections_and_replies() {
        let base = "var tested : bool\nvar works approved : bool\npremise Tested: tested\n\
            rule Approve: tested ==> approved\nobjection Fake against Approve: ~ works\n";
        let mut out = String::new();
        assert!(
            check(&format!("{base}assess A: approved\n"), &mut out).unwrap(),
            "{out}"
        );
        assert!(out.contains("Rejected"), "{out}");
        let mut out = String::new();
        let src = format!("{base}background Works: works\ndefend A: approved\n");
        assert!(check(&src, &mut out).unwrap(), "{out}");
        assert!(out.contains("Accepted"), "{out}");
        let err = check(
            "var a : bool\nobjection O against Nope: a\n",
            &mut String::new(),
        )
        .unwrap_err();
        assert!(err.contains("no rule `Nope`"), "{err}");
    }

    /// A premise and an objection denying it stand off until a preference
    /// decides between them (ABA+).
    #[test]
    fn preferences_resolve_premise_objections() {
        let base = "var p q : bool\npremise P: p\nrule R: p ==> q\nobjection O: ~ p\n";
        for (pref, status) in [
            ("", "Undecided"),
            ("prefer P over O\n", "Accepted"),
            ("prefer O over P\n", "Rejected"),
        ] {
            let mut out = String::new();
            assert!(
                check(&format!("{base}{pref}assess Q: q\n"), &mut out).unwrap(),
                "{out}"
            );
            assert!(out.contains(status), "{pref:?}: {out}");
        }
        let err = check(&format!("{base}prefer P over Nope\n"), &mut String::new()).unwrap_err();
        assert!(err.contains("`Nope`"), "{err}");
    }

    /// Each line of support is reported with what took it out, and each
    /// objection with whether it alone decides the outcome (X17).
    #[test]
    fn lines_of_support_and_decisive_objections() {
        let base = "var a b c x y : bool\npremise A: a\npremise B: b\n\
            rule R1: a ==> c\nunless R1: x\nrule R2: b ==> c\nunless R2: y\n";
        let mut out = String::new();
        let src = format!("{base}objection O1: x\nassess C: c\n");
        assert!(check(&src, &mut out).unwrap(), "{out}");
        assert!(out.contains("Accepted"), "{out}");
        assert!(out.contains("via R1: taken out by O1"), "{out}");
        assert!(out.contains("via R2: stands"), "{out}");
        assert!(
            out.contains("O1: not decisive (without it, still accepted)"),
            "{out}"
        );
        let mut out = String::new();
        let src = format!("{base}objection O1: x\nobjection O2: y\nassess C: c\n");
        assert!(check(&src, &mut out).unwrap(), "{out}");
        assert!(out.contains("Rejected"), "{out}");
        assert!(out.contains("O1: decisive (without it, accepted)"), "{out}");
    }

    const TUTOR: &str = "kind school\nindividual ours of school: our school\n\
        property tutored of school: runs the tutoring programme\n\
        property works of school: benefits from tutoring\n\
        sentence small: the trial was too small to support the conclusion\n\
        premise T: \"Our school runs the tutoring programme.\"\n\
        rule Works: \"Everything that runs the tutoring programme benefits from tutoring.\"\n\
        unless Works: small\n";

    /// Plain declarations, the checklist of open questions, and pasting
    /// one of its answers: the full loop a person goes through.
    #[test]
    fn plain_declarations_questions_and_answers() {
        let goal = "assess C: \"Our school benefits from tutoring.\"\n";
        let mut out = String::new();
        assert!(
            check_mode(&format!("{TUTOR}{goal}"), &mut out, true).unwrap(),
            "{out}"
        );
        assert!(
            out.contains("Verdict: accepted, but only while this question stays open"),
            "{out}"
        );
        assert!(
            out.contains("[ ] Q1 (rule Works): The trial was too small to support the conclusion."),
            "{out}"
        );
        assert!(out.contains("objection Q1: small"), "{out}");
        assert!(out.contains("premise A1: ~ small"), "{out}");
        assert!(
            !out.contains("Argument A1"),
            "questions mode hides the full report: {out}"
        );
        let mut out = String::new();
        assert!(
            check(&format!("{TUTOR}objection Q1: small\n{goal}"), &mut out).unwrap(),
            "{out}"
        );
        assert!(
            out.contains("Bottom line: rejected because of Q1."),
            "{out}"
        );
        let mut out = String::new();
        assert!(
            check(&format!("{TUTOR}premise A1: ~ small\n{goal}"), &mut out).unwrap(),
            "{out}"
        );
        assert!(
            out.contains("Bottom line: accepted: 1 line of support stands."),
            "{out}"
        );
        let err = check("property p of thing: is a thing\n", &mut String::new()).unwrap_err();
        assert!(err.contains("unknown kind `thing`"), "{err}");
    }

    /// Open questions are listed for undecided arguments too, not only for
    /// accepted ones; a contested question is not open.
    #[test]
    fn open_questions_of_undecided_arguments() {
        let src = format!(
            "{TUTOR}sentence other: something else explains the result\nunless Works: other\n\
             objection O: small\nobjection R: ~ small\nassess C: \"Our school benefits from tutoring.\"\n"
        );
        let mut out = String::new();
        assert!(check_mode(&src, &mut out, true).unwrap(), "{out}");
        assert!(
            out.contains("Verdict: undecided, but only while this question stays open"),
            "{out}"
        );
        assert!(
            out.contains("Q1 (rule Works): Something else explains the result."),
            "{out}"
        );
        assert!(
            !out.contains("too small"),
            "the contested question is not open: {out}"
        );
    }

    /// X18 R20: a rule whose condition nothing states is reported with the
    /// missing part in English; claim words no premise mentions, idle
    /// premises, and core-notation formulas echoed in English.
    #[test]
    fn translation_checks() {
        let src = "sentence risk: smokers produce hormone X nine times as often\n\
                   sentence noncausal: smoke is not a cause of lung cancer\n\
                   sentence ratio: the ratio is at least nine\n\
                   sentence other: the moon is round\n\
                   premise Risk: risk\n\
                   premise Moon: other\n\
                   rule Bound: risk /\\ noncausal ==> ratio\n\
                   assess C: ratio\n\
                   question Q: \"The ratio is at least nine.\"\n";
        let mut out = String::new();
        check_mode(src, &mut out, false).unwrap();
        assert!(out.contains("rule Bound can never apply"), "{out}");
        assert!(
            out.contains("  - noncausal\n      Smoke is not a cause of lung cancer."),
            "{out}"
        );
        assert!(
            !out.contains("  - risk"),
            "stated parts are not missing: {out}"
        );
        assert!(
            out.contains("line 7: risk /\\ noncausal ==> ratio reads as: If"),
            "{out}"
        );
        // Satisfiable rule, used premise: no dead-rule report, no idle note
        // for Risk once the rule can fire.
        let fixed = src.replace(
            "premise Moon: other",
            "premise Moon: other\npremise N: noncausal",
        );
        let mut out = String::new();
        check_mode(&fixed, &mut out, false).unwrap();
        assert!(!out.contains("can never apply"), "{out}");
        assert!(
            out.contains("NOTE: no proof or argument in this file uses: Moon."),
            "{out}"
        );
        // A claim about something no premise mentions.
        let src = "sentence a: it rains\nsentence b: the match is cancelled\npremise A: a\nquestion Q: b\n";
        let mut out = String::new();
        check_mode(src, &mut out, false).unwrap();
        assert!(
            out.contains(
                "the claim mentions `b` (the match is cancelled), which no premise mentions"
            ),
            "{out}"
        );
    }

    /// Walton 2000, p. 264: "Every good law should be obeyed; the law of
    /// gravitation is a good law." The proof needs `law` to mean the same in
    /// both premises; a word used in one statement only is not a pivot.
    #[test]
    fn same_meaning_pivots() {
        let src = "var gravity : 'a\nvar law good obeyed heavy : 'a -> bool\n\
                   gloss law: is a law\n\
                   premise Every: ! x : 'a. good x /\\ law x ==> obeyed x\n\
                   premise GoodLaw: good gravity /\\ law gravity /\\ heavy gravity\n\
                   claim Obey: obeyed gravity\n";
        let mut out = String::new();
        assert!(check_mode(src, &mut out, false).unwrap(), "{out}");
        assert!(
            out.contains("  = `law` (is a law): in Every, GoodLaw\n"),
            "{out}"
        );
        assert!(out.contains("  = `obeyed`: in Every, the claim\n"), "{out}");
        assert!(!out.contains("`heavy`"), "{out}");
        // In the checklist of a defeasible goal.
        let src = src
            .replace("premise Every", "rule Every")
            .replace("claim Obey", "assess Obey");
        let mut out = String::new();
        check_mode(&src, &mut out, true).unwrap();
        assert!(
            out.contains("is there one sense of \"is a law\" (`law`) in which Every and GoodLaw are both true?"),
            "{out}"
        );
    }

    /// An equivocation objection defeats the argument through the link it
    /// cuts; a reply makes it undecided, and a preference settles it.
    #[test]
    fn equivocation_objection() {
        let base = "var gravity : 'a\nvar law good obeyed : 'a -> bool\ngloss law: is a law\n\
                    rule Every: ! x : 'a. good x /\\ law x ==> obeyed x\n\
                    premise GoodLaw: good gravity /\\ law gravity\n";
        let cases = [
            ("", "Accepted"),
            ("equivocation O: law in Every and GoodLaw\n", "Rejected"),
            (
                "equivocation O: law in Every and GoodLaw\nobjection D: ~ shift_law\n",
                "Undecided",
            ),
            (
                "equivocation O: law in Every and GoodLaw\nobjection D: ~ shift_law\nprefer D over O\n",
                "Accepted",
            ),
        ];
        for (extra, verdict) in cases {
            let src = format!("{base}{extra}assess C: obeyed gravity\n");
            let mut out = String::new();
            check_mode(&src, &mut out, false).unwrap();
            assert!(
                out.contains(&format!("\n{verdict} (grounded")),
                "{extra}: {out}"
            );
        }
        let src =
            format!("{base}equivocation O: law in Every and GoodLaw\nassess C: obeyed gravity\n");
        let mut out = String::new();
        check_mode(&src, &mut out, false).unwrap();
        assert!(
            out.contains("\"is a law\" means one thing in Every and another in GoodLaw."),
            "{out}"
        );
        assert!(out.contains("Bottom line: rejected because of O."), "{out}");
        // The checklist offers the line.
        let mut out = String::new();
        check_mode(&format!("{base}assess C: obeyed gravity\n"), &mut out, true).unwrap();
        assert!(out.contains("if not  ->  equivocation M"), "{out}");
        assert!(out.contains(": law in Every and GoodLaw"), "{out}");
        for (bad, msg) in [
            (
                "equivocation O: good in Every and Nope\n",
                "no statement `Nope`",
            ),
            (
                "equivocation O: obeyed in Every and GoodLaw\n",
                "`obeyed` does not occur in `GoodLaw`",
            ),
            (
                "equivocation O: law in Every\n",
                "expected `equivocation O: word in A and B`",
            ),
        ] {
            let err = check(&format!("{base}{bad}"), &mut String::new()).unwrap_err();
            assert!(err.contains(msg), "{bad}: {err}");
        }
    }

    /// X20: after `kind person`, core notation may write `person` for
    /// `'person`, in quantifiers and in `var` declarations.
    #[test]
    fn kind_names_in_core_notation() {
        let src = "kind person\nvar bob : person\nproperty citizen of person: is a citizen\n\
                   property voter of person: votes\n\
                   premise All: ! x : person. citizen x ==> voter x\npremise Bob: citizen bob\n\
                   claim BobVotes: voter bob\n";
        let mut out = String::new();
        assert!(check(src, &mut out).unwrap(), "{out}");
        let err = check("var bob : person\n", &mut String::new()).unwrap_err();
        assert!(err.contains("unknown type operator person"), "{err}");
    }

    #[test]
    fn defeasible_statement_errors() {
        let err = check("var a : bool\nunless Missing: a\n", &mut String::new()).unwrap_err();
        assert!(err.contains("no rule `Missing`"), "{err}");
        let err = statements("defend D [R]: x\n").unwrap_err();
        assert!(err.contains("no reading"), "{err}");
    }

    /// A sentence with two scope readings is an error that offers both.
    #[test]
    fn ambiguous_english_is_an_error_listing_readings() {
        let src = format!("{POW}premise P: \"Every detainee is not a lawful combatant.\"\n");
        let err = check(&src, &mut String::new()).unwrap_err();
        assert!(err.contains("has 2 readings"), "{err}");
        assert!(err.contains("No detainee is a lawful combatant."), "{err}");
        assert!(
            err.contains("It is not the case that every detainee is a lawful combatant."),
            "{err}"
        );
    }
}
