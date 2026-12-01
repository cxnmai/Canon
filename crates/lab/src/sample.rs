//! Deterministic sampling of random coherent practical structures, and the
//! relabellings used to test `Axiom::Form`.

use crate::{Id, Maxim, Perm, Structure, World};
use std::collections::{BTreeMap, BTreeSet};

/// xorshift64*: small, deterministic, dependency-free.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// True with probability `percent`/100.
    pub fn chance(&mut self, percent: u64) -> bool {
        self.next_u64() % 100 < percent
    }
}

fn names(prefix: &str, n: usize) -> Vec<String> {
    (0..n).map(|i| format!("{prefix}{i}")).collect()
}

/// A random coherent structure with a universalized world for every maxim.
/// Each `Wm` is `W0` with each fact flipped with probability 25%, then repaired for axiom C.
pub fn random_structure(rng: &mut Rng, n_sit: usize, n_act: usize, n_end: usize) -> Structure {
    let mut actual = World::default();
    for s in 0..n_sit {
        for a in 0..n_act {
            let (s, a) = (s as Id, a as Id);
            if rng.chance(75) {
                actual.enable(s, a);
                for e in 0..n_end {
                    if rng.chance(45) {
                        actual.set_effective(s, a, e as Id, true);
                    }
                }
            }
        }
    }
    let mut laws = BTreeMap::new();
    for s in 0..n_sit {
        for a in 0..n_act {
            for e in 0..n_end {
                let m = Maxim {
                    sit: s as Id,
                    act: a as Id,
                    end: e as Id,
                };
                let mut w = actual.clone();
                for s2 in 0..n_sit {
                    for a2 in 0..n_act {
                        let (s2, a2) = (s2 as Id, a2 as Id);
                        if rng.chance(25) {
                            if w.available(s2, a2) {
                                w.disable(s2, a2);
                            } else {
                                w.enable(s2, a2);
                            }
                        }
                        for e2 in 0..n_end {
                            let e2 = e2 as Id;
                            if rng.chance(25) {
                                let on = !w.eff.contains(&(s2, a2, e2));
                                w.set_effective(s2, a2, e2, on);
                            }
                        }
                    }
                }
                laws.insert(m, w);
            }
        }
    }
    let subset = |rng: &mut Rng, percent: u64| -> BTreeSet<Id> {
        (0..n_end)
            .filter(|_| rng.chance(percent))
            .map(|e| e as Id)
            .collect()
    };
    let necessary = subset(rng, 35);
    let natural = subset(rng, 35);
    let desired = subset(rng, 50);
    Structure {
        name: "random".to_owned(),
        sits: names("s", n_sit),
        acts: names("a", n_act),
        ends: names("e", n_end),
        actual,
        laws,
        necessary,
        natural,
        desired,
    }
}

/// All permutations of `0..n`.
pub fn permutations(n: usize) -> Vec<Vec<Id>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for p in permutations(n - 1) {
        for i in 0..=p.len() {
            let mut q = p.clone();
            q.insert(i, (n - 1) as Id);
            out.push(q);
        }
    }
    out
}

/// Every relabelling of `s`, paired with the relabelled structure.
pub fn relabellings(s: &Structure) -> Vec<(Perm, Structure)> {
    let mut out = Vec::new();
    for sit in permutations(s.sits.len()) {
        for act in permutations(s.acts.len()) {
            for end in permutations(s.ends.len()) {
                let perm = Perm {
                    sit: sit.clone(),
                    act: act.clone(),
                    end,
                };
                let t = s.permute(&perm);
                out.push((perm, t));
            }
        }
    }
    out
}
