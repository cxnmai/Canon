//! Checks of the T2 results (docs/theory/T2-tailoring.md). Expected values were
//! derived by hand from the definitions before the lab ran.

use canon_lab::t2::{self, Axiom, Principle};

use Axiom::{Exh, ExhCanon, Hi, HiCanon, Ri};
use Principle::{CanonPci, FailAll, PassAll, Pci};

fn expected(p: Principle) -> &'static [Axiom] {
    match p {
        PassAll => &[Exh, ExhCanon, Ri],
        FailAll => &[Hi, HiCanon, Ri],
        Pci => &[Exh, Hi, ExhCanon, HiCanon],
        CanonPci => &[Hi, ExhCanon, HiCanon, Ri],
    }
}

#[test]
fn sampled_axiom_matrix() {
    for ((p, a), holds) in t2::axiom_matrix() {
        assert_eq!(holds, expected(p).contains(&a), "{p:?} / {a:?}");
    }
}

#[test]
fn tailoring_impossibility_witness() {
    // Theorem 1: Exh + Hi + Ri is unsatisfiable. In the witness, Exh forces the
    // tailored maxim to pass, Hi forces the coarse one to fail, and Ri equates them.
    let (s, coarse, tailored) = t2::tailored_promise();
    assert!(s.well_formed(&coarse) && s.well_formed(&tailored));
    assert!(tailored.cover.is_subset(&coarse.cover));
    assert!(s.pci_fails(&coarse));
    assert!(!s.pci_fails(&tailored));
    // So no principle can satisfy all three on this one structure.
    for p in Principle::ALL {
        let exh = Exh.holds(p, &s);
        let hi = Hi.holds(p, &s);
        let ri = Ri.holds(p, &s);
        assert!(!(exh && hi && ri), "{p:?}");
    }
}

#[test]
fn canonical_description_repairs_tailoring() {
    let (s, coarse, tailored) = t2::tailored_promise();
    assert_eq!(s.canonical(&tailored), coarse);
    assert!(CanonPci.fails(&s, &tailored));
    assert!(CanonPci.fails(&s, &coarse));
}
