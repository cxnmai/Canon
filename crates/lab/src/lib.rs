//! `canon-lab`: an exploratory, **untrusted** laboratory for the theory track.
//!
//! It evaluates candidate formalizations of Kant's universalizability test on
//! small finite *practical structures* and checks the propositions of
//! `docs/theory/T1-characterizing-the-ci.md` on concrete and sampled
//! structures. Nothing here is part of the trusted base: results are evidence
//! and countermodel candidates, to be re-proved by the kernel (M6–M7).
//!
//! Vocabulary (see the theory document for the definitions):
//! - a *maxim* is a triple (situation, act, end);
//! - a *world* says which acts are performable (`avail`) and which act
//!   realizes which end in which situation (`eff`);
//! - a *structure* has the actual world `W0` and, for each maxim `m` it
//!   evaluates, the world `Wm` in which `m` is a universal law;
//! - a *principle* maps (structure, maxim) to pass/fail.

pub mod analysis;
pub mod cnl_proto;
pub mod examples;
pub mod sample;
pub mod t2;
pub mod t6;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub type Id = u8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Maxim {
    pub sit: Id,
    pub act: Id,
    pub end: Id,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct World {
    pub avail: BTreeSet<(Id, Id)>,
    pub eff: BTreeSet<(Id, Id, Id)>,
}

impl World {
    pub fn available(&self, sit: Id, act: Id) -> bool {
        self.avail.contains(&(sit, act))
    }

    pub fn effective(&self, m: Maxim) -> bool {
        self.eff.contains(&(m.sit, m.act, m.end))
    }

    /// Some act realizes `end` in `sit`.
    pub fn achievable(&self, sit: Id, end: Id) -> bool {
        self.eff.iter().any(|&(s, _, e)| s == sit && e == end)
    }

    /// Axiom C (nature coherence): an act realizes an end only where it is performable.
    pub fn coherent(&self) -> bool {
        self.eff
            .iter()
            .all(|&(s, a, _)| self.avail.contains(&(s, a)))
    }

    /// Make `act` unperformable in `sit`; what it realized there is lost (keeps C).
    pub fn disable(&mut self, sit: Id, act: Id) {
        self.avail.remove(&(sit, act));
        self.eff.retain(|&(s, a, _)| (s, a) != (sit, act));
    }

    /// Make `act` performable in `sit`.
    pub fn enable(&mut self, sit: Id, act: Id) {
        self.avail.insert((sit, act));
    }

    /// Set whether `act` realizes `end` in `sit`; realizing implies performable (keeps C).
    pub fn set_effective(&mut self, sit: Id, act: Id, end: Id, on: bool) {
        if on {
            self.avail.insert((sit, act));
            self.eff.insert((sit, act, end));
        } else {
            self.eff.remove(&(sit, act, end));
        }
    }
}

/// A finite practical structure. `necessary` (ends every rational agent wills),
/// `natural` (natural purposes) and `desired` (contingent desires) are sets of ends.
#[derive(Clone, Debug)]
pub struct Structure {
    pub name: String,
    pub sits: Vec<String>,
    pub acts: Vec<String>,
    pub ends: Vec<String>,
    pub actual: World,
    pub laws: BTreeMap<Maxim, World>,
    pub necessary: BTreeSet<Id>,
    pub natural: BTreeSet<Id>,
    pub desired: BTreeSet<Id>,
}

/// Self-profile of a maxim: (performable in Wm, effective in Wm).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    TT,
    TF,
    FT,
    FF,
}

impl Structure {
    pub fn coherent(&self) -> bool {
        self.actual.coherent() && self.laws.values().all(World::coherent)
    }

    /// A maxim is well-formed when its act actually realizes its end (instrumental rationality in W0).
    pub fn well_formed(&self, m: Maxim) -> bool {
        self.actual.effective(m)
    }

    pub fn profile(&self, m: Maxim) -> Option<Profile> {
        let w = self.laws.get(&m)?;
        Some(match (w.available(m.sit, m.act), w.effective(m)) {
            (true, true) => Profile::TT,
            (true, false) => Profile::TF,
            (false, true) => Profile::FT,
            (false, false) => Profile::FF,
        })
    }

    /// Universal adoption (world `w`) removes every means to `end` in some situation where W0 had one.
    pub fn destroys(&self, w: &World, end: Id) -> bool {
        (0..self.sits.len()).any(|s| {
            let s = s as Id;
            self.actual.achievable(s, end) && !w.achievable(s, end)
        })
    }

    pub fn destroys_any(&self, w: &World, ends: &BTreeSet<Id>) -> bool {
        ends.iter().any(|&e| self.destroys(w, e))
    }

    /// Well-formed maxims that have a universalized world: the domain the axioms quantify over.
    pub fn evaluable(&self) -> Vec<Maxim> {
        self.laws
            .keys()
            .copied()
            .filter(|&m| self.well_formed(m))
            .collect()
    }

    pub fn maxim_name(&self, m: Maxim) -> String {
        format!(
            "({}, {}, {})",
            self.sits[m.sit as usize], self.acts[m.act as usize], self.ends[m.end as usize]
        )
    }

    /// Relabel situations, acts and ends: `perm.x[old] = new`.
    pub fn permute(&self, perm: &Perm) -> Structure {
        let map_world = |w: &World| World {
            avail: w
                .avail
                .iter()
                .map(|&(s, a)| (perm.sit[s as usize], perm.act[a as usize]))
                .collect(),
            eff: w
                .eff
                .iter()
                .map(|&(s, a, e)| {
                    (
                        perm.sit[s as usize],
                        perm.act[a as usize],
                        perm.end[e as usize],
                    )
                })
                .collect(),
        };
        let map_ends = |set: &BTreeSet<Id>| set.iter().map(|&e| perm.end[e as usize]).collect();
        let relabel = |names: &[String], p: &[Id]| {
            let mut out = names.to_vec();
            for (old, &new) in p.iter().enumerate() {
                out[new as usize] = names[old].clone();
            }
            out
        };
        Structure {
            name: self.name.clone(),
            sits: relabel(&self.sits, &perm.sit),
            acts: relabel(&self.acts, &perm.act),
            ends: relabel(&self.ends, &perm.end),
            actual: map_world(&self.actual),
            laws: self
                .laws
                .iter()
                .map(|(&m, w)| (perm.maxim(m), map_world(w)))
                .collect(),
            necessary: map_ends(&self.necessary),
            natural: map_ends(&self.natural),
            desired: map_ends(&self.desired),
        }
    }
}

/// A relabelling of situations, acts and ends (each a permutation: `x[old] = new`).
#[derive(Clone, Debug)]
pub struct Perm {
    pub sit: Vec<Id>,
    pub act: Vec<Id>,
    pub end: Vec<Id>,
}

impl Perm {
    pub fn maxim(&self, m: Maxim) -> Maxim {
        Maxim {
            sit: self.sit[m.sit as usize],
            act: self.act[m.act as usize],
            end: self.end[m.end as usize],
        }
    }
}

/// Candidate moral principles. All except `Heteronomy` read only the practical
/// structure (worlds, necessary and natural ends), never contingent desires.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Principle {
    /// Permit every maxim.
    PassAll,
    /// Forbid every maxim.
    FailAll,
    /// Logical contradiction: fail iff the act is unperformable under its own law.
    Lci,
    /// Practical contradiction: fail iff the act no longer realizes the end under its own law.
    Pci,
    /// Contradiction in will: fail iff universal adoption destroys every means to some necessary end.
    Cw,
    /// Teleological: fail iff universal adoption destroys every means to some natural purpose.
    Tci,
    /// Pci or Cw.
    PciCw,
    /// Pci or Cw or Tci.
    PciCwTci,
    /// Fail iff performable but ineffective under its own law (drops the impossibility clause).
    FailIfTf,
    /// Lci or Cw: Theorem 2's witness that Hi is independent.
    LciCw,
    /// FailIfTf or Cw: Theorem 2's witness that Imp is independent.
    FailIfTfCw,
    /// Fail iff universal adoption defeats some other actually-effective maxim (externalities).
    Harm,
    /// Fail iff universal adoption lowers the total number of effective (situation, act, end) triples.
    Agg,
    /// Fail iff the maxim's end is not contingently desired (a heteronomous principle).
    Heteronomy,
}

impl Principle {
    pub const ALL: [Principle; 14] = [
        Principle::PassAll,
        Principle::FailAll,
        Principle::Lci,
        Principle::Pci,
        Principle::Cw,
        Principle::Tci,
        Principle::PciCw,
        Principle::PciCwTci,
        Principle::FailIfTf,
        Principle::LciCw,
        Principle::FailIfTfCw,
        Principle::Harm,
        Principle::Agg,
        Principle::Heteronomy,
    ];

    /// `Some(true)` = the maxim fails; `None` = the structure has no universalized world for it.
    pub fn fails(self, s: &Structure, m: Maxim) -> Option<bool> {
        let w = s.laws.get(&m)?;
        let avail = w.available(m.sit, m.act);
        let own = w.effective(m);
        let cw = || s.destroys_any(w, &s.necessary);
        let tci = || s.destroys_any(w, &s.natural);
        Some(match self {
            Principle::PassAll => false,
            Principle::FailAll => true,
            Principle::Lci => !avail,
            Principle::Pci => !own,
            Principle::Cw => cw(),
            Principle::Tci => tci(),
            Principle::PciCw => !own || cw(),
            Principle::PciCwTci => !own || cw() || tci(),
            Principle::FailIfTf => avail && !own,
            Principle::LciCw => !avail || cw(),
            Principle::FailIfTfCw => (avail && !own) || cw(),
            Principle::Harm => s.actual.eff.iter().any(|&(a, b, c)| {
                (Maxim {
                    sit: a,
                    act: b,
                    end: c,
                }) != m
                    && !w.eff.contains(&(a, b, c))
            }),
            Principle::Agg => w.eff.len() < s.actual.eff.len(),
            Principle::Heteronomy => !s.desired.contains(&m.end),
        })
    }
}

impl fmt::Display for Principle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// Axioms a principle may satisfy (on a well-formed maxim of a coherent structure).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Axiom {
    /// Exhaustion: if the maxim is performable and effective under its own law, it passes.
    Exh,
    /// Hypothetical-imperative bridge: performable but ineffective under its own law ⇒ fail.
    Hi,
    /// Impossibility bridge: unperformable under its own law ⇒ fail.
    Imp,
    /// Exhaustion relative to necessary ends: profile TT and no necessary end destroyed ⇒ pass.
    ExhN,
    /// Necessary-end bridge: some necessary end destroyed ⇒ fail.
    HiN,
    /// Unconditionality: the verdict does not depend on contingent desires.
    Uc,
    /// Formality: the verdict is invariant under relabelling situations, acts and ends.
    Form,
}

impl Axiom {
    pub const ALL: [Axiom; 7] = [
        Axiom::Exh,
        Axiom::Hi,
        Axiom::Imp,
        Axiom::ExhN,
        Axiom::HiN,
        Axiom::Uc,
        Axiom::Form,
    ];

    /// Does `p` satisfy this axiom at (s, m)? `perms` are the relabellings used for `Form`.
    /// `m` must be evaluable in `s`.
    pub fn holds(self, p: Principle, s: &Structure, m: Maxim, perms: &[(Perm, Structure)]) -> bool {
        let fails = p.fails(s, m).expect("evaluable maxim");
        let w = &s.laws[&m];
        let profile = s.profile(m).expect("evaluable maxim");
        let nec_destroyed = s.destroys_any(w, &s.necessary);
        match self {
            Axiom::Exh => profile != Profile::TT || !fails,
            Axiom::Hi => profile != Profile::TF || fails,
            Axiom::Imp => profile != Profile::FF || fails,
            Axiom::ExhN => profile != Profile::TT || nec_destroyed || !fails,
            Axiom::HiN => !nec_destroyed || fails,
            Axiom::Uc => (0..1u32 << s.ends.len()).all(|mask| {
                let mut t = s.clone();
                t.desired = (0..s.ends.len())
                    .filter(|&e| mask & (1 << e) != 0)
                    .map(|e| e as Id)
                    .collect();
                p.fails(&t, m) == Some(fails)
            }),
            Axiom::Form => perms
                .iter()
                .all(|(perm, t)| p.fails(t, perm.maxim(m)) == Some(fails)),
        }
    }
}

/// An atomic fact of a structure, as seen from one maxim `m` under evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fact {
    ActualAvail(Id, Id),
    ActualEff(Id, Id, Id),
    LawAvail(Id, Id),
    LawEff(Id, Id, Id),
    Necessary(Id),
    Natural(Id),
}

impl Structure {
    pub fn fact_holds(&self, m: Maxim, f: Fact) -> bool {
        let w = &self.laws[&m];
        match f {
            Fact::ActualAvail(s, a) => self.actual.available(s, a),
            Fact::ActualEff(s, a, e) => self.actual.eff.contains(&(s, a, e)),
            Fact::LawAvail(s, a) => w.available(s, a),
            Fact::LawEff(s, a, e) => w.eff.contains(&(s, a, e)),
            Fact::Necessary(e) => self.necessary.contains(&e),
            Fact::Natural(e) => self.natural.contains(&e),
        }
    }

    /// Flip one fact, repairing axiom C (disabling an act drops what it realized;
    /// making an act effective makes it performable).
    pub fn flip(&self, m: Maxim, f: Fact) -> Structure {
        let mut t = self.clone();
        let on = !self.fact_holds(m, f);
        let toggle = |set: &mut BTreeSet<Id>, e: Id| {
            if !set.remove(&e) {
                set.insert(e);
            }
        };
        match f {
            Fact::ActualAvail(s, a) | Fact::LawAvail(s, a) => {
                let w = if matches!(f, Fact::ActualAvail(..)) {
                    &mut t.actual
                } else {
                    t.laws.get_mut(&m).expect("law world")
                };
                if on { w.enable(s, a) } else { w.disable(s, a) }
            }
            Fact::ActualEff(s, a, e) => t.actual.set_effective(s, a, e, on),
            Fact::LawEff(s, a, e) => t
                .laws
                .get_mut(&m)
                .expect("law world")
                .set_effective(s, a, e, on),
            Fact::Necessary(e) => toggle(&mut t.necessary, e),
            Fact::Natural(e) => toggle(&mut t.natural, e),
        }
        t
    }

    pub fn facts(&self) -> Vec<Fact> {
        let (ns, na, ne) = (self.sits.len(), self.acts.len(), self.ends.len());
        let mut out = Vec::new();
        for s in 0..ns {
            for a in 0..na {
                let (s, a) = (s as Id, a as Id);
                out.push(Fact::ActualAvail(s, a));
                out.push(Fact::LawAvail(s, a));
                for e in 0..ne {
                    out.push(Fact::ActualEff(s, a, e as Id));
                    out.push(Fact::LawEff(s, a, e as Id));
                }
            }
        }
        for e in 0..ne {
            out.push(Fact::Necessary(e as Id));
            out.push(Fact::Natural(e as Id));
        }
        out.sort();
        out
    }

    /// Single facts whose flip changes `p`'s verdict on `m`, keeping C and keeping
    /// `m` well-formed. This is single-fact sensitivity, not a minimal premise set:
    /// a verdict with redundant support has no critical fact.
    pub fn critical_facts(&self, m: Maxim, p: Principle) -> Vec<(Fact, bool)> {
        let base = p.fails(self, m);
        self.facts()
            .into_iter()
            .filter(|&f| {
                let t = self.flip(m, f);
                t.coherent() && t.well_formed(m) && p.fails(&t, m) != base
            })
            .map(|f| (f, self.fact_holds(m, f)))
            .collect()
    }

    pub fn fact_name(&self, f: Fact) -> String {
        let s = |i: Id| self.sits[i as usize].as_str();
        let a = |i: Id| self.acts[i as usize].as_str();
        let e = |i: Id| self.ends[i as usize].as_str();
        match f {
            Fact::ActualAvail(x, y) => format!("W0: {} performable in {}", a(y), s(x)),
            Fact::ActualEff(x, y, z) => format!("W0: {} realizes {} in {}", a(y), e(z), s(x)),
            Fact::LawAvail(x, y) => format!("Wm: {} performable in {}", a(y), s(x)),
            Fact::LawEff(x, y, z) => format!("Wm: {} realizes {} in {}", a(y), e(z), s(x)),
            Fact::Necessary(z) => format!("{} is a necessary end", e(z)),
            Fact::Natural(z) => format!("{} is a natural purpose", e(z)),
        }
    }
}
