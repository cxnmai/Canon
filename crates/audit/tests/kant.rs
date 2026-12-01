//! The assumption audit on a Kant-shaped argument, end to end through the kernel.
//! Premises are over the sort *variable* `'maxim`, so models may instantiate it.

use canon_audit::{Necessity, consistency, countermodel, necessity};
use canon_kernel::{Term, Thm};
use canon_logic::Logic;

const HI: &str = "! m : 'maxim. ~ (passes : 'maxim -> bool) m ==> (forbidden : 'maxim -> bool) m";
const TRUST: &str = "~ (passes : 'maxim -> bool) (fp : 'maxim)";
const UNUSED: &str = "(someone_exists : bool)";
const CLAIM: &str = "(forbidden : 'maxim -> bool) (fp : 'maxim)";

fn setup() -> (Logic, Vec<Term>, Term) {
    let l = Logic::new_classical().unwrap();
    let premises = [HI, TRUST, UNUSED]
        .iter()
        .map(|s| l.parse(s).unwrap())
        .collect();
    let claim = l.parse(CLAIM).unwrap();
    (l, premises, claim)
}

fn certified(th: &Thm) -> bool {
    th.hyps().is_empty() && th.postulates().iter().all(|p| &**p == "EXCLUDED_MIDDLE")
}

#[test]
fn the_claim_follows_and_has_no_countermodel() {
    let (l, premises, claim) = setup();
    // Derivation in the kernel from exactly {Hi, Trust}.
    let fp = l.parse("(fp : 'maxim)").unwrap();
    let step = l.spec(&fp, &l.thy.assume(&premises[0]).unwrap()).unwrap();
    let th = l.mp(&step, &l.thy.assume(&premises[1]).unwrap()).unwrap();
    assert_eq!(th.concl(), &claim);
    assert_eq!(th.hyps().len(), 2);
    // Consistent with that: no model makes all premises true and the claim false.
    assert!(countermodel(&l, &premises, &claim).unwrap().is_none());
}

#[test]
fn necessity_is_certified_by_the_kernel() {
    let (l, premises, claim) = setup();
    let verdicts = necessity(&l, &premises, &claim).unwrap();
    for (i, v) in verdicts.iter().enumerate().take(2) {
        let Necessity::Needed(c) = v else {
            panic!("premise {i} should be needed")
        };
        // Every remaining premise is proved true under the model, the claim false.
        assert_eq!(c.premises.len(), 2);
        assert!(c.premises.iter().all(certified));
        let neg = c.negated_conclusion.as_ref().unwrap();
        assert!(certified(neg));
        assert!(l.print(neg.concl()).starts_with("~ "));
    }
    // The unused premise is not shown necessary.
    assert!(matches!(verdicts[2], Necessity::NotShownNecessary));
}

#[test]
fn consistency_witness_is_certified() {
    let (l, premises, _) = setup();
    let c = consistency(&l, &premises)
        .unwrap()
        .expect("the premises have a model");
    assert_eq!(c.premises.len(), 3);
    assert!(c.premises.iter().all(certified));
    assert!(c.negated_conclusion.is_none());
    assert!(!c.assignment.is_empty());
}

#[test]
fn negative_control_claim_does_not_follow_from_nothing() {
    let (l, _, claim) = setup();
    // With no premises the claim has a certified countermodel (ADR 0008 negative control).
    let c = countermodel(&l, &[], &claim)
        .unwrap()
        .expect("countermodel");
    assert!(certified(c.negated_conclusion.as_ref().unwrap()));
}
