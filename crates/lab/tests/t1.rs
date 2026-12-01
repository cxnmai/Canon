//! Checks of the T1 propositions (docs/theory/T1-characterizing-the-ci.md).
//! Expected values were derived by hand from the definitions before the lab ran.

use canon_lab::analysis;
use canon_lab::examples;
use canon_lab::{Axiom, Fact, Maxim, Principle, Profile, Structure, World};
use std::collections::{BTreeMap, BTreeSet};

use Axiom::{Exh, ExhN, Form, Hi, HiN, Imp, Uc};
use Principle::*;

/// Axioms each principle satisfies on every coherent structure (derived in T1 §4).
fn expected_satisfied(p: Principle) -> &'static [Axiom] {
    match p {
        PassAll => &[Exh, ExhN, Uc, Form],
        FailAll => &[Hi, Imp, HiN, Uc, Form],
        Lci => &[Exh, Imp, ExhN, Uc, Form],
        Pci => &[Exh, Hi, Imp, ExhN, Uc, Form],
        Cw => &[ExhN, HiN, Uc, Form],
        Tci => &[Uc, Form],
        PciCw => &[Hi, Imp, ExhN, HiN, Uc, Form],
        PciCwTci => &[Hi, Imp, HiN, Uc, Form],
        FailIfTf => &[Exh, Hi, ExhN, Uc, Form],
        LciCw => &[Imp, ExhN, HiN, Uc, Form],
        FailIfTfCw => &[Hi, ExhN, HiN, Uc, Form],
        Harm | Agg => &[Uc, Form],
        Heteronomy => &[Form],
    }
}

#[test]
fn sampled_axiom_matrix_characterizations_and_underdetermination() {
    let r = analysis::run();
    for p in Principle::ALL {
        for a in Axiom::ALL {
            assert_eq!(
                r.satisfies[&(p, a)],
                expected_satisfied(p).contains(&a),
                "{p} / {a:?}"
            );
        }
    }
    // Theorem 1 and Theorem 2: the axiom sets single out Pci and PciCw.
    assert_eq!(r.satisfying(&[Exh, Hi, Imp]), vec![Pci]);
    assert_eq!(r.satisfying(&[ExhN, Hi, Imp, HiN]), vec![PciCw]);
    // Independence: dropping any one axiom admits the named witness (and it violates the dropped one).
    let t1 = [Exh, Hi, Imp];
    let t2 = [ExhN, Hi, Imp, HiN];
    for (axioms, witnesses) in [
        (&t1[..], &[FailAll, Lci, FailIfTf][..]),
        (&t2[..], &[FailAll, LciCw, FailIfTfCw, Pci][..]),
    ] {
        for (dropped, &w) in axioms.iter().zip(witnesses) {
            for &a in axioms {
                assert_eq!(r.satisfies[&(w, a)], a != *dropped, "{w} / {a:?}");
            }
        }
    }
    // Proposition 1: Uc + Form leave 13 pairwise-distinct principles.
    let uc_form = r.satisfying(&[Uc, Form]);
    assert_eq!(uc_form.len(), 13);
    for (i, &p) in uc_form.iter().enumerate() {
        for &q in &uc_form[i + 1..] {
            assert!(
                r.distinct.contains(&(p.min(q), p.max(q))),
                "{p} = {q} on samples"
            );
        }
    }
    // Proposition 3 under axiom C.
    assert!(r.lci_implies_pci);
}

#[test]
fn example_verdicts() {
    let expected: BTreeMap<&str, [bool; 8]> = [
        //                                    Lci    Pci    Cw     Tci    PciCw  +Tci   Harm  Agg
        (
            "suicide",
            [false, false, false, true, false, true, true, true],
        ),
        (
            "false promise",
            [false, true, false, false, true, true, true, true],
        ),
        (
            "false promise (practice collapses)",
            [true, true, false, false, true, true, true, true],
        ),
        (
            "talents",
            [false, false, true, false, true, true, true, true],
        ),
        (
            "beneficence",
            [false, false, true, false, true, true, true, true],
        ),
        (
            "loud music",
            [false, false, false, false, false, false, true, true],
        ),
        (
            "tennis",
            [false, true, false, false, true, true, true, true],
        ),
    ]
    .into_iter()
    .collect();
    let order = [Lci, Pci, Cw, Tci, PciCw, PciCwTci, Harm, Agg];
    for ex in examples::all() {
        let s = &ex.structure;
        let got: Vec<bool> = order
            .iter()
            .map(|p| p.fails(s, ex.maxim).expect("evaluable"))
            .collect();
        assert_eq!(got, expected[s.name.as_str()], "{}", s.name);
        // Kant's textual verdicts are reproduced by PciCwTci (and only together with Tci for suicide).
        if let Some(k) = ex.kant_says_fails {
            assert_eq!(PciCwTci.fails(s, ex.maxim), Some(k), "{}", s.name);
        }
    }
}

#[test]
fn lci_without_axiom_c_can_fail_where_pci_passes() {
    // Profile FT: unperformable yet "effective" in Wm, possible only if axiom C is dropped.
    let m = Maxim {
        sit: 0,
        act: 0,
        end: 0,
    };
    let actual = World {
        avail: [(0, 0)].into(),
        eff: [(0, 0, 0)].into(),
    };
    let law = World {
        avail: BTreeSet::new(),
        eff: [(0, 0, 0)].into(),
    };
    let s = Structure {
        name: "no axiom C".into(),
        sits: vec!["c".into()],
        acts: vec!["a".into()],
        ends: vec!["e".into()],
        actual,
        laws: [(m, law)].into(),
        necessary: BTreeSet::new(),
        natural: BTreeSet::new(),
        desired: BTreeSet::new(),
    };
    assert!(!s.coherent());
    assert_eq!(s.profile(m), Some(Profile::FT));
    assert_eq!(Lci.fails(&s, m), Some(true));
    assert_eq!(Pci.fails(&s, m), Some(false));
}

#[test]
fn exhaustion_is_inconsistent_with_contradiction_in_will() {
    // Proposition 4: the beneficence maxim survives its own law (TT) yet fails Cw.
    let ex = examples::beneficence();
    let s = &ex.structure;
    assert_eq!(s.profile(ex.maxim), Some(Profile::TT));
    assert_eq!(Cw.fails(s, ex.maxim), Some(true));
    assert!(!Exh.holds(PciCw, s, ex.maxim, &[]));
}

#[test]
fn imperfect_duty_verdicts_depend_on_the_necessary_end_vocabulary() {
    // Proposition 5: the same worlds with an empty necessary-end set flip PciCw on
    // talents and beneficence, while every principle that ignores `necessary` is unchanged.
    for ex in [examples::talents(), examples::beneficence()] {
        let s = &ex.structure;
        let mut t = s.clone();
        t.necessary.clear();
        assert_eq!(PciCw.fails(s, ex.maxim), Some(true));
        assert_eq!(PciCw.fails(&t, ex.maxim), Some(false));
        for p in [
            PassAll, FailAll, Lci, Pci, Tci, FailIfTf, Harm, Agg, Heteronomy,
        ] {
            assert_eq!(p.fails(s, ex.maxim), p.fails(&t, ex.maxim), "{p}");
        }
    }
}

#[test]
fn critical_facts_name_the_empirical_premise() {
    let ex = examples::false_promise();
    let s = &ex.structure;
    let m = ex.maxim;
    let law_eff = Fact::LawEff(m.sit, m.act, m.end);
    assert_eq!(s.critical_facts(m, Pci), vec![(law_eff, false)]);
    // Under Lci, the verdict instead rests on whether promising stays performable.
    let lci: Vec<Fact> = s
        .critical_facts(m, Lci)
        .into_iter()
        .map(|(f, _)| f)
        .collect();
    assert_eq!(lci, vec![Fact::LawAvail(m.sit, m.act)]);
}
