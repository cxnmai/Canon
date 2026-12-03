use canon_english::{EnglishError, Lexicon, parse_sentence};
use canon_kernel::{Term, Type};
use canon_logic::Logic;

fn s(x: &str) -> String {
    x.to_owned()
}

fn pow() -> (Logic, Lexicon, Vec<(String, Type)>) {
    let l = Logic::new().unwrap();
    let p = Type::var("p");
    let pred = Type::fun(p.clone(), Type::bool()).unwrap();
    let frees = vec![
        (s("detainee"), pred.clone()),
        (s("lawful"), pred.clone()),
        (s("pow"), pred),
        (s("dana"), p),
    ];
    let g = [
        ("detainee", "is a detainee"),
        ("lawful", "is a lawful combatant"),
        ("pow", "deserves POW status"),
        ("dana", "Dana"),
    ]
    .map(|(a, b)| (s(a), s(b)));
    let lex = Lexicon::new(&g, &frees).unwrap();
    (l, lex, frees)
}

fn same(l: &Logic, frees: &[(String, Type)], got: Result<Term, EnglishError>, src: &str) {
    assert_eq!(got.unwrap(), l.parse_with(src, frees).unwrap());
}

#[test]
fn pow_sentences() {
    let (l, lex, f) = pow();
    same(
        &l,
        &f,
        parse_sentence(&l, &lex, "No detainee is a lawful combatant."),
        "! x : 'p. detainee x ==> ~ lawful x",
    );
    same(
        &l,
        &f,
        parse_sentence(&l, &lex, "Every detainee deserves POW status."),
        "! x : 'p. detainee x ==> pow x",
    );
    same(
        &l,
        &f,
        parse_sentence(&l, &lex, "Dana does not deserve POW status."),
        "~ pow dana",
    );
    same(
        &l,
        &f,
        parse_sentence(&l, &lex, "Some detainee is a lawful combatant"),
        "? x : 'p. detainee x /\\ lawful x",
    );
    same(
        &l,
        &f,
        parse_sentence(&l, &lex, "Dana is a detainee."),
        "detainee dana",
    );
}

#[test]
fn scope_ambiguity() {
    let (l, lex, f) = pow();
    let Err(EnglishError::Ambiguous { readings }) =
        parse_sentence(&l, &lex, "Every detainee is not a lawful combatant.")
    else {
        panic!("expected ambiguity")
    };
    assert_eq!(readings.len(), 2);
    assert_eq!(
        readings[0],
        l.parse_with("! x : 'p. detainee x ==> ~ lawful x", &f)
            .unwrap()
    );
    assert_eq!(
        readings[1],
        l.parse_with("~ ! x : 'p. detainee x ==> lawful x", &f)
            .unwrap()
    );
    let Err(EnglishError::Ambiguous { readings }) =
        parse_sentence(&l, &lex, "Some detainee does not deserve POW status.")
    else {
        panic!("expected ambiguity")
    };
    assert_eq!(
        readings[0],
        l.parse_with("? x : 'p. detainee x /\\ ~ pow x", &f)
            .unwrap()
    );
    assert_eq!(
        readings[1],
        l.parse_with("~ ? x : 'p. detainee x /\\ pow x", &f)
            .unwrap()
    );
}

#[test]
fn relative_either_not_case() {
    let (l, lex, f) = pow();
    same(
        &l,
        &f,
        parse_sentence(
            &l,
            &lex,
            "Every detainee that is not a lawful combatant deserves POW status.",
        ),
        "! x : 'p. detainee x /\\ ~ lawful x ==> pow x",
    );
    same(
        &l,
        &f,
        parse_sentence(
            &l,
            &lex,
            "No detainee that is a lawful combatant deserves POW status.",
        ),
        "! x : 'p. detainee x /\\ lawful x ==> ~ pow x",
    );
    same(
        &l,
        &f,
        parse_sentence(
            &l,
            &lex,
            "Either Dana is a detainee or Dana deserves POW status.",
        ),
        "detainee dana \\/ pow dana",
    );
    same(
        &l,
        &f,
        parse_sentence(
            &l,
            &lex,
            "It is not the case that every detainee deserves POW status.",
        ),
        "~ ! x : 'p. detainee x ==> pow x",
    );
    same(
        &l,
        &f,
        parse_sentence(
            &l,
            &lex,
            "If Dana is a detainee, then Dana deserves POW status.",
        ),
        "detainee dana ==> pow dana",
    );
    same(
        &l,
        &f,
        parse_sentence(
            &l,
            &lex,
            "Dana is a detainee and Dana is a lawful combatant",
        ),
        "detainee dana /\\ lawful dana",
    );
    assert!(matches!(
        parse_sentence(
            &l,
            &lex,
            "It is not the case that Dana is a detainee and Dana is a lawful combatant."
        ),
        Err(EnglishError::Unsupported(_)) | Err(EnglishError::Unknown { .. })
    ));
}

#[test]
fn duhem_atoms() {
    let l = Logic::new().unwrap();
    let frees: Vec<(String, Type)> = ["theory", "count", "seen"]
        .iter()
        .map(|n| (s(n), Type::bool()))
        .collect();
    let g = [
        ("theory", "the theory is true"),
        ("count", "the planet count is right"),
        ("seen", "the planet is seen"),
    ]
    .map(|(a, b)| (s(a), s(b)));
    let lex = Lexicon::new(&g, &frees).unwrap();
    same(
        &l,
        &frees,
        parse_sentence(
            &l,
            &lex,
            "If the theory is true and the planet count is right, then the planet is seen.",
        ),
        "theory /\\ count ==> seen",
    );
    same(
        &l,
        &frees,
        parse_sentence(&l, &lex, "The theory is true."),
        "theory",
    );
}

fn barber() -> (Logic, Lexicon, Vec<(String, Type)>) {
    let l = Logic::new().unwrap();
    let p = Type::var("p");
    let un = Type::fun(p.clone(), Type::bool()).unwrap();
    let bin = Type::fun(p.clone(), un.clone()).unwrap();
    let frees = vec![(s("villager"), un), (s("shaves"), bin), (s("barber"), p)];
    let g = [
        ("villager", "is a villager"),
        ("shaves", "shaves"),
        ("barber", "the barber"),
    ]
    .map(|(a, b)| (s(a), s(b)));
    let lex = Lexicon::new(&g, &frees).unwrap();
    (l, lex, frees)
}

#[test]
fn barber_relations() {
    let (l, lex, f) = barber();
    same(
        &l,
        &f,
        parse_sentence(
            &l,
            &lex,
            "The barber shaves every villager that does not shave himself.",
        ),
        "! x : 'p. villager x /\\ ~ shaves x x ==> shaves barber x",
    );
    same(
        &l,
        &f,
        parse_sentence(&l, &lex, "No villager shaves himself."),
        "! x : 'p. villager x ==> ~ shaves x x",
    );
    same(
        &l,
        &f,
        parse_sentence(&l, &lex, "The barber does not shave the barber."),
        "~ shaves barber barber",
    );
    let Err(EnglishError::Ambiguous { readings }) =
        parse_sentence(&l, &lex, "Every villager shaves some villager.")
    else {
        panic!("expected ambiguity")
    };
    assert_eq!(
        readings[0],
        l.parse_with(
            "! x : 'p. villager x ==> ? y : 'p. villager y /\\ shaves x y",
            &f
        )
        .unwrap()
    );
    assert_eq!(
        readings[1],
        l.parse_with(
            "? y : 'p. villager y /\\ ! x : 'p. villager x ==> shaves x y",
            &f
        )
        .unwrap()
    );
    assert!(matches!(
        parse_sentence(&l, &lex, "Every villager does not shave some villager."),
        Err(EnglishError::Unsupported(_))
    ));
}

#[test]
fn unknown_word() {
    let (l, lex, _) = pow();
    let Err(EnglishError::Unknown { word, pos, hint }) =
        parse_sentence(&l, &lex, "Every detainee is a lawfull combatant.")
    else {
        panic!("expected unknown")
    };
    assert_eq!((word.as_str(), pos), ("lawfull", 20));
    assert!(hint.contains("is a lawful combatant"), "{hint}");
    assert!(matches!(
        parse_sentence(&l, &lex, "Every prisoner deserves POW status."),
        Err(EnglishError::Unknown { .. })
    ));
}
