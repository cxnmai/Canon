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
