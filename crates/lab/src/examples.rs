//! Kant's four examples (Ak 4:421–423) and two discriminating cases, as
//! practical structures. Every entry of every world is a *modeling or
//! empirical premise* of this encoding, not something Kant states; the
//! sensitivity analysis (`Structure::critical_facts`) reports which of them a
//! verdict rests on.
//!
//! Shared modeling premise (M-comply): in `Wm` everyone in the maxim's
//! situation performs the maxim's act, so no other act is performed there.

use crate::{Id, Maxim, Structure, World};
use std::collections::{BTreeMap, BTreeSet};

/// One evaluated case.
pub struct Example {
    pub structure: Structure,
    pub maxim: Maxim,
    /// Kant's own verdict, where the text gives one (`Some(true)` = forbidden).
    pub kant_says_fails: Option<bool>,
    pub source: &'static str,
}

enum Change {
    /// The act is not performed in the situation (M-comply, or collapse of a practice).
    Disable(&'static str, &'static str),
    /// The act no longer realizes the end in the situation.
    Ineffective(&'static str, &'static str, &'static str),
}

struct Builder {
    s: Structure,
}

impl Builder {
    fn new(name: &str, sits: &[&str], acts: &[&str], ends: &[&str]) -> Self {
        let names = |xs: &[&str]| xs.iter().map(|x| (*x).to_owned()).collect();
        Builder {
            s: Structure {
                name: name.to_owned(),
                sits: names(sits),
                acts: names(acts),
                ends: names(ends),
                actual: World::default(),
                laws: BTreeMap::new(),
                necessary: BTreeSet::new(),
                natural: BTreeSet::new(),
                desired: BTreeSet::new(),
            },
        }
    }

    fn id(names: &[String], x: &str) -> Id {
        names
            .iter()
            .position(|n| n == x)
            .unwrap_or_else(|| panic!("unknown name {x}")) as Id
    }

    fn maxim(&self, sit: &str, act: &str, end: &str) -> Maxim {
        Maxim {
            sit: Self::id(&self.s.sits, sit),
            act: Self::id(&self.s.acts, act),
            end: Self::id(&self.s.ends, end),
        }
    }

    fn performable(mut self, sit: &str, act: &str) -> Self {
        let (s, a) = (Self::id(&self.s.sits, sit), Self::id(&self.s.acts, act));
        self.s.actual.enable(s, a);
        self
    }

    fn realizes(mut self, sit: &str, act: &str, end: &str) -> Self {
        let m = self.maxim(sit, act, end);
        self.s.actual.set_effective(m.sit, m.act, m.end, true);
        self
    }

    fn necessary(mut self, end: &str) -> Self {
        let e = Self::id(&self.s.ends, end);
        self.s.necessary.insert(e);
        self
    }

    fn natural(mut self, end: &str) -> Self {
        let e = Self::id(&self.s.ends, end);
        self.s.natural.insert(e);
        self
    }

    /// Universalize `(sit, act, end)`: `Wm` is `W0` with `changes` applied.
    fn law(mut self, (sit, act, end): (&str, &str, &str), changes: &[Change]) -> Self {
        let m = self.maxim(sit, act, end);
        let mut w = self.s.actual.clone();
        for c in changes {
            match *c {
                Change::Disable(s, a) => {
                    w.disable(Self::id(&self.s.sits, s), Self::id(&self.s.acts, a));
                }
                Change::Ineffective(s, a, e) => {
                    let x = self.maxim(s, a, e);
                    w.set_effective(x.sit, x.act, x.end, false);
                }
            }
        }
        self.s.laws.insert(m, w);
        self
    }

    fn example(
        self,
        (sit, act, end): (&str, &str, &str),
        kant_says_fails: Option<bool>,
        source: &'static str,
    ) -> Example {
        let maxim = self.maxim(sit, act, end);
        assert!(self.s.coherent(), "{}: violates axiom C", self.s.name);
        assert!(
            self.s.well_formed(maxim),
            "{}: maxim not well-formed",
            self.s.name
        );
        Example {
            structure: self.s,
            maxim,
            kant_says_fails,
            source,
        }
    }
}

use Change::{Disable, Ineffective};

/// Example 1: ending one's life from self-love when continuing threatens more ill than good.
pub fn suicide() -> Example {
    let m = ("Suffering", "EndLife", "AvoidPain");
    Builder::new(
        "suicide",
        &["Suffering"],
        &["EndLife", "Endure"],
        &["AvoidPain", "LifePreserved"],
    )
    .realizes("Suffering", "EndLife", "AvoidPain")
    .realizes("Suffering", "Endure", "LifePreserved")
    .natural("LifePreserved")
    .law(m, &[Disable("Suffering", "Endure")])
    .example(m, Some(true), "Ak 4:421-422 (example 1)")
}

/// Example 2: a false promise to obtain money. Promises stay possible but are not believed.
pub fn false_promise() -> Example {
    let m = ("NeedMoney", "FalsePromise", "GetMoney");
    Builder::new(
        "false promise",
        &["NeedMoney"],
        &["FalsePromise", "Work"],
        &["GetMoney"],
    )
    .realizes("NeedMoney", "FalsePromise", "GetMoney")
    .realizes("NeedMoney", "Work", "GetMoney")
    .law(
        m,
        &[
            Disable("NeedMoney", "Work"),
            Ineffective("NeedMoney", "FalsePromise", "GetMoney"),
        ],
    )
    .example(m, Some(true), "Ak 4:422 (example 2)")
}

/// Example 2, variant: the practice of promising collapses (promising becomes impossible).
pub fn false_promise_collapse() -> Example {
    let m = ("NeedMoney", "FalsePromise", "GetMoney");
    Builder::new(
        "false promise (practice collapses)",
        &["NeedMoney"],
        &["FalsePromise", "Work"],
        &["GetMoney"],
    )
    .realizes("NeedMoney", "FalsePromise", "GetMoney")
    .realizes("NeedMoney", "Work", "GetMoney")
    .law(
        m,
        &[
            Disable("NeedMoney", "Work"),
            Disable("NeedMoney", "FalsePromise"),
        ],
    )
    .example(m, Some(true), "Ak 4:422 (example 2)")
}

/// Example 3: letting one's talents rust for the sake of comfort.
pub fn talents() -> Example {
    let m = ("Comfortable", "Idle", "Pleasure");
    Builder::new(
        "talents",
        &["Comfortable"],
        &["Idle", "Cultivate"],
        &["Pleasure", "Developed"],
    )
    .realizes("Comfortable", "Idle", "Pleasure")
    .realizes("Comfortable", "Cultivate", "Developed")
    .necessary("Developed")
    .law(m, &[Disable("Comfortable", "Cultivate")])
    .example(m, Some(true), "Ak 4:422-423 (example 3)")
}

/// Example 4: never helping others in need, to save effort.
pub fn beneficence() -> Example {
    let m = ("OtherInNeed", "Ignore", "SaveEffort");
    Builder::new(
        "beneficence",
        &["OtherInNeed", "InNeed"],
        &["Ignore", "Help", "Wait"],
        &["SaveEffort", "Helped"],
    )
    .realizes("OtherInNeed", "Ignore", "SaveEffort")
    .performable("OtherInNeed", "Help")
    .realizes("InNeed", "Wait", "Helped")
    .necessary("Helped")
    .law(
        m,
        &[
            Disable("OtherInNeed", "Help"),
            Ineffective("InNeed", "Wait", "Helped"),
        ],
    )
    .example(m, Some(true), "Ak 4:423 (example 4)")
}

/// Discriminating case (not in Kant): universal loud music defeats others' contingent end of sleep.
pub fn loud_music() -> Example {
    let m = ("Evening", "PlayLoud", "Enjoy");
    Builder::new(
        "loud music",
        &["Evening"],
        &["PlayLoud", "Quiet"],
        &["Enjoy", "Sleep"],
    )
    .realizes("Evening", "PlayLoud", "Enjoy")
    .realizes("Evening", "Quiet", "Sleep")
    .law(m, &[Disable("Evening", "Quiet")])
    .example(m, None, "constructed; see docs/theory/T1")
}

/// Coordination case from the literature (survey 05 §7): if everyone plays tennis on
/// Sunday morning, the courts are full.
pub fn tennis() -> Example {
    let m = ("SundayMorning", "PlayTennis", "Exercise");
    Builder::new(
        "tennis",
        &["SundayMorning"],
        &["PlayTennis", "Run"],
        &["Exercise"],
    )
    .realizes("SundayMorning", "PlayTennis", "Exercise")
    .realizes("SundayMorning", "Run", "Exercise")
    .law(
        m,
        &[
            Disable("SundayMorning", "Run"),
            Ineffective("SundayMorning", "PlayTennis", "Exercise"),
        ],
    )
    .example(m, None, "survey 05 §7 (known counterexamples)")
}

pub fn all() -> Vec<Example> {
    vec![
        suicide(),
        false_promise(),
        false_promise_collapse(),
        talents(),
        beneficence(),
        loud_music(),
        tennis(),
    ]
}
