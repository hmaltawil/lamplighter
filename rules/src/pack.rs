//! What is kept for the whole game, whichever land it is played in: glims,
//! what is carried, works owned, standing, and each part's own memory.

use crate::goods::{item, Sort};
use crate::making::CHARMS;
use crate::works::{work, Stat, Stats};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const LANDS: usize = 6;

/// Standing: the renown each rank starts at, and its name.
pub const RANKS: [(u32, &str); 10] = [
    (0, "Wick"),
    (50, "Tinder"),
    (110, "Lamplighter"),
    (200, "Wayfarer"),
    (300, "Keeper"),
    (520, "Night warden"),
    (770, "Beacon master"),
    (1050, "Dawnbringer"),
    (1400, "Light of the lands"),
    (1800, "Morning star"),
];

/// The rank each land opens at.
pub const OPENS: [u32; LANDS] = [1, 3, 5, 6, 7, 8];

/// Rewards in a land are worth this much more than in the Vale.
pub const RICHER: [f64; LANDS] = [1.0, 1.15, 1.3, 1.45, 1.6, 1.8];

/// What something gives. Glims are as in the Vale: [`Pack::give`] makes them
/// worth more in the further lands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reward {
    pub glims: u32,
    pub renown: u32,
    pub items: &'static [(&'static str, u32)],
}

pub const BEACON: [Reward; 6] = {
    const fn r(glims: u32, renown: u32) -> Reward {
        Reward {
            glims,
            renown,
            items: &[],
        }
    }
    [
        r(40, 20),
        r(50, 20),
        r(60, 20),
        r(70, 20),
        r(80, 20),
        r(60, 20),
    ]
};
pub const FREED: Reward = Reward {
    glims: 150,
    renown: 40,
    items: &[],
};
pub const NOTE: Reward = Reward {
    glims: 15,
    renown: 6,
    items: &[],
};
pub const TRIFLE: Reward = Reward {
    glims: 3,
    renown: 0,
    items: &[],
};

/// What came of giving something, for the page to show.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Given {
    pub glims: u32,
    pub renown: u32,
    pub items: Vec<(String, u32)>,
    /// The rank reached by it, if a new one was.
    pub rank: Option<u32>,
    /// Lands it opened.
    pub opened: Vec<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Pack {
    pub glims: u32,
    /// All ever earned.
    pub earned: u64,
    pub renown: u32,
    pub bag: BTreeMap<String, u32>,
    /// Steps owned of each work.
    pub works: BTreeMap<String, u32>,
    /// What was given once and is not given again.
    pub once: BTreeSet<String>,
    /// Lands open though the rank for them is not reached yet.
    pub open: [bool; LANDS],
    /// What the lantern holds now.
    pub light: f64,
    /// Each part's own memory, by its id.
    pub parts: BTreeMap<String, serde_json::Value>,
}

impl Default for Pack {
    fn default() -> Self {
        Pack {
            glims: 0,
            earned: 0,
            renown: 0,
            bag: BTreeMap::new(),
            works: BTreeMap::new(),
            once: BTreeSet::new(),
            open: [false; LANDS],
            light: Stats::default().get(Stat::Light),
            parts: BTreeMap::new(),
        }
    }
}

/// What a save from before there was a pack says of a land.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Before {
    pub lit: Vec<bool>,
    pub notes: Vec<bool>,
}

impl Pack {
    /// From a save; or, where there is only one from before there was a
    /// pack, with what its beacons and notes are worth, and every land it
    /// had been to left open.
    pub fn load(saved: &str, before: &str) -> Pack {
        if let Ok(p) = serde_json::from_str::<Pack>(saved) {
            return p;
        }
        let mut pack = Pack::default();
        let lands: BTreeMap<String, Before> = serde_json::from_str(before).unwrap_or_default();
        for (k, land) in lands {
            let Some(k) = k.parse::<usize>().ok().filter(|k| *k < LANDS) else {
                continue;
            };
            pack.open[k] = true;
            for i in (0..6).filter(|i| land.lit.get(*i) == Some(&true)) {
                pack.give_once(&format!("lit:{k}:{i}"), &BEACON[i], k);
            }
            if land.lit.iter().filter(|l| **l).count() == 6 {
                pack.give_once(&format!("free:{k}"), &FREED, k);
            }
            for i in (0..5).filter(|i| land.notes.get(*i) == Some(&true)) {
                pack.give_once(&format!("note:{k}:{i}"), &NOTE, k);
            }
        }
        pack
    }

    pub fn rank(&self) -> u32 {
        RANKS.iter().filter(|r| r.0 <= self.renown).count() as u32
    }

    pub fn is_open(&self, land: usize) -> bool {
        land < LANDS && (self.open[land] || self.rank() >= OPENS[land])
    }

    pub fn stats(&self) -> Stats {
        let mut s = Stats::of(&self.works);
        for (_, stat, by) in CHARMS.iter().filter(|c| self.has(c.0) > 0) {
            s.add(*stat, *by);
        }
        s
    }

    pub fn has(&self, id: &str) -> u32 {
        self.bag.get(id).copied().unwrap_or(0)
    }

    pub fn put(&mut self, id: &str, n: u32) {
        debug_assert!(item(id).is_some(), "no item called {id}");
        if n > 0 && item(id).is_some() {
            let have = self.bag.entry(id.to_string()).or_default();
            *have = have.saturating_add(n);
        }
    }

    /// Take `n` out, or nothing at all.
    pub fn take(&mut self, id: &str, n: u32) -> bool {
        let have = self.has(id);
        if have < n {
            return false;
        }
        if have == n {
            self.bag.remove(id);
        } else {
            self.bag.insert(id.to_string(), have - n);
        }
        true
    }

    /// Give a reward earned in `land`. The one way anything is earned.
    pub fn give(&mut self, r: &Reward, land: usize) -> Given {
        let was: [bool; LANDS] = std::array::from_fn(|k| self.is_open(k));
        let rank = self.rank();
        let more = RICHER.get(land).copied().unwrap_or(1.0);
        let glims = (f64::from(r.glims) * more).round() as u32;
        self.earn(glims);
        self.renown = self.renown.saturating_add(r.renown);
        for (id, n) in r.items {
            self.put(id, *n);
        }
        Given {
            glims,
            renown: r.renown,
            items: r.items.iter().map(|(i, n)| (i.to_string(), *n)).collect(),
            rank: (self.rank() > rank).then(|| self.rank()),
            opened: (0..LANDS).filter(|&k| !was[k] && self.is_open(k)).collect(),
        }
    }

    /// The same, the first time only.
    pub fn give_once(&mut self, key: &str, r: &Reward, land: usize) -> Option<Given> {
        self.once
            .insert(key.to_string())
            .then(|| self.give(r, land))
    }

    fn earn(&mut self, glims: u32) {
        self.glims = self.glims.saturating_add(glims);
        self.earned += u64::from(glims);
    }

    pub fn spend(&mut self, glims: u32) -> bool {
        let enough = self.glims >= glims;
        if enough {
            self.glims -= glims;
        }
        enough
    }

    /// What a trader asks for one, and gives for one.
    pub fn asks(&self, id: &str) -> Option<u32> {
        let i = item(id).filter(|i| i.worth > 0)?;
        let off = 1.0 - self.stats().get(Stat::Haggle);
        // (Never under what is given for it.)
        Some(((f64::from(i.worth * 3) * off).round() as u32).max(i.worth + 1))
    }

    pub fn buy(&mut self, id: &str, n: u32) -> Result<(), String> {
        let each = self.asks(id).ok_or("That is not for sale")?;
        if !self.spend(each.saturating_mul(n)) {
            return Err("Not enough glims".into());
        }
        self.put(id, n);
        Ok(())
    }

    pub fn sell(&mut self, id: &str, n: u32) -> Result<u32, String> {
        let i = item(id)
            .filter(|i| i.worth > 0 && i.sort != Sort::Token)
            .ok_or("That is not for selling")?;
        if n == 0 || !self.take(id, n) {
            return Err("You do not have that many".into());
        }
        self.earn(i.worth * n);
        Ok(i.worth * n)
    }

    /// Why the next step of a work cannot be had, or `None` if it can.
    pub fn lacks(&self, id: &str) -> Option<String> {
        let Some(w) = work(id) else {
            return Some("Nobody makes that".into());
        };
        let have = self.works.get(id).copied().unwrap_or(0) as usize;
        let Some(step) = w.steps.get(have) else {
            return Some("As good as it gets".into());
        };
        if self.rank() < step.rank {
            let name = RANKS[step.rank as usize - 1].1;
            return Some(format!("For a {name}, rank {}", step.rank));
        }
        if self.glims < step.glims {
            return Some("Not enough glims".into());
        }
        let short = step.needs.iter().find(|(i, n)| self.has(i) < *n);
        short.map(|(i, n)| {
            let name = item(i).map_or(*i, |i| i.name);
            format!("Needs {} more {name}", n - self.has(i))
        })
    }

    /// Have the next step of a work made.
    pub fn improve(&mut self, id: &str) -> Result<u32, String> {
        if let Some(why) = self.lacks(id) {
            return Err(why);
        }
        let have = self.works.get(id).copied().unwrap_or(0);
        let w = work(id).ok_or("Nobody makes that")?;
        let step = &w.steps[have as usize];
        self.spend(step.glims);
        for (i, n) in step.needs {
            self.take(i, *n);
        }
        let held = self.stats().get(Stat::Light);
        self.works.insert(id.to_string(), have + 1);
        self.light += (self.stats().get(Stat::Light) - held).max(0.0);
        Ok(have + 1)
    }

    /// Empty: some of the glims carried are lost. How many.
    pub fn snuffed(&mut self) -> u32 {
        let lost = (self.glims / 10).min(150);
        self.glims -= lost;
        lost
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goods;
    use crate::works::{BASE, WORKS};

    #[test]
    fn ids_are_all_different_and_all_known() {
        let mut seen = BTreeSet::new();
        for i in goods::all() {
            assert!(seen.insert(i.id), "two items called {}", i.id);
            assert!(!i.name.is_empty() && !i.says.is_empty());
        }
        let mut seen = BTreeSet::new();
        for w in WORKS {
            assert!(seen.insert(w.id), "two works called {}", w.id);
            for s in w.steps {
                assert!((1..=RANKS.len() as u32).contains(&s.rank));
                for (i, _) in s.needs {
                    assert!(item(i).is_some(), "{} needs an unknown {i}", w.id);
                }
            }
        }
        for (k, (stat, _)) in BASE.iter().enumerate() {
            assert_eq!(*stat as usize, k, "BASE goes in the order of Stat");
        }
    }

    #[test]
    fn a_step_can_be_paid_for_with_what_is_found_by_then() {
        for w in WORKS {
            for s in w.steps {
                for (i, _) in s.needs {
                    if let Some(land) = item(i).and_then(|i| i.land) {
                        assert!(
                            OPENS[land] <= s.rank,
                            "{} asks rank {} but {i} is only found from rank {}",
                            w.id,
                            s.rank,
                            OPENS[land]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn nothing_is_worth_buying_to_sell() {
        let mut p = Pack::default();
        for w in WORKS {
            p.works.insert(w.id.into(), w.steps.len() as u32);
        }
        for i in goods::all().filter(|i| i.worth > 0) {
            assert!(p.asks(i.id).unwrap() > i.worth, "{}", i.id);
        }
    }

    #[test]
    fn beacons_and_notes_alone_open_the_first_lands() {
        let mut p = Pack::default();
        let land = |p: &mut Pack, k: usize| {
            assert!(p.is_open(k), "land {k} at renown {}", p.renown);
            for r in &BEACON {
                p.give(r, k);
            }
            p.give(&FREED, k);
            for _ in 0..5 {
                p.give(&NOTE, k);
            }
        };
        for k in 0..4 {
            land(&mut p, k);
        }
    }

    #[test]
    fn an_old_save_keeps_its_lands_and_is_paid_for_what_it_did() {
        let old = r#"{"0":{"lit":[true,true,true,true,true,true],"notes":[true],"rings":[true],"wisps":[]},"5":{"lit":[true]}}"#;
        let p = Pack::load("null", old);
        assert_eq!(p.renown, 6 * 20 + 40 + 6 + 20);
        assert!(p.is_open(0) && p.is_open(5) && p.is_open(1) && !p.is_open(4));
        assert_eq!(p.glims, 360 + 150 + 15 + 72);
        // And once only.
        let mut again = Pack::load(&serde_json::to_string(&p).unwrap(), old);
        assert_eq!(again.glims, p.glims);
        assert!(again.give_once("lit:0:3", &BEACON[3], 0).is_none());
    }

    #[test]
    fn a_pack_from_an_earlier_version_still_opens() {
        let p = Pack::load(r#"{"glims":12,"something_gone":3}"#, "{}");
        assert_eq!((p.glims, p.renown), (12, 0));
        assert_eq!(p.light, 100.0);
    }

    #[test]
    fn a_work_takes_what_it_costs_and_changes_its_number() {
        let mut p = Pack::default();
        assert!(p.improve("boots").is_err());
        p.glims = 100;
        p.put("straw", 5);
        assert_eq!(p.improve("boots"), Ok(1));
        assert_eq!((p.glims, p.has("straw")), (40, 1));
        assert!((p.stats().get(Stat::Run) - 11.7).abs() < 1e-9);
        assert_eq!(p.lacks("boots").unwrap(), "For a Lamplighter, rank 3");
    }

    #[test]
    fn buying_and_selling_add_up() {
        let mut p = Pack::default();
        p.put("resin", 3);
        assert_eq!(p.sell("resin", 2), Ok(6));
        assert!(p.sell("resin", 2).is_err());
        assert!(p.buy("oil", 1).is_err());
        p.glims = 15;
        assert_eq!(p.buy("oil", 1), Ok(()));
        assert_eq!((p.glims, p.has("oil"), p.has("resin")), (0, 1, 1));
    }
}
