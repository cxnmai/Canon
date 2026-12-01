//! Sampling-based checks used by the report and the tests.

use crate::sample::{Rng, random_structure, relabellings};
use crate::{Axiom, Principle, Structure};
use std::collections::{BTreeMap, BTreeSet};

/// Sampling parameters. Fixed so every run reproduces the same table.
pub const SEED: u64 = 0x05EE_DCA7_E601_1CA1;
pub const SAMPLES: usize = 400;
pub const SHAPE: (usize, usize, usize) = (2, 2, 3);

pub struct Sampled {
    /// For each (principle, axiom): did the axiom hold on every evaluable maxim of every sample?
    pub satisfies: BTreeMap<(Principle, Axiom), bool>,
    /// Unordered pairs of principles that disagree on some evaluable maxim of some sample.
    pub distinct: BTreeSet<(Principle, Principle)>,
    /// Number of (structure, maxim) points evaluated.
    pub points: usize,
    /// Did Lci-failure imply Pci-failure at every point? (Prop. 3 under axiom C.)
    pub lci_implies_pci: bool,
}

pub fn samples() -> Vec<Structure> {
    let mut rng = Rng::new(SEED);
    let (a, b, c) = SHAPE;
    (0..SAMPLES)
        .map(|_| random_structure(&mut rng, a, b, c))
        .collect()
}

pub fn run() -> Sampled {
    let mut satisfies: BTreeMap<(Principle, Axiom), bool> = Principle::ALL
        .iter()
        .flat_map(|&p| Axiom::ALL.iter().map(move |&a| ((p, a), true)))
        .collect();
    let mut distinct = BTreeSet::new();
    let mut points = 0;
    let mut lci_implies_pci = true;
    for s in samples() {
        assert!(s.coherent());
        let perms = relabellings(&s);
        for m in s.evaluable() {
            points += 1;
            for &p in &Principle::ALL {
                for &a in &Axiom::ALL {
                    let entry = satisfies.get_mut(&(p, a)).expect("initialized");
                    if *entry && !a.holds(p, &s, m, &perms) {
                        *entry = false;
                    }
                }
            }
            let verdicts: Vec<bool> = Principle::ALL
                .iter()
                .map(|p| p.fails(&s, m).expect("evaluable"))
                .collect();
            for (i, &p) in Principle::ALL.iter().enumerate() {
                for (j, &q) in Principle::ALL.iter().enumerate().skip(i + 1) {
                    if verdicts[i] != verdicts[j] {
                        distinct.insert((p, q));
                    }
                }
            }
            if Principle::Lci.fails(&s, m) == Some(true)
                && Principle::Pci.fails(&s, m) == Some(false)
            {
                lci_implies_pci = false;
            }
        }
    }
    Sampled {
        satisfies,
        distinct,
        points,
        lci_implies_pci,
    }
}

impl Sampled {
    /// Principles in `ALL` that satisfied every axiom in `axioms` on all samples.
    pub fn satisfying(&self, axioms: &[Axiom]) -> Vec<Principle> {
        Principle::ALL
            .iter()
            .copied()
            .filter(|&p| axioms.iter().all(|&a| self.satisfies[&(p, a)]))
            .collect()
    }
}
