use canon_argue::{ArgueError, Exception, Item, Kind, Status, Theory, assess, explain};
use canon_logic::Logic;

fn item(l: &Logic, label: &str, kind: Kind, src: &str) -> Item {
    Item {
        label: label.into(),
        kind,
        statement: l.parse(src).unwrap(),
    }
}

fn exc(l: &Logic, label: &str, rule: &str, src: &str) -> Exception {
    Exception {
        label: label.into(),
        rule: rule.into(),
        statement: l.parse(src).unwrap(),
    }
}

fn bg(l: &Logic, label: &str, src: &str) -> (String, canon_kernel::Term) {
    (label.into(), l.parse(src).unwrap())
}

const BIRD: &str = "! x : 'p. (bird : 'p -> bool) x ==> (flies : 'p -> bool) x";

fn tweety(l: &Logic) -> Theory {
    Theory {
        preferences: vec![],
        background: vec![],
        items: vec![
            item(l, "Birds", Kind::Rule, BIRD),
            item(l, "B", Kind::Premise, "(bird : 'p -> bool) (tweety : 'p)"),
        ],
        exceptions: vec![exc(
            l,
            "Peng",
            "Birds",
            "(penguin : 'p -> bool) (tweety : 'p)",
        )],
    }
}

#[test]
fn tweety_flies_with_standing_exception() {
    let mut l = Logic::new_classical().unwrap();
    let th = tweety(&l);
    let claim = l.parse("(flies : 'p -> bool) (tweety : 'p)").unwrap();
    let a = assess(&mut l, &th, &claim, 3).unwrap();
    assert_eq!(a.status, Status::In);
    assert_eq!(a.standing_exceptions, vec!["Peng".to_string()]);
    assert!(!a.truncated);
    let text = explain(&l, &a);
    assert!(text.starts_with("Accepted"), "{text}");
    assert!(text.contains("Birds: Peng"), "{text}");
}

#[test]
fn tweety_penguin_rejected() {
    let mut l = Logic::new_classical().unwrap();
    let mut th = tweety(&l);
    th.items.push(item(
        &l,
        "P",
        Kind::Premise,
        "(penguin : 'p -> bool) (tweety : 'p)",
    ));
    let claim = l.parse("(flies : 'p -> bool) (tweety : 'p)").unwrap();
    let a = assess(&mut l, &th, &claim, 3).unwrap();
    assert_eq!(a.status, Status::Out);
    assert!(a.standing_exceptions.is_empty());
    let atk = a
        .arguments
        .iter()
        .position(|x| x.against.as_deref() == Some("Birds"))
        .unwrap();
    assert_eq!(a.arguments[atk].status, Status::In);
    assert_eq!(a.arguments[atk].exceptions, vec!["Peng".to_string()]);
}

#[test]
fn nixon_diamond_undecided() {
    let mut l = Logic::new_classical().unwrap();
    let th = Theory {
        preferences: vec![],
        background: vec![],
        items: vec![
            item(
                &l,
                "R1",
                Kind::Rule,
                "! x : 'p. (quaker : 'p -> bool) x ==> (pacifist : 'p -> bool) x",
            ),
            item(
                &l,
                "R2",
                Kind::Rule,
                "! x : 'p. (republican : 'p -> bool) x ==> ~ (pacifist : 'p -> bool) x",
            ),
            item(&l, "Q", Kind::Premise, "(quaker : 'p -> bool) (nixon : 'p)"),
            item(
                &l,
                "Rep",
                Kind::Premise,
                "(republican : 'p -> bool) (nixon : 'p)",
            ),
        ],
        exceptions: vec![],
    };
    for goal in [
        "(pacifist : 'p -> bool) (nixon : 'p)",
        "~ (pacifist : 'p -> bool) (nixon : 'p)",
    ] {
        let claim = l.parse(goal).unwrap();
        let a = assess(&mut l, &th, &claim, 3).unwrap();
        assert_eq!(a.status, Status::Undec, "{goal}");
        assert!(explain(&l, &a).starts_with("Undecided"));
    }
}

#[test]
fn reinstatement() {
    let mut l = Logic::new_classical().unwrap();
    let th = Theory {
        preferences: vec![],
        background: vec![bg(&l, "R0", "(r : bool)")],
        items: vec![
            item(&l, "Rule", Kind::Rule, "(p : bool) ==> (c : bool)"),
            item(&l, "P", Kind::Premise, "(p : bool)"),
            item(&l, "O", Kind::Objection, "(q : bool) ==> ~ (p : bool)"),
            item(&l, "Q", Kind::Premise, "(q : bool)"),
        ],
        exceptions: vec![exc(&l, "E", "O_is_not_a_rule", "(r : bool)")],
    };
    // O is an objection, not a rule: exceptions only attach to rules.
    let claim = l.parse("(c : bool)").unwrap();
    assert!(matches!(
        assess(&mut l, &th, &claim, 3),
        Err(ArgueError::UnknownRule { .. })
    ));

    // Undercut the objection through a rule wrapping it.
    let th = Theory {
        preferences: vec![],
        background: vec![bg(&l, "R0", "(r : bool)")],
        items: vec![
            item(&l, "Rule", Kind::Rule, "(p : bool) ==> (c : bool)"),
            item(&l, "P", Kind::Premise, "(p : bool)"),
            item(&l, "O", Kind::Rule, "(q : bool) ==> ~ (p : bool)"),
            item(&l, "Q", Kind::Premise, "(q : bool)"),
        ],
        exceptions: vec![exc(&l, "E", "O", "(r : bool)")],
    };
    let a = assess(&mut l, &th, &claim, 3).unwrap();
    assert_eq!(a.status, Status::In);
    let find = |against: &str, strict: bool| {
        a.arguments
            .iter()
            .position(|x| x.against.as_deref() == Some(against) && x.uses.is_empty() == strict)
            .unwrap()
    };
    let d = find("O", true);
    let b = find("P", false);
    let top = *a
        .for_claim
        .iter()
        .find(|&&i| a.arguments[i].uses == ["Rule", "P"])
        .unwrap();
    assert_eq!(a.arguments[d].status, Status::In);
    assert_eq!(a.arguments[b].status, Status::Out);
    assert!(a.attacks.contains(&(d, b)));
    assert!(a.attacks.contains(&(b, top)));
    assert_eq!(a.arguments[top].status, Status::In);
}

#[test]
fn strict_entailment_from_background() {
    let mut l = Logic::new_classical().unwrap();
    let th = Theory {
        preferences: vec![],
        background: vec![
            bg(&l, "B1", "(p : bool)"),
            bg(&l, "B2", "(p : bool) ==> (q : bool)"),
        ],
        items: vec![item(&l, "Junk", Kind::Premise, "~ (q : bool)")],
        exceptions: vec![],
    };
    let claim = l.parse("(q : bool)").unwrap();
    let a = assess(&mut l, &th, &claim, 3).unwrap();
    assert_eq!(a.status, Status::In);
    let arg = &a.arguments[a.for_claim[0]];
    assert!(arg.uses.is_empty());
    assert_eq!(arg.background, vec!["B1".to_string(), "B2".to_string()]);
}

#[test]
fn inconsistent_background() {
    let mut l = Logic::new_classical().unwrap();
    let th = Theory {
        background: vec![bg(&l, "B1", "(p : bool)"), bg(&l, "B2", "~ (p : bool)")],
        ..Theory::default()
    };
    let claim = l.parse("(q : bool)").unwrap();
    match assess(&mut l, &th, &claim, 3) {
        Err(ArgueError::InconsistentBackground(core)) => {
            assert_eq!(core, vec!["B1".to_string(), "B2".to_string()]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn unknown_rule() {
    let mut l = Logic::new_classical().unwrap();
    let th = Theory {
        items: vec![item(&l, "P", Kind::Premise, "(p : bool)")],
        exceptions: vec![exc(&l, "E", "Nope", "(e : bool)")],
        ..Theory::default()
    };
    let claim = l.parse("(p : bool)").unwrap();
    assert!(matches!(
        assess(&mut l, &th, &claim, 3),
        Err(ArgueError::UnknownRule { exception, rule }) if exception == "E" && rule == "Nope"
    ));
}

#[test]
fn snow_versus_inhofe() {
    let mut l = Logic::new_classical().unwrap();
    // Inhofe: a generalization whose critical question is answered against it.
    let th = Theory {
        preferences: vec![],
        background: vec![bg(&l, "NotRep", "~ (representative : bool)")],
        items: vec![
            item(
                &l,
                "Gen",
                Kind::Rule,
                "(cold_here : bool) ==> ~ (warming : bool)",
            ),
            item(&l, "Snowball", Kind::Premise, "(cold_here : bool)"),
        ],
        exceptions: vec![exc(&l, "Rep", "Gen", "~ (representative : bool)")],
    };
    let claim = l.parse("~ (warming : bool)").unwrap();
    let a = assess(&mut l, &th, &claim, 3).unwrap();
    assert_eq!(a.status, Status::Out);

    // Snow: the critical question is answered in his favour.
    let th = Theory {
        preferences: vec![],
        background: vec![bg(
            &l,
            "Cmp",
            "(comparable : bool) ==> ~ (confounded : bool)",
        )],
        items: vec![
            item(
                &l,
                "Comparison",
                Kind::Rule,
                "(comparable : bool) /\\ (differ_water : bool) ==> (water_causes : bool)",
            ),
            item(&l, "Comparable", Kind::Premise, "(comparable : bool)"),
            item(&l, "Differ", Kind::Premise, "(differ_water : bool)"),
        ],
        exceptions: vec![exc(&l, "Conf", "Comparison", "(confounded : bool)")],
    };
    let claim = l.parse("(water_causes : bool)").unwrap();
    let a = assess(&mut l, &th, &claim, 3).unwrap();
    assert_eq!(a.status, Status::In);
    assert!(
        a.standing_exceptions.is_empty(),
        "{:?}",
        a.standing_exceptions
    );
}

/// The Snow file: a premise (not the claim's own support) refutes the exception.
#[test]
fn premise_answers_exception() {
    let mut l = Logic::new_classical().unwrap();
    let th = Theory {
        preferences: vec![],
        background: vec![],
        items: vec![
            item(
                &l,
                "Comparison",
                Kind::Rule,
                "(comparable : bool) /\\ (differ_water : bool) ==> (water_causes : bool)",
            ),
            item(&l, "Comparable", Kind::Premise, "(comparable : bool)"),
            item(&l, "Differ", Kind::Premise, "(differ_water : bool)"),
            item(
                &l,
                "Mixing",
                Kind::Premise,
                "(comparable : bool) ==> ~ (confounded : bool)",
            ),
        ],
        exceptions: vec![exc(&l, "Comparison#1", "Comparison", "(confounded : bool)")],
    };
    let claim = l.parse("(water_causes : bool)").unwrap();
    let a = assess(&mut l, &th, &claim, 3).unwrap();
    assert_eq!(a.status, Status::In);
    assert!(
        a.standing_exceptions.is_empty(),
        "{:?}",
        a.standing_exceptions
    );
    assert_eq!(
        a.answered_exceptions,
        vec![(
            "Comparison#1".to_string(),
            vec!["Comparable".to_string(), "Mixing".to_string()]
        )]
    );
    assert!(explain(&l, &a).contains("Exceptions answered: Comparison#1 by Comparable, Mixing."));
}

/// X16 U10: a four-antecedent rule, six exceptions, five answered by premises.
#[test]
fn many_exceptions_many_answers() {
    let mut l = Logic::new_classical().unwrap();
    let b = |n: &str| format!("({n} : bool)");
    let mut items = vec![item(
        &l,
        "Infer",
        Kind::Rule,
        &format!(
            "{} /\\ {} /\\ {} /\\ {} ==> {}",
            b("sample400"),
            b("underread"),
            b("spread_similar"),
            b("rates_cover"),
            b("billed_up")
        ),
    )];
    for (lab, n) in [
        ("Sample400", "sample400"),
        ("Underread", "underread"),
        ("SpreadSimilar", "spread_similar"),
        ("RatesCover", "rates_cover"),
    ] {
        items.push(item(&l, lab, Kind::Premise, &b(n)));
    }
    let cqs = ["signif", "repr", "stab", "size", "valid", "ext"];
    let mut exceptions = Vec::new();
    for (i, c) in cqs.iter().enumerate() {
        exceptions.push(exc(
            &l,
            &format!("Infer#{}", i + 1),
            "Infer",
            &b(&format!("cq_{c}")),
        ));
        if *c != "ext" {
            items.push(item(
                &l,
                &format!("Ans{c}"),
                Kind::Premise,
                &format!("~ {}", b(&format!("cq_{c}"))),
            ));
        }
    }
    let th = Theory {
        preferences: vec![],
        background: vec![],
        items,
        exceptions,
    };
    let claim = l.parse(&b("billed_up")).unwrap();
    let a = assess(&mut l, &th, &claim, 3).unwrap();
    assert_eq!(a.status, Status::In, "{}", explain(&l, &a));
    assert_eq!(a.standing_exceptions, vec!["Infer#6".to_string()]);
    let answered: Vec<&str> = a
        .answered_exceptions
        .iter()
        .map(|(e, _)| e.as_str())
        .collect();
    assert_eq!(
        answered,
        ["Infer#1", "Infer#2", "Infer#3", "Infer#4", "Infer#5"]
    );
}

fn pref_theory(l: &Logic, prefs: &[(&str, &str)]) -> Theory {
    Theory {
        items: vec![
            item(l, "P", Kind::Premise, "(p : bool)"),
            item(l, "O", Kind::Objection, "~ (p : bool)"),
        ],
        preferences: prefs
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect(),
        ..Theory::default()
    }
}

#[test]
fn preference_breaks_a_rebuttal() {
    let mut l = Logic::new_classical().unwrap();
    let claim = l.parse("(p : bool)").unwrap();
    let th = pref_theory(&l, &[]);
    let none = assess(&mut l, &th, &claim, 3).unwrap();
    assert_eq!(none.status, Status::Undec);
    assert!(explain(&l, &none).contains("no preferences"));
    let th = pref_theory(&l, &[("P", "O")]);
    let p_over_o = assess(&mut l, &th, &claim, 3).unwrap();
    assert_eq!(p_over_o.status, Status::In);
    assert!(!p_over_o.reversed.is_empty());
    let text = explain(&l, &p_over_o);
    assert!(text.contains("preferences: given"), "{text}");
    assert!(text.contains("is reversed: P is preferred to O"), "{text}");
    let th = pref_theory(&l, &[("O", "P")]);
    let o_over_p = assess(&mut l, &th, &claim, 3).unwrap();
    assert_eq!(o_over_p.status, Status::Out);
}

#[test]
fn nixon_with_preference() {
    let mut l = Logic::new_classical().unwrap();
    let th = Theory {
        background: vec![
            bg(&l, "Q", "(quaker : 'p -> bool) (nixon : 'p)"),
            bg(&l, "Rep", "(republican : 'p -> bool) (nixon : 'p)"),
        ],
        items: vec![
            item(
                &l,
                "R1",
                Kind::Rule,
                "! x : 'p. (quaker : 'p -> bool) x ==> (pacifist : 'p -> bool) x",
            ),
            item(
                &l,
                "R2",
                Kind::Rule,
                "! x : 'p. (republican : 'p -> bool) x ==> ~ (pacifist : 'p -> bool) x",
            ),
            item(&l, "Q", Kind::Premise, "(quaker : 'p -> bool) (nixon : 'p)"),
            item(
                &l,
                "Rep",
                Kind::Premise,
                "(republican : 'p -> bool) (nixon : 'p)",
            ),
        ],
        preferences: vec![("R2".into(), "R1".into())],
        ..Theory::default()
    };
    let pac = l.parse("(pacifist : 'p -> bool) (nixon : 'p)").unwrap();
    let not_pac = l.parse("~ (pacifist : 'p -> bool) (nixon : 'p)").unwrap();
    assert_eq!(assess(&mut l, &th, &not_pac, 3).unwrap().status, Status::In);
    assert_eq!(assess(&mut l, &th, &pac, 3).unwrap().status, Status::Out);
}

#[test]
fn preference_errors() {
    let mut l = Logic::new_classical().unwrap();
    let claim = l.parse("(p : bool)").unwrap();
    let th = pref_theory(&l, &[("P", "O"), ("O", "P")]);
    match assess(&mut l, &th, &claim, 3) {
        Err(ArgueError::CyclicPreference(c)) => assert_eq!(c, ["P", "O"]),
        other => panic!("{other:?}"),
    }
    let th = pref_theory(&l, &[("P", "Nope")]);
    assert!(matches!(
        assess(&mut l, &th, &claim, 3),
        Err(ArgueError::UnknownPreference(n)) if n == "Nope"
    ));
}

/// X18 R15: an objection and its denial contradict each other. Together they
/// prove anything, but that is not an argument (its assumptions are
/// inconsistent), so it must not shield an unopposed objection: O2 defeats
/// the rule, while the O1/D1 stand-off alone would leave it undecided.
#[test]
fn contradictory_pair_does_not_contaminate() {
    let mut l = Logic::new_classical().unwrap();
    let mut th = Theory {
        preferences: vec![],
        background: vec![],
        items: vec![
            item(&l, "Plan", Kind::Rule, "(goal : bool) ==> (adopt : bool)"),
            item(&l, "Goal", Kind::Premise, "(goal : bool)"),
            item(&l, "O1", Kind::Objection, "(sidefx : bool)"),
            item(&l, "D1", Kind::Objection, "~ (sidefx : bool)"),
        ],
        exceptions: vec![
            exc(&l, "Plan#1", "Plan", "(sidefx : bool)"),
            exc(&l, "Plan#2", "Plan", "(impractical : bool)"),
        ],
    };
    let claim = l.parse("(adopt : bool)").unwrap();
    let a = assess(&mut l, &th, &claim, 3).unwrap();
    assert_eq!(a.status, Status::Undec, "{}", explain(&l, &a));
    th.items
        .push(item(&l, "O2", Kind::Objection, "(impractical : bool)"));
    let a = assess(&mut l, &th, &claim, 3).unwrap();
    assert_eq!(a.status, Status::Out, "{}", explain(&l, &a));
}
