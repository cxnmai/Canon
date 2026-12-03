//! X2 (`docs/experiments/X2-scope-readings.md`): reading counts and expected readings.

use canon_lab::cnl_proto::*;

fn rs(text: &str, cfg: Config) -> Vec<String> {
    readings(text, cfg).unwrap_or_else(|e| panic!("{text:?}: {e}"))
}

fn has(text: &str, cfg: Config, expected: &[&str]) {
    let got = rs(text, cfg);
    for e in expected {
        assert!(
            got.iter().any(|g| g == e),
            "{text:?}: missing {e}\n got {got:#?}"
        );
    }
}

/// (sentence, Free+FC, Free, Surface+FC, Surface)
const COUNTS: &[(&str, usize, usize, usize, usize)] = &[
    ("if God knows that you sin, you must sin", 2, 2, 1, 1),
    ("every student did not pass", 2, 2, 1, 1),
    ("someone loves everyone", 2, 2, 1, 1),
    ("every man loves some woman", 2, 2, 1, 1),
    ("you may have tea or coffee", 3, 2, 2, 1),
    ("every employee may enter or wait", 8, 6, 2, 1),
    ("every employee must not enter", 3, 3, 1, 1),
    ("some student must pass", 2, 2, 1, 1),
    ("John must not sleep", 1, 1, 1, 1),
    ("no student passed or failed", 2, 2, 1, 1),
    ("if every man sleeps then John must wait", 2, 2, 1, 1),
    ("every man must love some woman", 6, 6, 1, 1),
    ("John or Mary did not sleep", 2, 2, 1, 1),
    ("John sleeps", 1, 1, 1, 1),
    ("every student passed", 1, 1, 1, 1),
    ("no student passed", 1, 1, 1, 1),
    ("John loves Mary", 1, 1, 1, 1),
    ("John did not pass", 1, 1, 1, 1),
    ("you must sin", 1, 1, 1, 1),
    ("if John sleeps then Mary waits", 1, 1, 1, 1),
    ("John sleeps and Mary waits", 1, 1, 1, 1),
    ("John sleeps or Mary waits", 1, 1, 1, 1),
    ("God knows that you sin", 1, 1, 1, 1),
    ("every student loves John", 1, 1, 1, 1),
    ("John loves some woman", 1, 1, 1, 1),
    ("someone sleeps", 1, 1, 1, 1),
];

#[test]
fn reading_counts() {
    assert_eq!(COUNTS.len(), CORPUS.len());
    for (e, &(text, fc, free, sfc, surf)) in CORPUS.iter().zip(COUNTS) {
        assert_eq!(e.text, text);
        assert_eq!(rs(text, Config::FREE_FC).len(), fc, "{text} Free+FC");
        assert_eq!(rs(text, Config::FREE).len(), free, "{text} Free");
        assert_eq!(rs(text, Config::SURFACE_FC).len(), sfc, "{text} Surface+FC");
        assert_eq!(rs(text, Config::SURFACE).len(), surf, "{text} Surface");
    }
}

#[test]
fn controls_have_exactly_one_reading() {
    for e in CORPUS.iter().filter(|e| e.origin == Origin::Control) {
        assert_eq!(rs(e.text, Config::FREE_FC).len(), 1, "{}", e.text);
    }
}

#[test]
fn typical_sentences_stay_within_four() {
    for e in CORPUS.iter().filter(|e| e.bearers <= 2) {
        let n = rs(e.text, Config::FREE_FC).len();
        assert!(n <= 4, "{}: {n}", e.text);
    }
}

#[test]
fn quantifier_modal_disjunction_explodes() {
    assert!(rs("every employee may enter or wait", Config::FREE_FC).len() > 4);
    assert!(rs("every man must love some woman", Config::FREE_FC).len() > 4);
}

#[test]
fn fatalism_both_readings() {
    has(
        "if God knows that you sin, you must sin",
        Config::FREE,
        &[
            "(knows(god,sin(you)) -> [](sin(you)))",
            "[]((knows(god,sin(you)) -> sin(you)))",
        ],
    );
    // Surface order alone loses the box-over-conditional reading.
    assert_eq!(
        rs("if God knows that you sin, you must sin", Config::SURFACE),
        ["(knows(god,sin(you)) -> [](sin(you)))"]
    );
}

#[test]
fn negation_and_quantifier_scope() {
    has(
        "every student did not pass",
        Config::FREE,
        &[
            "(all x0:student. ~(pass(x0)))",
            "~((all x0:student. pass(x0)))",
        ],
    );
    has(
        "someone loves everyone",
        Config::FREE,
        &[
            "(some x0:person. (all x1:person. love(x0,x1)))",
            "(all x1:person. (some x0:person. love(x0,x1)))",
        ],
    );
}

#[test]
fn free_choice_is_an_extra_reading_only_when_asked() {
    let wide = [
        "<>((have(you,tea) | have(you,coffee)))",
        "(<>(have(you,tea)) | <>(have(you,coffee)))",
    ];
    has("you may have tea or coffee", Config::FREE, &wide);
    assert!(
        rs("you may have tea or coffee", Config::FREE)
            .iter()
            .all(|r| !r.contains('&'))
    );
    has(
        "you may have tea or coffee",
        Config::FREE_FC,
        &["(<>(have(you,tea)) & <>(have(you,coffee)))"],
    );
    has(
        "every employee may enter or wait",
        Config::FREE_FC,
        &[
            "(all x0:employee. <>((enter(x0) | wait(x0))))",
            "(all x0:employee. (<>(enter(x0)) & <>(wait(x0))))",
            "<>((all x0:employee. (enter(x0) | wait(x0))))",
        ],
    );
}

#[test]
fn modal_stays_above_negation() {
    assert_eq!(
        rs("John must not sleep", Config::FREE_FC),
        ["[](~(sleep(john)))"]
    );
    // Every ordering keeps the box above `not`.
    for r in rs("every employee must not enter", Config::FREE) {
        let (m, n) = (r.find("[]").unwrap(), r.find('~').unwrap());
        assert!(m < n, "{r}");
    }
}

#[test]
fn modal_and_quantifier_orderings() {
    has(
        "every man must love some woman",
        Config::FREE,
        &[
            "(all x0:man. []((some x2:woman. love(x0,x2))))",
            "[]((some x2:woman. (all x0:man. love(x0,x2))))",
            "(some x2:woman. (all x0:man. [](love(x0,x2))))",
        ],
    );
}

#[test]
fn clause_connectives_and_islands() {
    has(
        "if John sleeps then Mary waits",
        Config::FREE_FC,
        &["(sleep(john) -> wait(mary))"],
    );
    // `that`-clauses are islands: the embedded quantifier cannot scope out.
    assert_eq!(
        rs("John knows that every man sleeps", Config::FREE_FC),
        ["knows(john,(all x0:man. sleep(x0)))"]
    );
    has(
        "John sleeps or Mary waits",
        Config::FREE_FC,
        &["(sleep(john) | wait(mary))"],
    );
}

#[test]
fn core_notation_for_fatalism() {
    let got = readings_core("if God knows that you sin, you must sin", Config::FREE).unwrap();
    let know = "((knows : 'w -> 'e -> ('w -> bool) -> bool) (w0 : 'w) (god : 'e) \
                (\\v1 : 'w. (sin : 'w -> 'e -> bool) v1 (you : 'e)))";
    let acc = "(! v1 : 'w. (r : 'w -> 'w -> bool) (w0 : 'w) v1 ==>";
    assert!(got.contains(&format!("({know}) ==> ((! v1 : 'w. (r : 'w -> 'w -> bool) (w0 : 'w) v1 ==> ((sin : 'w -> 'e -> bool) v1 (you : 'e))))")));
    assert!(got.iter().any(|g| g.starts_with(acc)));
    for g in &got {
        let depth = g.chars().fold(0i32, |d, c| match c {
            '(' => d + 1,
            ')' => {
                assert!(d > 0, "{g}");
                d - 1
            }
            _ => d,
        });
        assert_eq!(depth, 0, "{g}");
    }
}

#[test]
fn out_of_fragment_input_is_rejected() {
    for bad in [
        "John",
        "every dog sleeps",
        "John did sleep not",
        "if John sleeps",
        "John knows Mary",
    ] {
        assert!(readings(bad, Config::FREE_FC).is_err(), "{bad}");
    }
}

#[test]
fn every_core_reading_parses_as_a_bool_term() {
    let l = canon_logic::Logic::new_classical().expect("logic");
    let mut total = 0;
    for e in CORPUS {
        for cfg in [Config::FREE_FC, Config::SURFACE_FC] {
            for g in readings_core(e.text, cfg).unwrap() {
                let t = l
                    .parse(&g)
                    .unwrap_or_else(|err| panic!("{:?}: {err:?}\n{g}", e.text));
                assert!(t.ty().is_bool(), "{}: {g}", e.text);
                total += 1;
            }
        }
    }
    assert_eq!(total, 78);
}
