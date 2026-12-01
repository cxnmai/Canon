//! T2: maxim individuation ("tailoring"). See docs/theory/T2-tailoring.md.
//!
//! Situations are sets of weighted *atoms* (fine-grained circumstances). A
//! maxim covers a set of atoms `C`; a narrower `C' ⊆ C` is a redescription of
//! the same act tokens in `C'`. Universalizing a maxim makes its act universal
//! in `C` (compliance), and *practice acts* (like promising) stop working
//! everywhere once their universal misuse reaches a weight threshold.

use crate::sample::Rng;
use std::collections::BTreeSet;

pub type Atom = u8;

#[derive(Clone, Debug)]
pub struct Structure {
    pub atoms: Vec<(String, u32)>, // (name, weight = how often this circumstance occurs)
    pub acts: Vec<String>,
    pub ends: Vec<String>,
    /// (atom, act, end): the act realizes the end there in the actual world.
    pub eff0: BTreeSet<(Atom, u8, u8)>,
    /// (act, threshold): a practice act fails everywhere once universal adoption
    /// of a maxim using it covers at least `threshold` weight.
    pub practices: Vec<(u8, u32)>,
}

/// A maxim: in every atom of `cover`, do `act` in order to realize `end`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Maxim {
    pub cover: BTreeSet<Atom>,
    pub act: u8,
    pub end: u8,
}

impl Structure {
    pub fn weight(&self, cover: &BTreeSet<Atom>) -> u32 {
        cover.iter().map(|&a| self.atoms[a as usize].1).sum()
    }

    pub fn well_formed(&self, m: &Maxim) -> bool {
        !m.cover.is_empty()
            && m.cover
                .iter()
                .all(|&s| self.eff0.contains(&(s, m.act, m.end)))
    }

    /// Does the act still realize the end in atom `s` once `m` is a universal law?
    pub fn effective_under(&self, m: &Maxim, s: Atom) -> bool {
        let collapsed = self
            .practices
            .iter()
            .any(|&(act, threshold)| act == m.act && self.weight(&m.cover) >= threshold);
        !collapsed && self.eff0.contains(&(s, m.act, m.end))
    }

    /// Practical contradiction: some agent acting on `m` no longer realizes its end.
    pub fn pci_fails(&self, m: &Maxim) -> bool {
        m.cover.iter().any(|&s| !self.effective_under(m, s))
    }

    /// The canonical description: every atom where the act realizes the end in W0.
    /// It drops features that make no difference to the agent's means-end reason.
    pub fn canonical(&self, m: &Maxim) -> Maxim {
        Maxim {
            cover: (0..self.atoms.len() as Atom)
                .filter(|&s| self.eff0.contains(&(s, m.act, m.end)))
                .collect(),
            act: m.act,
            end: m.end,
        }
    }

    /// Every well-formed maxim (all nonempty covers, acts, ends).
    pub fn maxims(&self) -> Vec<Maxim> {
        let n = self.atoms.len();
        let mut out = Vec::new();
        for mask in 1u32..(1 << n) {
            let cover: BTreeSet<Atom> = (0..n as Atom).filter(|&s| mask & (1 << s) != 0).collect();
            for act in 0..self.acts.len() as u8 {
                for end in 0..self.ends.len() as u8 {
                    let m = Maxim {
                        cover: cover.clone(),
                        act,
                        end,
                    };
                    if self.well_formed(&m) {
                        out.push(m);
                    }
                }
            }
        }
        out
    }

    pub fn describe(&self, m: &Maxim) -> String {
        let cover: Vec<&str> = m
            .cover
            .iter()
            .map(|&s| self.atoms[s as usize].0.as_str())
            .collect();
        format!(
            "(in {{{}}}, {} for {})",
            cover.join(", "),
            self.acts[m.act as usize],
            self.ends[m.end as usize]
        )
    }
}

/// Principles on (structure, maxim) for T2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Principle {
    PassAll,
    FailAll,
    /// The practical-contradiction test on the description as given.
    Pci,
    /// Pci evaluated on the canonical description.
    CanonPci,
}

impl Principle {
    pub const ALL: [Principle; 4] = [
        Principle::PassAll,
        Principle::FailAll,
        Principle::Pci,
        Principle::CanonPci,
    ];

    pub fn fails(self, s: &Structure, m: &Maxim) -> bool {
        match self {
            Principle::PassAll => false,
            Principle::FailAll => true,
            Principle::Pci => s.pci_fails(m),
            Principle::CanonPci => s.pci_fails(&s.canonical(m)),
        }
    }
}

/// T2 axioms, checked on well-formed maxims.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Axiom {
    /// Exhaustion: if acting on `m` survives `m`'s own universalization, `m` passes.
    Exh,
    /// Hypothetical-imperative bridge: if it does not survive, `m` fails.
    Hi,
    /// Exh restricted to canonical descriptions.
    ExhCanon,
    /// Hi restricted to canonical descriptions.
    HiCanon,
    /// Redescription invariance: a maxim and any well-formed narrowing get the same verdict.
    Ri,
}

impl Axiom {
    pub const ALL: [Axiom; 5] = [
        Axiom::Exh,
        Axiom::Hi,
        Axiom::ExhCanon,
        Axiom::HiCanon,
        Axiom::Ri,
    ];

    /// Does `p` satisfy the axiom on every well-formed maxim of `s`?
    pub fn holds(self, p: Principle, s: &Structure) -> bool {
        let ms = s.maxims();
        let survives = |m: &Maxim| !s.pci_fails(m);
        let is_canon = |m: &Maxim| s.canonical(m) == *m;
        match self {
            Axiom::Exh => ms.iter().all(|m| !survives(m) || !p.fails(s, m)),
            Axiom::Hi => ms.iter().all(|m| survives(m) || p.fails(s, m)),
            Axiom::ExhCanon => ms
                .iter()
                .all(|m| !is_canon(m) || !survives(m) || !p.fails(s, m)),
            Axiom::HiCanon => ms
                .iter()
                .all(|m| !is_canon(m) || survives(m) || p.fails(s, m)),
            Axiom::Ri => ms.iter().all(|m| {
                ms.iter().all(|n| {
                    !(n.act == m.act && n.end == m.end && n.cover.is_subset(&m.cover))
                        || p.fails(s, n) == p.fails(s, m)
                })
            }),
        }
    }
}

/// The false-promise case with a tailored redescription. Atoms: the agent's own
/// circumstance today (weight 1) and everyone else's need (weight 99); promising
/// collapses once false promising covers weight ≥ 50.
pub fn tailored_promise() -> (Structure, Maxim, Maxim) {
    let s = Structure {
        atoms: vec![("me-today".into(), 1), ("others-in-need".into(), 99)],
        acts: vec!["FalsePromise".into()],
        ends: vec!["GetMoney".into()],
        eff0: [(0, 0, 0), (1, 0, 0)].into(),
        practices: vec![(0, 50)],
    };
    let coarse = Maxim {
        cover: [0, 1].into(),
        act: 0,
        end: 0,
    };
    let tailored = Maxim {
        cover: [0].into(),
        act: 0,
        end: 0,
    };
    (s, coarse, tailored)
}

/// Random threshold structures: 3 atoms, 2 acts (act 0 is a practice), 2 ends.
pub fn random_structure(rng: &mut Rng) -> Structure {
    let atoms = (0..3)
        .map(|i| (format!("s{i}"), 1 + (rng.next_u64() % 20) as u32))
        .collect();
    let mut eff0 = BTreeSet::new();
    for s in 0..3 {
        for a in 0..2 {
            for e in 0..2 {
                if rng.chance(55) {
                    eff0.insert((s, a, e));
                }
            }
        }
    }
    Structure {
        atoms,
        acts: vec!["a0".into(), "a1".into()],
        ends: vec!["e0".into(), "e1".into()],
        eff0,
        practices: vec![(0, 1 + (rng.next_u64() % 40) as u32)],
    }
}

pub const SEED: u64 = 0x0000_0000_7A11_0402;
pub const SAMPLES: usize = 500;

/// For each (principle, axiom): did the axiom hold on every sampled structure?
pub fn axiom_matrix() -> Vec<((Principle, Axiom), bool)> {
    let mut rng = Rng::new(SEED);
    let samples: Vec<Structure> = (0..SAMPLES).map(|_| random_structure(&mut rng)).collect();
    Principle::ALL
        .iter()
        .flat_map(|&p| Axiom::ALL.iter().map(move |&a| (p, a)))
        .map(|(p, a)| ((p, a), samples.iter().all(|s| a.holds(p, s))))
        .collect()
}
