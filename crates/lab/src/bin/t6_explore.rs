//! Exploration driver for T6 (not a CI artifact): enumerate minimal
//! impossibilities over a universe and print their base cases.

use canon_lab::t6::{Axiom, Bounds, Problem, Search, generate};
use std::time::Instant;

fn main() {
    let which = std::env::args().nth(1).unwrap_or_else(|| "small".into());
    let bounds = match which.as_str() {
        "small" => Bounds {
            atoms: vec![1, 2],
            acts: vec![1, 2],
            ends: vec![1],
            weights: vec![1, 2],
            thresholds: vec![None, Some(1), Some(2), Some(3)],
            nec: true,
        },
        "ends2" => Bounds {
            atoms: vec![1, 2],
            acts: vec![1, 2],
            ends: vec![1, 2],
            weights: vec![1, 2],
            thresholds: vec![None, Some(2), Some(3)],
            nec: true,
        },
        "atoms3" => Bounds {
            atoms: vec![1, 2, 3],
            acts: vec![1, 2],
            ends: vec![1],
            weights: vec![1, 2],
            thresholds: vec![None, Some(2), Some(3)],
            nec: true,
        },
        other => panic!("unknown universe {other}"),
    };
    let t = Instant::now();
    let universe = generate(&bounds);
    let axioms: Vec<Axiom> = std::env::args()
        .nth(2)
        .map(|s| {
            s.split(',')
                .map(|n| {
                    *Axiom::ALL
                        .iter()
                        .find(|a| format!("{a:?}") == n)
                        .unwrap_or_else(|| panic!("axiom {n}"))
                })
                .collect()
        })
        .unwrap_or_else(|| Axiom::ALL.to_vec());
    let p = Problem::new(universe, &axioms);
    eprintln!(
        "{} structures, {} variables, {} clauses ({:?})",
        p.universe.len(),
        p.nvars,
        p.clauses.len(),
        t.elapsed()
    );
    let mut s = Search::new(&p);
    let mis = s.minimal_impossibilities(&axioms);
    eprintln!("{} minimal impossibilities ({:?})", mis.len(), t.elapsed());
    for set in &mis {
        let base = s.minimal_base(set);
        println!("\n## {:?}  (base: {} structure(s))", set, base.len());
        for i in base {
            println!("  {:?}", p.universe[i]);
        }
    }
}
