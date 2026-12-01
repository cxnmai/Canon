//! Rules for ?, \/, ~ and F. Each test checks the exact conclusion and the
//! exact hypothesis set, since premise tracking is the point of the system.

use canon_kernel::Thm;
use canon_logic::Logic;

fn logic() -> Logic {
    Logic::new().expect("bool theory builds")
}

fn show(l: &Logic, th: &Thm) -> (String, Vec<String>) {
    let mut hyps: Vec<String> = th.hyps().iter().map(|h| l.print(h)).collect();
    hyps.sort();
    (l.print(th.concl()), hyps)
}

#[test]
fn exists_introduction_and_choose() {
    let l = logic();
    let ex = l.parse("? x : bool. x").unwrap();
    let th = l.exists(&ex, &l.parse("T").unwrap(), l.truth()).unwrap();
    assert_eq!(show(&l, &th), ("? x : bool. x".into(), vec![]));
    // From {? x. x} and {v} ⊢ T, conclude {? x. x} ⊢ T: v is discharged.
    let v = l.parse("(v : bool)").unwrap();
    let v_t = l
        .conjunct2(&l.conj(&l.thy.assume(&v).unwrap(), l.truth()).unwrap())
        .unwrap();
    let got = l.choose(&v, &l.thy.assume(&ex).unwrap(), &v_t).unwrap();
    assert_eq!(show(&l, &got), ("T".into(), vec!["? x : bool. x".into()]));
}

#[test]
fn disjunction_is_commutative() {
    let l = logic();
    let (p, q) = (
        l.parse("(p : bool)").unwrap(),
        l.parse("(q : bool)").unwrap(),
    );
    let or = l.parse("(p : bool) \\/ (q : bool)").unwrap();
    let left = l.disj2(&q, &l.thy.assume(&p).unwrap()).unwrap(); // {p} ⊢ q \/ p
    let right = l.disj1(&l.thy.assume(&q).unwrap(), &p).unwrap(); // {q} ⊢ q \/ p
    assert_eq!(show(&l, &left).0, "(q : bool) \\/ (p : bool)");
    let got = l
        .disj_cases(&l.thy.assume(&or).unwrap(), &left, &right)
        .unwrap();
    assert_eq!(
        show(&l, &got),
        (
            "(q : bool) \\/ (p : bool)".into(),
            vec!["(p : bool) \\/ (q : bool)".into()]
        )
    );
}

#[test]
fn negation_and_ex_falso() {
    let l = logic();
    let p = l.parse("(p : bool)").unwrap();
    let not_p = l.parse("~ (p : bool)").unwrap();
    // {~p, p} ⊢ F
    let f = l
        .mp(
            &l.not_elim(&l.thy.assume(&not_p).unwrap()).unwrap(),
            &l.thy.assume(&p).unwrap(),
        )
        .unwrap();
    assert_eq!(
        show(&l, &f),
        ("F".into(), vec!["(p : bool)".into(), "~ (p : bool)".into()])
    );
    // ...hence anything, with the same premises.
    let q = l.contr(&l.parse("(q : bool)").unwrap(), &f).unwrap();
    assert_eq!(show(&l, &q).0, "(q : bool)");
    assert_eq!(q.hyps().len(), 2);
    // not_intro and not_elim are inverse.
    let imp = l.parse("(p : bool) ==> F").unwrap();
    let np = l.not_intro(&l.thy.assume(&imp).unwrap()).unwrap();
    assert_eq!(show(&l, &np).0, "~ (p : bool)");
    assert_eq!(show(&l, &l.not_elim(&np).unwrap()).0, "(p : bool) ==> F");
}
