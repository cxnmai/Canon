//! `parse_sentence(english(t)) == t` for the terms the verbalizer prints inside
//! the v0 fragment, plus the explicit list of forms where it cannot.

use std::collections::BTreeMap;

use canon_english::{Lexicon, parse_sentence};
use canon_kernel::{Term, Type};
use canon_logic::Logic;
use canon_logic::english::{Glosses, english};

struct World {
    l: Logic,
    lex: Lexicon,
    g: Glosses,
    frees: Vec<(String, Type)>,
}

fn world() -> World {
    let l = Logic::new().unwrap();
    let p = Type::var("p");
    let q = Type::var("person");
    let un = |t: &Type| Type::fun(t.clone(), Type::bool()).unwrap();
    let bin = Type::fun(p.clone(), un(&p)).unwrap();
    let mut frees: Vec<(String, Type)> = Vec::new();
    for n in ["detainee", "lawful", "pow"] {
        frees.push((n.into(), un(&p)));
    }
    for n in ["student", "happy", "smokes"] {
        frees.push((n.into(), un(&q)));
    }
    for n in ["theory", "count", "seen"] {
        frees.push((n.into(), Type::bool()));
    }
    frees.push(("shaves".into(), bin));
    frees.push(("dana".into(), p.clone()));
    frees.push(("barber".into(), p));
    frees.push(("alice".into(), q));
    let glosses: Vec<(String, String)> = [
        ("detainee", "is a detainee"),
        ("lawful", "is a lawful combatant"),
        ("pow", "deserves POW status"),
        ("student", "is a student"),
        ("happy", "is happy"),
        ("smokes", "smokes"),
        ("theory", "the theory is true"),
        ("count", "the planet count is right"),
        ("seen", "the planet is seen"),
        ("shaves", "shaves"),
        ("dana", "Dana"),
        ("barber", "the barber"),
        ("alice", "Alice"),
    ]
    .iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect();
    let lex = Lexicon::new(&glosses, &frees).unwrap();
    let g = Glosses(glosses.into_iter().collect::<BTreeMap<_, _>>());
    World { l, lex, g, frees }
}

impl World {
    /// Equal terms, or kernel-proved equivalent.
    fn same(&self, a: &Term, b: &Term) -> bool {
        a == b
            || (self.l.prove(std::slice::from_ref(a), b).unwrap().is_some()
                && self.l.prove(std::slice::from_ref(b), a).unwrap().is_some())
    }

    fn term(&self, src: &str) -> Term {
        self.l.parse_with(src, &self.frees).unwrap()
    }

    fn say(&self, src: &str) -> (Term, String) {
        let t = self.term(src);
        let s = english(&self.l, &t, &self.g);
        (t, s)
    }
}

#[test]
fn round_trip() {
    let w = world();
    let cases = [
        // POW premises and claims, 'p domain
        "! x : 'p. detainee x ==> ~ lawful x",
        "! x : 'p. detainee x ==> pow x",
        "? x : 'p. detainee x /\\ lawful x",
        "! x : 'p. pow x ==> lawful x",
        "! x : 'p. pow x ==> ~ lawful x",
        "? x : 'p. pow x /\\ lawful x",
        "! x : 'p. pow x",
        "! x : 'p. ~ pow x",
        "~ ? x : 'p. pow x",
        // names
        "~ pow dana",
        "detainee dana",
        "~ detainee dana",
        // bool atoms and connectives
        "theory /\\ count ==> seen",
        "theory /\\ count /\\ seen ==> theory",
        "theory \\/ count",
        "~ theory",
        "~ (theory /\\ count)",
        "(theory \\/ count) /\\ seen",
        "theory /\\ count /\\ seen",
        "theory \\/ count \\/ seen",
        "(theory ==> seen) /\\ count",
        "~ (theory ==> seen)",
        "theory ==> ! x : 'p. detainee x ==> pow x",
        "(! x : 'p. detainee x ==> pow x) ==> theory",
        // relations over names
        "shaves barber dana",
        "~ shaves barber barber",
        "shaves dana dana",
        // 'person domain
        "! x : 'person. smokes x",
        "! x : 'person. student x ==> smokes x",
        "! x : 'person. happy x ==> smokes x",
        "! x : 'person. happy x ==> ~ smokes x",
        "? x : 'person. happy x /\\ smokes x",
        "! x : 'person. ~ smokes x",
        "smokes alice",
        // existentials: one reading, relative clause is an island
        "? x : 'p. detainee x /\\ ~ lawful x",
        "? x : 'p. pow x /\\ ~ lawful x",
        "? x : 'p. ~ lawful x",
        "? x : 'p. detainee x",
        "? x : 'p. pow x /\\ lawful x",
        "? x : 'person. happy x /\\ smokes x",
        "? x : 'person. happy x /\\ ~ smokes x",
        // reflexive objects
        "! x : 'p. detainee x ==> shaves x x",
        "! x : 'p. detainee x ==> ~ shaves x x",
        "! x : 'p. detainee x /\\ ~ shaves x x ==> pow x",
        "? x : 'p. shaves x x",
        "! x : 'p. shaves x x",
        "? x : 'p. detainee x /\\ shaves x x",
    ];
    for src in cases {
        let (t, s) = w.say(src);
        match parse_sentence(&w.l, &w.lex, &s) {
            Ok(back) => assert!(w.same(&back, &t), "`{src}` printed as {s:?}"),
            Err(e) => panic!("`{src}` printed as {s:?} does not parse: {e:?}"),
        }
    }
}

/// Sentences the verbalizer should print for existentials and biconditionals.
#[test]
fn existential_and_biconditional_sentences() {
    let w = world();
    let cases = [
        (
            "There is a detainee that is not a lawful combatant.",
            "? x : 'p. detainee x /\\ ~ lawful x",
        ),
        ("There is a detainee.", "? x : 'p. detainee x"),
        (
            "There is a detainee that deserves POW status.",
            "? x : 'p. detainee x /\\ pow x",
        ),
        (
            "There is something that deserves POW status.",
            "? x : 'p. pow x",
        ),
        (
            "There is something that deserves POW status and is a lawful combatant.",
            "? x : 'p. pow x /\\ lawful x",
        ),
        ("There is a person that is happy.", "? x : 'person. happy x"),
        (
            "Everything that deserves POW status is a lawful combatant, and everything that is a lawful combatant deserves POW status.",
            "(! x : 'p. pow x ==> lawful x) /\\ (! x : 'p. lawful x ==> pow x)",
        ),
    ];
    for (s, src) in cases {
        let got = parse_sentence(&w.l, &w.lex, s);
        if src.is_empty() {
            assert!(got.is_err(), "{s:?} is outside v0");
            continue;
        }
        assert!(w.same(&got.unwrap(), &w.term(src)), "{s:?}");
    }
}

/// Reflexive objects in main and relative clauses.
#[test]
fn reflexive_objects() {
    let w = world();
    let s = |x: &str| parse_sentence(&w.l, &w.lex, x).unwrap();
    assert_eq!(
        s("Every detainee shaves itself."),
        w.term("! x : 'p. detainee x ==> shaves x x")
    );
    assert_eq!(
        s("Every detainee that does not shave itself deserves POW status."),
        w.term("! x : 'p. detainee x /\\ ~ shaves x x ==> pow x"),
    );
}

/// Biconditionals print as two universals and read back as their conjunction.
/// Known gap (prover, not parser): `canon_logic`'s `prove` derives `! x. P x = Q x`
/// from that conjunction but not the converse, so the round trip is only one-way provable.
#[test]
fn gap_biconditional_converse_not_provable() {
    let w = world();
    for src in [
        "! x : 'p. pow x = lawful x",
        "! x : 'p. detainee x = lawful x",
        "! x : 'person. student x = happy x",
    ] {
        let (eq, s) = w.say(src);
        let both = parse_sentence(&w.l, &w.lex, &s).unwrap_or_else(|e| panic!("{s:?}: {e:?}"));
        assert!(
            w.l.prove(std::slice::from_ref(&both), &eq)
                .unwrap()
                .is_some(),
            "{s:?}"
        );
        assert!(
            w.l.prove(std::slice::from_ref(&eq), &both)
                .unwrap()
                .is_none(),
            "{s:?}"
        );
    }
}

// Known gaps: forms the verbalizer prints that v0 does not read back.

/// `A exactly when B` and `for every N x, ...` / `there is some x such that ...`
/// (a relation between two bound variables), and set / default renderings are outside v0.
#[test]
fn gap_outside_fragment() {
    let w = world();
    for src in [
        "theory = seen",
        "! x : 'p. ? y : 'p. shaves x y",
        "! x : 'p. detainee x ==> ? y : 'p. detainee y /\\ shaves x y",
    ] {
        let (_, s) = w.say(src);
        assert!(
            parse_sentence(&w.l, &w.lex, &s).is_err(),
            "{s:?} unexpectedly parses"
        );
    }
}

/// The verbalizer flattens `(a /\ b) /\ c` and `a /\ (b /\ c)` to the same
/// list; reading it back always gives the right-nested term.
#[test]
fn gap_left_nested_group() {
    let w = world();
    let (t, s) = w.say("(theory /\\ count) /\\ seen");
    let back = parse_sentence(&w.l, &w.lex, &s).unwrap();
    assert_ne!(back, t);
    assert_eq!(back, w.term("theory /\\ count /\\ seen"));
}
