//! Bridge premises: certified hidden-assumption candidates (X11).

use canon_audit::bridges::bridges;
use canon_kernel::Term;
use canon_logic::Logic;

fn run(l: &mut Logic, premises: &[&str], goal: &str) -> Vec<Vec<Term>> {
    let ps: Vec<Term> = premises.iter().map(|p| l.parse(p).unwrap()).collect();
    let g = l.parse(goal).unwrap();
    bridges(l, &ps, &g, 3, 3)
        .unwrap()
        .into_iter()
        .map(|b| b.assumptions)
        .collect()
}

/// Refuting a theory needs all its auxiliaries (Duhem–Quine): the pair that
/// uses the stated prediction ranks above `n ==> o`, which bypasses it.
#[test]
fn duhem_quine_auxiliaries_first() {
    let mut l = Logic::new_classical().unwrap();
    let got = run(
        &mut l,
        &[
            "(n : bool) /\\ (a1 : bool) /\\ (a2 : bool) ==> (o : bool)",
            "~ (o : bool)",
        ],
        "~ (n : bool)",
    );
    let pair = vec![
        l.parse("(a1 : bool)").unwrap(),
        l.parse("(a2 : bool)").unwrap(),
    ];
    assert_eq!(got.first(), Some(&pair), "{got:?}");
    assert!(got.contains(&vec![l.parse("(n : bool) ==> (o : bool)").unwrap()]));
}

/// The closed-world half of an exception completes the stated rule; it must
/// rank above `abode ==> brit`, which makes the rule redundant.
#[test]
fn statute_closed_world_first() {
    let mut l = Logic::new_classical().unwrap();
    let got = run(
        &mut l,
        &[
            "! x : 'p. (abode : 'p -> bool) x /\\ ~ (excl : 'p -> bool) x ==> (brit : 'p -> bool) x",
            "! x : 'p. (cp : 'p -> bool) x ==> (excl : 'p -> bool) x",
            "(abode : 'p -> bool) (dana : 'p)",
            "~ (cp : 'p -> bool) (dana : 'p)",
        ],
        "(brit : 'p -> bool) (dana : 'p)",
    );
    let closed = l
        .parse("! x : 'p. (excl : 'p -> bool) x ==> (cp : 'p -> bool) x")
        .unwrap();
    assert_eq!(got.first(), Some(&vec![closed]), "{got:?}");
}

/// A candidate that makes the claim follow only by contradicting a premise
/// is rejected: it has no model.
#[test]
fn vacuous_bridge_rejected() {
    let mut l = Logic::new_classical().unwrap();
    let got = run(&mut l, &["(a : bool)"], "(b : bool)");
    let contra = vec![l.parse("~ (a : bool)").unwrap()];
    assert!(!got.contains(&contra), "{got:?}");
    assert!(
        got.contains(&vec![l.parse("(a : bool) ==> (b : bool)").unwrap()]),
        "{got:?}"
    );
}
