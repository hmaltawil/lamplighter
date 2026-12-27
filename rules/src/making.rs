//! Making things of what was gathered, by hand and anywhere; and the keepsakes
//! that change a number for whoever carries them.

use crate::goods::item;
use crate::pack::{Pack, LANDS, OPENS};
use crate::works::Stat;

/// The materials of each land, from what lies about to what is a find.
pub const MATERIAL: [[&str; 3]; LANDS] = [
    ["straw", "acorn", "feather"],
    ["reed", "blossom", "pearl"],
    ["resin", "crystal", "edelweiss"],
    ["driftwood", "seaglass", "amber"],
    ["petal", "bamboo", "jade"],
    ["birchbark", "antler", "stariron"],
];

/// The treasures of each land, the last in its great chest.
pub const TREASURE: [[&str; 6]; LANDS] = [
    [
        "spoon",
        "weathercock",
        "handbell",
        "owljug",
        "millstone",
        "goldear",
    ],
    ["goblet", "oldkey", "swan", "signet", "mirror", "lakecrown"],
    [
        "cowbell",
        "marmot",
        "alphorn",
        "frostflask",
        "cuckoo",
        "summitstar",
    ],
    [
        "bottleship",
        "spyglass",
        "spiral",
        "compass",
        "anchor",
        "firstlens",
    ],
    [
        "teabowl",
        "fan",
        "papercrane",
        "spintop",
        "foxmask",
        "goldkoi",
    ],
    [
        "horncup",
        "boneskate",
        "runestick",
        "brooch",
        "sledgebell",
        "northjar",
    ],
];

/// Given for every treasure of a land.
pub const KEEPSAKES: [&str; LANDS] = [
    "keep_vale",
    "keep_lake",
    "keep_pass",
    "keep_coast",
    "keep_sakura",
    "keep_winter",
];

/// The supplies made here that do something when used.
pub const GUST: &str = "gust";
pub const NEEDLE: &str = "needle";
pub const CAKE: &str = "cake";

/// The treasures that do something when used, one to a land, and how many
/// seconds until they do it again.
pub const TOOLS: [(&str, f64); LANDS] = [
    ("handbell", 90.0),
    ("mirror", 90.0),
    ("alphorn", 240.0),
    ("spyglass", 30.0),
    ("fan", 45.0),
    ("sledgebell", 40.0),
];

/// Something that can be made.
#[derive(Clone, Copy, Debug)]
pub struct Making {
    /// Its own name in saves: there may be two ways to make one thing.
    pub id: &'static str,
    pub needs: &'static [(&'static str, u32)],
    pub makes: (&'static str, u32),
}

const fn make(
    id: &'static str,
    needs: &'static [(&'static str, u32)],
    makes: (&'static str, u32),
) -> Making {
    Making { id, needs, makes }
}

pub const MAKINGS: &[Making] = &[
    // To use up.
    make("oil_acorn", &[("acorn", 1), ("straw", 2)], ("oil", 1)),
    make("oil_resin", &[("resin", 4)], ("oil", 2)),
    make("flare_straw", &[("straw", 5), ("oil", 1)], ("flare", 1)),
    make("flare_reed", &[("reed", 4), ("crystal", 1)], ("flare", 1)),
    make("flare_bark", &[("birchbark", 5)], ("flare", 2)),
    make("needle", &[("straw", 2), ("acorn", 2)], (NEEDLE, 1)),
    make("gust", &[("feather", 1), ("straw", 3)], (GUST, 2)),
    make("gust_petal", &[("petal", 5), ("reed", 2)], (GUST, 2)),
    make("cake", &[("blossom", 2), ("straw", 2)], (CAKE, 1)),
    // To keep: one of each.
    make("pin", &[("feather", 2), ("straw", 8)], ("pin", 1)),
    make("whistle", &[("acorn", 5), ("reed", 5)], ("whistle", 1)),
    make("cord", &[("edelweiss", 1), ("resin", 8)], ("cord", 1)),
    make(
        "glasseye",
        &[("seaglass", 5), ("crystal", 3), ("pearl", 1)],
        ("glasseye", 1),
    ),
    make("button", &[("amber", 2), ("driftwood", 8)], ("button", 1)),
    make("hook", &[("jade", 2), ("bamboo", 6)], ("hook", 1)),
    make("clasp", &[("stariron", 2), ("antler", 4)], ("clasp", 1)),
];

/// What keepsakes do for whoever carries them.
pub const CHARMS: &[(&str, Stat, f64)] = &[
    ("keep_vale", Stat::Luck, 0.1),
    ("keep_lake", Stat::Sail, 2.0),
    ("keep_pass", Stat::Climb, 0.1),
    ("keep_coast", Stat::Shine, 0.2),
    ("keep_sakura", Stat::Gusts, 1.0),
    ("keep_winter", Stat::Sense, 40.0),
    ("pin", Stat::Sink, -0.1),
    ("whistle", Stat::Wind, 4.0),
    ("cord", Stat::Ember, 20.0),
    ("glasseye", Stat::Sense, 25.0),
    ("button", Stat::Light, 20.0),
    ("hook", Stat::Reach, 0.7),
    ("clasp", Stat::GustEvery, -0.6),
];

pub fn making(id: &str) -> Option<&'static Making> {
    MAKINGS.iter().find(|m| m.id == id)
}

impl Making {
    /// Whether it is a keepsake: one is enough.
    pub fn once(&self) -> bool {
        CHARMS.iter().any(|c| c.0 == self.makes.0)
    }

    /// The rank by which everything it needs can be found.
    pub fn rank(&self) -> u32 {
        let lands = self.needs.iter().filter_map(|(i, _)| item(i)?.land);
        lands.map(|l| OPENS[l]).max().unwrap_or(1)
    }

    /// Why it cannot be made now, or `None` if it can.
    pub fn lacks(&self, pack: &Pack) -> Option<String> {
        if self.once() && pack.has(self.makes.0) > 0 {
            return Some("You have one, and one is enough".into());
        }
        let short = self.needs.iter().find(|(i, n)| pack.has(i) < *n);
        short.map(|(i, n)| {
            let name = item(i).map_or(*i, |i| i.name);
            format!("Needs {} more {name}", n - pack.has(i))
        })
    }
}

/// What the making `aim` makes, and what it takes; `None` when there is no more
/// to do for it.
pub fn takes(pack: &Pack, aim: &str) -> Option<(&'static str, &'static [(&'static str, u32)])> {
    let m = making(aim)?;
    let done = m.once() && pack.has(m.makes.0) > 0;
    (!done).then_some((item(m.makes.0)?.name, m.needs))
}

/// Make something: what, and how many.
pub fn make_one(pack: &mut Pack, id: &str) -> Result<(&'static str, u32), String> {
    let m = making(id).ok_or("Nobody knows how to make that")?;
    if let Some(why) = m.lacks(pack) {
        return Err(why);
    }
    for (i, n) in m.needs {
        pack.take(i, *n);
    }
    pack.put(m.makes.0, m.makes.1);
    Ok(m.makes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goods::{self, Sort};
    use std::collections::BTreeSet;

    #[test]
    fn everything_named_here_is_an_item() {
        let mut seen = BTreeSet::new();
        for (land, ids) in MATERIAL.iter().enumerate() {
            for (rare, id) in ids.iter().enumerate() {
                let i = item(id).unwrap_or_else(|| panic!("no {id}"));
                assert_eq!((i.land, i.rare as usize), (Some(land), rare), "{id}");
            }
            for id in TREASURE[land].iter().chain([&KEEPSAKES[land]]) {
                let i = item(id).unwrap_or_else(|| panic!("no {id}"));
                assert_eq!((i.land, i.sort, i.worth), (Some(land), Sort::Curio, 0));
                assert!(seen.insert(*id), "{id} twice");
            }
        }
        for (id, ..) in CHARMS {
            assert_eq!(item(id).unwrap().sort, Sort::Curio, "{id}");
        }
        let mut seen = BTreeSet::new();
        for m in MAKINGS {
            assert!(seen.insert(m.id), "two makings called {}", m.id);
            for (i, _) in m.needs.iter().chain([&m.makes]) {
                assert!(item(i).is_some(), "{}: no {i}", m.id);
            }
        }
    }

    #[test]
    fn every_land_has_a_treasure_to_use() {
        for (land, (id, rest)) in TOOLS.iter().enumerate() {
            // (Not the one in the great chest, which is a long time coming.)
            assert!(TREASURE[land][..5].contains(id), "{id}");
            assert!(*rest >= 30.0);
        }
    }

    #[test]
    fn every_material_goes_into_something() {
        let made: BTreeSet<_> = MAKINGS.iter().flat_map(|m| m.needs).map(|n| n.0).collect();
        let works = crate::works::WORKS.iter().flat_map(|w| w.steps);
        let worked: BTreeSet<_> = works.flat_map(|s| s.needs).map(|n| n.0).collect();
        for id in MATERIAL.iter().flatten() {
            assert!(
                made.contains(id) || worked.contains(id),
                "{id} is for nothing"
            );
        }
    }

    #[test]
    fn nothing_is_made_to_be_sold_for_more() {
        let worth = |id: &str| goods::item(id).unwrap().worth;
        for m in MAKINGS {
            let cost: u32 = m.needs.iter().map(|(i, n)| worth(i) * n).sum();
            assert!(cost >= worth(m.makes.0) * m.makes.1, "{}", m.id);
        }
    }

    #[test]
    fn what_is_aimed_for_is_done_once_it_is_made() {
        let mut p = Pack::default();
        assert_eq!(takes(&p, "pin").unwrap().0, "Feather pin");
        p.put("pin", 1);
        assert_eq!(takes(&p, "pin"), None);
        assert_eq!(takes(&p, ""), None);
    }

    #[test]
    fn a_keepsake_is_made_once_and_does_its_work() {
        let mut p = Pack::default();
        assert_eq!(
            make_one(&mut p, "pin").unwrap_err(),
            "Needs 2 more Owl feather"
        );
        p.put("feather", 4);
        p.put("straw", 20);
        let sink = p.stats().get(Stat::Sink);
        assert_eq!(make_one(&mut p, "pin"), Ok(("pin", 1)));
        assert_eq!((p.has("feather"), p.has("straw")), (2, 12));
        assert!(p.stats().get(Stat::Sink) < sink);
        assert!(make_one(&mut p, "pin").is_err());
        assert!(p.sell("pin", 1).is_err());
        // What is used up can be made again and again.
        assert_eq!(make_one(&mut p, "gust"), Ok(("gust", 2)));
        assert_eq!(make_one(&mut p, "gust"), Ok(("gust", 2)));
        assert_eq!(making("glasseye").unwrap().rank(), 6);
    }
}
