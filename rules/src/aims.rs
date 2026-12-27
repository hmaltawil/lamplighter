//! What there is to save for: how far off the next step of a work or a
//! trader's ware is, and which is nearest when nobody has chosen.

use crate::goods::item;
use crate::pack::{Pack, OPENS};
use crate::wants::{self, Slot, Want};
use crate::works::{measure, work, Work, BASE, WORKS};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug)]
pub enum Aim {
    Work(&'static Work),
    Want(&'static Want),
}

/// What is still short of having it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Short {
    pub glims: u32,
    pub items: Vec<(&'static str, u32)>,
    /// The rank it waits for, if that is not reached.
    pub rank: Option<u32>,
}

impl Short {
    pub fn none(&self) -> bool {
        *self == Short::default()
    }
}

impl Aim {
    /// By its id as saved: a work's, or a ware's.
    pub fn find(id: &str) -> Option<Aim> {
        work(id)
            .map(Aim::Work)
            .or_else(|| wants::find(id).map(Aim::Want))
    }

    pub fn id(&self) -> &'static str {
        match self {
            Aim::Work(w) => w.id,
            Aim::Want(w) => w.id,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Aim::Work(w) => w.name,
            Aim::Want(w) => w.name,
        }
    }

    /// What is short, or `None` if there is no more of it to have.
    pub fn short(&self, pack: &Pack, owned: &BTreeSet<String>) -> Option<Short> {
        match self {
            Aim::Work(w) => {
                let have = pack.works.get(w.id).copied().unwrap_or(0) as usize;
                let step = w.steps.get(have)?;
                let items = step.needs.iter();
                Some(Short {
                    glims: step.glims.saturating_sub(pack.glims),
                    items: items
                        .map(|(i, n)| (*i, n.saturating_sub(pack.has(i))))
                        .filter(|(_, n)| *n > 0)
                        .collect(),
                    rank: (pack.rank() < step.rank).then_some(step.rank),
                })
            }
            Aim::Want(w) => (!owned.contains(w.id)).then(|| Short {
                glims: w.glims.saturating_sub(pack.glims),
                items: Vec::new(),
                rank: (!pack.is_open(w.land)).then(|| OPENS[w.land]),
            }),
        }
    }

    /// The nearest thing there is to save for: the work with least to find,
    /// then, when no work can be had yet, the cheapest ware.
    pub fn nearest(pack: &Pack, owned: &BTreeSet<String>) -> Option<Aim> {
        let far = |aim: &Aim| {
            let s = aim.short(pack, owned).filter(|s| s.rank.is_none())?;
            let find = |(i, n): &(&str, u32)| item(i).map_or(0, |i| i.worth * 3) * n;
            Some(s.glims + s.items.iter().map(find).sum::<u32>())
        };
        let cost = |w: &Work| {
            let have = pack.works.get(w.id).copied().unwrap_or(0) as usize;
            w.steps.get(have).map_or(0, |s| s.glims)
        };
        let works = WORKS.iter().map(Aim::Work);
        let works = works.filter_map(|a| Some((far(&a)?, a)));
        let work = works.min_by_key(|(far, a)| match a {
            Aim::Work(w) => (*far, cost(w)),
            Aim::Want(_) => (*far, 0),
        });
        let wares = || {
            // (A horse or a hat: clothes and dyes come after.)
            let last = |w: &Want| !matches!(w.slot, Slot::Coat | Slot::Hat);
            let all = wants::WANTS.iter().map(Aim::Want);
            // (What is kept back is for the trader to mention.)
            let kept = |a: &Aim| matches!(a, Aim::Want(w) if w.orders > 0);
            let all = all.filter(|a| far(a).is_some() && !kept(a));
            all.min_by_key(|a| match a {
                Aim::Want(w) => (last(w), w.glims),
                Aim::Work(_) => (true, 0),
            })
        };
        work.map(|(_, a)| a).or_else(wares)
    }
}

/// What a step changes: a few words, and how far along its bar it is before
/// and after (0 to 1, a third being as anyone begins).
pub fn changes(w: &Work, step: usize) -> Vec<(&'static str, f64, f64)> {
    let mut out = Vec::new();
    for (stat, by) in w.steps[step].adds {
        let Some(name) = measure(*stat) else {
            continue;
        };
        let begins = BASE[*stat as usize].1;
        let sum = |steps: usize| {
            let adds = w.steps[..steps].iter().flat_map(|s| s.adds);
            adds.filter(|a| a.0 == *stat).map(|a| a.1).sum::<f64>()
        };
        let most = sum(w.steps.len());
        let part = |v: f64| {
            let from = if begins == 0.0 { 0.0 } else { 1.0 / 3.0 };
            from + (1.0 - from) * v / most
        };
        let was = sum(step);
        out.push((name, part(was), part(was + by)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_always_something_to_save_for() {
        let mut p = Pack::default();
        let mut owned = BTreeSet::new();
        let first = Aim::nearest(&p, &owned).unwrap();
        assert_eq!(first.id(), "boots");
        // Having everything, one at a time, it never runs out before then.
        p.renown = 5_000;
        let mut had = 0;
        while let Some(aim) = Aim::nearest(&p, &owned) {
            let short = aim.short(&p, &owned).unwrap();
            assert!(short.rank.is_none());
            p.glims += short.glims;
            for (i, n) in &short.items {
                p.put(i, *n);
            }
            assert!(aim.short(&p, &owned).unwrap().none());
            match aim {
                Aim::Work(w) => assert!(p.improve(w.id).is_ok()),
                Aim::Want(w) => {
                    assert!(p.spend(w.glims));
                    owned.insert(w.id.into());
                }
            }
            had += 1;
            assert!(had < 200);
        }
        let steps: usize = WORKS.iter().map(|w| w.steps.len()).sum();
        let open = wants::WANTS.iter().filter(|w| w.orders == 0);
        assert_eq!(had, steps + open.count());
    }

    #[test]
    fn every_id_is_a_work_or_a_ware_but_not_both() {
        for w in wants::WANTS {
            assert!(work(w.id).is_none());
        }
    }

    #[test]
    fn every_step_says_what_it_changes() {
        for w in WORKS {
            for step in 0..w.steps.len() {
                let all = changes(w, step);
                assert!(!all.is_empty(), "{} {step}", w.id);
                for (name, was, is) in all {
                    assert!(is - was > 0.08, "{} {step}: {name} hardly moves", w.id);
                    assert!((0.0..=1.0001).contains(&is));
                }
            }
        }
    }
}
