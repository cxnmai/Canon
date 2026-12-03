//! T6: computer-aided search for impossibility theorems about universalization
//! tests (docs/theory/T6-axiomatic-landscape.md).
//!
//! Method (Tang–Lin; Geist–Endriss; Brandt–Geist): fix a finite universe of
//! practical structures. A *principle* is an arbitrary assignment of
//! pass/fail to every well-formed maxim of every structure in the universe:
//! one SAT variable per (structure, maxim). Each axiom compiles to clauses,
//! each guarded by a selector literal for that axiom and one for every
//! structure the clause mentions. Then:
//! - a satisfiable axiom set comes with a witness principle;
//! - an unsatisfiable one is an impossibility on this universe. The axioms are
//!   universally quantified over structures, so it holds on *every* class of
//!   structures that contains the structures its clauses mention (the base case).
//!
//! Untrusted: results are checked by re-solving, and base cases are small
//! enough to be re-proved in the kernel (M6).

// Atoms, acts and ends are indices into several parallel tables at once.
#![allow(clippy::needless_range_loop)]

use std::collections::{BTreeMap, HashMap};
use varisat::{ExtendFormula, Lit, Solver, Var};

/// A practical structure (T1 §2 with T2's practices).
///
/// Atoms are fine-grained circumstances with weights (how often they occur).
/// `eff0[(s, a, e)]`: act `a` realizes end `e` in atom `s` in the actual world.
/// A *practice* act has a collapse threshold: once the atoms whose law is that
/// act weigh at least the threshold, the act realizes nothing anywhere (4:422).
/// In an atom whose law is `a`, nobody performs any other act (M-comply), so
/// ends realized only by other acts there are lost. `nec`: ends every rational
/// agent necessarily has (4:415.32), the material of the contradiction-in-will test.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Structure {
    pub weights: Vec<u32>,
    pub acts: usize,
    pub ends: usize,
    pub threshold: Vec<Option<u32>>,
    pub eff0: Vec<bool>,
    pub nec: Vec<bool>,
}

/// "In the circumstances `cover` (a set of atoms), do `act` in order to realize `end`."
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Maxim {
    pub cover: u8,
    pub act: usize,
    pub end: usize,
}

impl Maxim {
    pub fn atoms(self) -> impl Iterator<Item = usize> {
        (0..8).filter(move |s| self.cover >> s & 1 == 1)
    }
}

/// Efficacy in a world, indexed like `eff0`.
pub type World = Vec<bool>;

impl Structure {
    pub fn atoms(&self) -> usize {
        self.weights.len()
    }

    fn idx(&self, s: usize, a: usize, e: usize) -> usize {
        (s * self.acts + a) * self.ends + e
    }

    pub fn eff0(&self, s: usize, a: usize, e: usize) -> bool {
        self.eff0[self.idx(s, a, e)]
    }

    pub fn well_formed(&self, m: Maxim) -> bool {
        m.cover != 0
            && m.atoms()
                .all(|s| s < self.atoms() && self.eff0(s, m.act, m.end))
    }

    /// All well-formed maxims, in a fixed order.
    pub fn maxims(&self) -> Vec<Maxim> {
        let mut out = Vec::new();
        for cover in 1..(1u8 << self.atoms()) {
            for act in 0..self.acts {
                for end in 0..self.ends {
                    let m = Maxim { cover, act, end };
                    if self.well_formed(m) {
                        out.push(m);
                    }
                }
            }
        }
        out
    }

    /// The world in which all of `ms` are universal laws together, or `None`
    /// if two of them prescribe different acts in the same circumstance.
    pub fn universalize(&self, ms: &[Maxim]) -> Option<World> {
        let n = self.atoms();
        let mut law: Vec<Option<usize>> = vec![None; n];
        for m in ms {
            for s in m.atoms() {
                match law[s] {
                    Some(b) if b != m.act => return None,
                    _ => law[s] = Some(m.act),
                }
            }
        }
        let mut load = vec![0u32; self.acts];
        for (s, l) in law.iter().enumerate() {
            if let Some(a) = l {
                load[*a] += self.weights[s];
            }
        }
        let collapsed: Vec<bool> = (0..self.acts)
            .map(|a| self.threshold[a].is_some_and(|t| load[a] >= t))
            .collect();
        let mut w = self.eff0.clone();
        for s in 0..n {
            for b in 0..self.acts {
                let crowded = law[s].is_some_and(|a| a != b);
                if collapsed[b] || crowded {
                    for e in 0..self.ends {
                        let i = self.idx(s, b, e);
                        w[i] = false;
                    }
                }
            }
        }
        Some(w)
    }

    pub fn realized(&self, w: &World, s: usize, a: usize, e: usize) -> bool {
        w[self.idx(s, a, e)]
    }

    /// Acting on `m` still achieves its end in every circumstance it covers.
    pub fn survives(&self, w: &World, m: Maxim) -> bool {
        m.atoms().all(|s| self.realized(w, s, m.act, m.end))
    }

    /// Acting on `m` achieves its end in none of the circumstances it covers.
    pub fn defeated(&self, w: &World, m: Maxim) -> bool {
        m.atoms().all(|s| !self.realized(w, s, m.act, m.end))
    }

    /// Some necessary end that some act realizes somewhere in `W0` is realized nowhere there in `w`.
    pub fn destroys_nec(&self, w: &World) -> bool {
        (0..self.ends).filter(|&n| self.nec[n]).any(|n| {
            (0..self.atoms()).any(|s| {
                (0..self.acts).any(|b| self.eff0(s, b, n))
                    && !(0..self.acts).any(|b| self.realized(w, s, b, n))
            })
        })
    }

    /// Apply a relabelling (`pa[s]`, `pb[a]`, `pe[e]` are the new names).
    pub fn relabel(&self, pa: &[usize], pb: &[usize], pe: &[usize]) -> Structure {
        let mut t = self.clone();
        for s in 0..self.atoms() {
            t.weights[pa[s]] = self.weights[s];
            for a in 0..self.acts {
                for e in 0..self.ends {
                    let i = t.idx(pa[s], pb[a], pe[e]);
                    t.eff0[i] = self.eff0(s, a, e);
                }
            }
        }
        for a in 0..self.acts {
            t.threshold[pb[a]] = self.threshold[a];
        }
        for e in 0..self.ends {
            t.nec[pe[e]] = self.nec[e];
        }
        t
    }
}

pub fn relabel_maxim(m: Maxim, pa: &[usize], pb: &[usize], pe: &[usize]) -> Maxim {
    Maxim {
        cover: m.atoms().map(|s| 1u8 << pa[s]).sum(),
        act: pb[m.act],
        end: pe[m.end],
    }
}

fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for p in permutations(n - 1) {
        for i in 0..n {
            let mut q = p.clone();
            q.insert(i, n - 1);
            out.push(q);
        }
    }
    out
}

/// Generation bounds for a universe of structures.
#[derive(Clone, Debug)]
pub struct Bounds {
    pub atoms: Vec<usize>,
    pub acts: Vec<usize>,
    pub ends: Vec<usize>,
    pub weights: Vec<u32>,
    /// Allowed thresholds for practices (`None` = not a practice).
    pub thresholds: Vec<Option<u32>>,
    pub nec: bool,
}

/// Every structure within the bounds (closed under relabelling by construction).
pub fn generate(b: &Bounds) -> Vec<Structure> {
    fn product<T: Clone>(choices: &[T], n: usize) -> Vec<Vec<T>> {
        let mut out = vec![Vec::new()];
        for _ in 0..n {
            out = out
                .into_iter()
                .flat_map(|p| {
                    choices.iter().map(move |c| {
                        let mut q = p.clone();
                        q.push(c.clone());
                        q
                    })
                })
                .collect();
        }
        out
    }
    let mut out = Vec::new();
    for &n in &b.atoms {
        for &acts in &b.acts {
            for &ends in &b.ends {
                let cells = n * acts * ends;
                let necs = if b.nec {
                    product(&[false, true], ends)
                } else {
                    vec![vec![false; ends]]
                };
                for weights in product(&b.weights, n) {
                    for threshold in product(&b.thresholds, acts) {
                        for bits in 0u32..(1 << cells) {
                            let eff0: Vec<bool> = (0..cells).map(|i| bits >> i & 1 == 1).collect();
                            for nec in &necs {
                                out.push(Structure {
                                    weights: weights.clone(),
                                    acts,
                                    ends,
                                    threshold: threshold.clone(),
                                    eff0: eff0.clone(),
                                    nec: nec.clone(),
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

// ---- axioms ----

/// The axiom library. Each axiom is universally quantified over structures
/// and maxims; desiderata (`Desideratum`) are adequacy conditions on a test,
/// stated as properties to be achieved, never as premises (ADR 0009).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Axiom {
    /// Survives universalization ⇒ pass (T1 Exh).
    Exh,
    /// Does not survive ⇒ fail (T1 Hi).
    Hi,
    /// Universalization changes nothing at all ⇒ pass.
    WeakExh,
    /// Universalization defeats the maxim's end in every circumstance it covers ⇒ fail.
    WeakHi,
    /// Universalization destroys a necessary end ⇒ fail (T1 HiN).
    HiN,
    /// Survives and destroys no necessary end ⇒ pass (T1 ExhN).
    ExhN,
    /// A narrowing gets the same verdict (T2 Ri).
    Ri,
    /// A permitted maxim's narrowings are permitted.
    NarrowPermit,
    /// If a narrowing is permitted, so is the broader maxim.
    BroadPermit,
    /// Invariance under relabelling atoms, acts and ends.
    Form,
    /// The verdict depends only on the maxim and on the actual and universalized worlds.
    WorldDep,
    /// As WorldDep, but also blind to which ends are necessary (strict Voc).
    WorldDepVoc,
    /// Any two permitted maxims that each survive alone, and that prescribe no
    /// conflicting acts in a shared circumstance, can be universal laws together
    /// with both still surviving (4:436: maxims harmonize into a possible kingdom
    /// of ends). Pairs with conflicting acts are unconstrained: two permissions
    /// are not two laws that must hold at once.
    Compossible,
    /// Desideratum: some maxim fails somewhere.
    SomeFail,
    /// Desideratum: some maxim passes somewhere.
    SomePass,
}

impl Axiom {
    pub const ALL: [Axiom; 15] = [
        Axiom::Exh,
        Axiom::Hi,
        Axiom::WeakExh,
        Axiom::WeakHi,
        Axiom::HiN,
        Axiom::ExhN,
        Axiom::Ri,
        Axiom::NarrowPermit,
        Axiom::BroadPermit,
        Axiom::Form,
        Axiom::WorldDep,
        Axiom::WorldDepVoc,
        Axiom::Compossible,
        Axiom::SomeFail,
        Axiom::SomePass,
    ];
}

/// One guarded clause: `lits` over pass-variables, tagged with its axiom and structures.
#[derive(Clone, Debug)]
pub struct Clause {
    pub lits: Vec<Lit>,
    pub axiom: Axiom,
    pub structs: Vec<usize>,
}

/// A universe with its variables and compiled axioms.
pub struct Problem {
    pub universe: Vec<Structure>,
    pub maxims: Vec<Vec<Maxim>>,
    /// First variable index of each structure's maxims.
    base: Vec<usize>,
    pub nvars: usize,
    pub clauses: Vec<Clause>,
    pub axioms: Vec<Axiom>,
}

impl Problem {
    /// The literal "principle passes maxim `j` of structure `i`".
    pub fn pass(&self, i: usize, j: usize) -> Lit {
        Lit::from_var(Var::from_index(self.base[i] + j), true)
    }

    pub fn locate(&self, v: usize) -> (usize, usize) {
        let i = self.base.partition_point(|&b| b <= v) - 1;
        (i, v - self.base[i])
    }

    pub fn new(universe: Vec<Structure>, axioms: &[Axiom]) -> Problem {
        let maxims: Vec<Vec<Maxim>> = universe.iter().map(|s| s.maxims()).collect();
        let mut base = Vec::with_capacity(universe.len());
        let mut n = 0;
        for ms in &maxims {
            base.push(n);
            n += ms.len();
        }
        let mut p = Problem {
            universe,
            maxims,
            base,
            nvars: n,
            clauses: Vec::new(),
            axioms: axioms.to_vec(),
        };
        for &ax in axioms {
            p.compile(ax);
        }
        p
    }

    fn add(&mut self, axiom: Axiom, lits: Vec<Lit>, mut structs: Vec<usize>) {
        structs.sort_unstable();
        structs.dedup();
        self.clauses.push(Clause {
            lits,
            axiom,
            structs,
        });
    }

    fn compile(&mut self, ax: Axiom) {
        let nstructs = self.universe.len();
        match ax {
            Axiom::Exh | Axiom::Hi | Axiom::WeakExh | Axiom::WeakHi | Axiom::HiN | Axiom::ExhN => {
                for i in 0..nstructs {
                    let s = &self.universe[i];
                    let mut units = Vec::new();
                    for (j, &m) in self.maxims[i].iter().enumerate() {
                        let w = s
                            .universalize(&[m])
                            .expect("a single maxim is a consistent law");
                        let verdict = match ax {
                            Axiom::Exh => s.survives(&w, m).then_some(true),
                            Axiom::Hi => (!s.survives(&w, m)).then_some(false),
                            Axiom::WeakExh => (w == s.eff0).then_some(true),
                            Axiom::WeakHi => s.defeated(&w, m).then_some(false),
                            Axiom::HiN => s.destroys_nec(&w).then_some(false),
                            Axiom::ExhN => {
                                (s.survives(&w, m) && !s.destroys_nec(&w)).then_some(true)
                            }
                            _ => unreachable!(),
                        };
                        if let Some(v) = verdict {
                            units.push((j, v));
                        }
                    }
                    for (j, v) in units {
                        let l = self.pass(i, j);
                        self.add(ax, vec![if v { l } else { !l }], vec![i]);
                    }
                }
            }
            Axiom::Ri | Axiom::NarrowPermit | Axiom::BroadPermit => {
                for i in 0..nstructs {
                    let ms = self.maxims[i].clone();
                    for (j, m) in ms.iter().enumerate() {
                        for (k, n) in ms.iter().enumerate() {
                            // n strictly narrows m: same act and end, cover ⊂.
                            if j == k || m.act != n.act || m.end != n.end || n.cover & !m.cover != 0
                            {
                                continue;
                            }
                            let (pm, pn) = (self.pass(i, j), self.pass(i, k));
                            if matches!(ax, Axiom::Ri | Axiom::NarrowPermit) {
                                self.add(ax, vec![!pm, pn], vec![i]);
                            }
                            if matches!(ax, Axiom::Ri | Axiom::BroadPermit) {
                                self.add(ax, vec![!pn, pm], vec![i]);
                            }
                        }
                    }
                }
            }
            Axiom::Form => {
                let index: HashMap<&Structure, usize> = self
                    .universe
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (s, i))
                    .collect();
                let mut pairs = Vec::new();
                for (i, s) in self.universe.iter().enumerate() {
                    for pa in permutations(s.atoms()) {
                        for pb in permutations(s.acts) {
                            for pe in permutations(s.ends) {
                                let t = s.relabel(&pa, &pb, &pe);
                                let Some(&k) = index.get(&t) else { continue };
                                for (j, &m) in self.maxims[i].iter().enumerate() {
                                    let n = relabel_maxim(m, &pa, &pb, &pe);
                                    let l =
                                        self.maxims[k].binary_search(&n).expect("relabelled maxim");
                                    if (i, j) < (k, l) {
                                        pairs.push((i, j, k, l));
                                    }
                                }
                            }
                        }
                    }
                }
                pairs.sort_unstable();
                pairs.dedup();
                for (i, j, k, l) in pairs {
                    self.equiv(ax, (i, j), (k, l));
                }
            }
            Axiom::WorldDep | Axiom::WorldDepVoc => {
                // Chain every (structure, maxim) pair with the same key.
                type Key = (usize, usize, usize, Vec<bool>, World, Maxim, Vec<bool>);
                let mut groups: BTreeMap<Key, Vec<(usize, usize)>> = BTreeMap::new();
                for (i, s) in self.universe.iter().enumerate() {
                    for (j, &m) in self.maxims[i].iter().enumerate() {
                        let w = s.universalize(&[m]).expect("consistent");
                        let nec = if ax == Axiom::WorldDep {
                            s.nec.clone()
                        } else {
                            Vec::new()
                        };
                        groups
                            .entry((s.atoms(), s.acts, s.ends, s.eff0.clone(), w, m, nec))
                            .or_default()
                            .push((i, j));
                    }
                }
                for g in groups.into_values() {
                    for pair in g.windows(2) {
                        self.equiv(ax, pair[0], pair[1]);
                    }
                }
            }
            Axiom::Compossible => {
                for i in 0..nstructs {
                    let s = self.universe[i].clone();
                    let ms = self.maxims[i].clone();
                    let alone: Vec<bool> = ms
                        .iter()
                        .map(|&m| s.survives(&s.universalize(&[m]).expect("consistent"), m))
                        .collect();
                    for j in 0..ms.len() {
                        for k in j + 1..ms.len() {
                            if !(alone[j] && alone[k]) {
                                continue;
                            }
                            let ok = s
                                .universalize(&[ms[j], ms[k]])
                                .is_none_or(|w| s.survives(&w, ms[j]) && s.survives(&w, ms[k]));
                            if !ok {
                                let (a, b) = (self.pass(i, j), self.pass(i, k));
                                self.add(ax, vec![!a, !b], vec![i]);
                            }
                        }
                    }
                }
            }
            Axiom::SomeFail | Axiom::SomePass => {
                let lits: Vec<Lit> = (0..self.nvars)
                    .map(|v| Lit::from_var(Var::from_index(v), ax == Axiom::SomePass))
                    .collect();
                self.add(ax, lits, (0..nstructs).collect());
            }
        }
    }

    fn equiv(&mut self, ax: Axiom, (i, j): (usize, usize), (k, l): (usize, usize)) {
        let (a, b) = (self.pass(i, j), self.pass(k, l));
        self.add(ax, vec![!a, b], vec![i, k]);
        self.add(ax, vec![a, !b], vec![i, k]);
    }
}

/// An incremental solver over a problem, with selectors for axioms and structures.
pub struct Search<'p> {
    pub p: &'p Problem,
    solver: Solver<'static>,
    ax_sel: BTreeMap<Axiom, Lit>,
    st_sel: Vec<Lit>,
}

impl<'p> Search<'p> {
    pub fn new(p: &'p Problem) -> Search<'p> {
        let mut solver = Solver::new();
        for _ in 0..p.nvars {
            solver.new_var();
        }
        let ax_sel: BTreeMap<Axiom, Lit> =
            p.axioms.iter().map(|&a| (a, solver.new_lit())).collect();
        let st_sel: Vec<Lit> = (0..p.universe.len()).map(|_| solver.new_lit()).collect();
        for c in &p.clauses {
            let mut lits = c.lits.clone();
            lits.push(!ax_sel[&c.axiom]);
            lits.extend(c.structs.iter().map(|&i| !st_sel[i]));
            solver.add_clause(&lits);
        }
        Search {
            p,
            solver,
            ax_sel,
            st_sel,
        }
    }

    /// Is there a principle satisfying `axioms` on the structures in `structs` (all if `None`)?
    pub fn sat(&mut self, axioms: &[Axiom], structs: Option<&[usize]>) -> bool {
        let mut assume: Vec<Lit> = axioms.iter().map(|a| self.ax_sel[a]).collect();
        match structs {
            None => assume.extend(self.st_sel.iter().copied()),
            Some(ss) => {
                let on: std::collections::BTreeSet<usize> = ss.iter().copied().collect();
                assume.extend((0..self.st_sel.len()).map(|i| {
                    if on.contains(&i) {
                        self.st_sel[i]
                    } else {
                        !self.st_sel[i]
                    }
                }));
            }
        }
        self.solver.assume(&assume);
        self.solver.solve().expect("solver")
    }

    /// The witness principle of the last satisfiable call: pass/fail per variable.
    pub fn model(&self) -> Vec<bool> {
        let m = self.solver.model().expect("model after SAT");
        (0..self.p.nvars).map(|v| m[v].is_positive()).collect()
    }

    /// Every inclusion-minimal unsatisfiable subset of `axioms` (search by increasing size).
    pub fn minimal_impossibilities(&mut self, axioms: &[Axiom]) -> Vec<Vec<Axiom>> {
        let k = axioms.len();
        let mut found: Vec<u32> = Vec::new();
        let mut masks: Vec<u32> = (1..(1u32 << k)).collect();
        masks.sort_by_key(|m| (m.count_ones(), *m));
        for mask in masks {
            if found.iter().any(|f| f & mask == *f) {
                continue;
            }
            let set: Vec<Axiom> = (0..k)
                .filter(|i| mask >> i & 1 == 1)
                .map(|i| axioms[i])
                .collect();
            if !self.sat(&set, None) {
                found.push(mask);
            }
        }
        found
            .into_iter()
            .map(|mask| {
                (0..k)
                    .filter(|i| mask >> i & 1 == 1)
                    .map(|i| axioms[i])
                    .collect()
            })
            .collect()
    }

    /// A minimal set of structures on which `axioms` are already unsatisfiable
    /// (deletion-based; the base case of the impossibility).
    pub fn minimal_base(&mut self, axioms: &[Axiom]) -> Vec<usize> {
        assert!(
            !self.sat(axioms, None),
            "minimal_base needs an impossibility"
        );
        let mut keep: Vec<usize> = (0..self.p.universe.len()).collect();
        // Coarse pass: drop halves while possible, then single structures.
        let mut chunk = keep.len() / 2;
        while chunk >= 1 {
            let mut start = 0;
            while start < keep.len() {
                let end = (start + chunk).min(keep.len());
                let trial: Vec<usize> = keep[..start].iter().chain(&keep[end..]).copied().collect();
                if !trial.is_empty() && !self.sat(axioms, Some(&trial)) {
                    keep = trial;
                } else {
                    start = end;
                }
            }
            chunk /= 2;
        }
        keep
    }
}
