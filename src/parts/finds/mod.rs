//! Things to gather and collect, and making things of them. Materials grow
//! or lie where they would (`lying`); chests, treasures and what is buried
//! are where the survey hid them (`gfx/roam/hoard.rs`).

use super::{Goal, Part, Set, Sign};
use crate::game::{Here, Way};
use crate::gfx::roam::finds::{self, Find, GLINTS, MATERIALS, THINGS, TREASURES};
use crate::gfx::roam::hoard::{Hoard, BURIED, CHESTS, LOOSE};
use crate::gfx::roam::math::{add, lerp, scale, V3};
use crate::gfx::roam::survey::{Place, Plan};
use crate::gfx::roam::terrain::TerrainData;
use crate::gfx::roam::{props, Mesh, MAT_LAMP, MAT_MATT};
use crate::rules::goods::item;
use crate::rules::making::{self, CAKE, GUST, KEEPSAKES, MATERIAL, NEEDLE, TREASURE};
use crate::rules::{Reward, Stat};
use keepers::{keeper, Keeper, Lock, Ran, Spark};
use lying::{chance, lay_out, Lying};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Arc;
use wasm_bindgen::prelude::wasm_bindgen;

mod keepers;
mod lying;

/// What is kept of one land.
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Found {
    chests: [bool; CHESTS],
    treasures: [bool; TREASURES],
    /// The scraps of map held, and those followed to their end.
    scraps: [bool; BURIED],
    dug: [bool; BURIED],
    /// Chests, then treasures, come close enough to that the map has them.
    seen: Vec<usize>,
    /// The lights gathered of each chest's trail, a bit each.
    lights: [u16; CHESTS],
    /// Seconds spent in this land.
    time: f64,
    /// Squares of land gathered from, and when each has something again.
    bare: Vec<(i32, i32, u32)>,
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    lands: [Found; 6],
    /// What [Q] uses.
    hand: String,
    /// What is being gathered for: see `making::takes`.
    aim: String,
    /// Seconds left of a needle, and of a cake.
    needle: f64,
    cake: f64,
    /// Stray sparks caught.
    sparks: u32,
}

/// Seconds until a material is there again.
const REGROWS: f64 = 900.0;
/// Beacons that must burn before the great chest opens.
const FOR_GREAT: usize = 3;
/// How far off materials are drawn, and shown by a light alone (m): what is
/// common, less so and seldom; and what is being gathered for.
const SEEN: f64 = 36.0;
const GLIMPSED: [f64; MATERIALS] = [85.0, 95.0, 125.0];
const WANTED: f64 = 165.0;
/// So many gathered, each soon after the last (s), and that one is double.
const RUN: u32 = 6;
const RUN_GAP: f64 = 12.0;
/// What may be kept at hand.
const HANDY: [&str; 3] = [NEEDLE, GUST, CAKE];
/// From how far off a chest or a treasure is put on the map.
const NOTED: f64 = 32.0;
const NEEDLE_LASTS: f64 = 150.0;
const CAKE_LASTS: f64 = 240.0;

const fn glims(glims: u32, renown: u32) -> Reward {
    Reward {
        glims,
        renown,
        items: &[],
    }
}
/// What there is in a plain chest, a hidden one and the great one; and for
/// the rest. (About 150 glims and 50 renown a land: see DESIGN.md.)
const CHEST: [Reward; CHESTS] = {
    const fn r(glims: u32, items: &'static [(&'static str, u32)]) -> Reward {
        Reward {
            glims,
            renown: 0,
            items,
        }
    }
    [
        // (The first holds what leads to the next.)
        r(8, &[(NEEDLE, 1)]),
        r(8, &[("oil", 1)]),
        r(8, &[(GUST, 2)]),
        r(12, &[(NEEDLE, 1), (CAKE, 1)]),
        r(12, &[(GUST, 3)]),
        r(12, &[("flare", 2)]),
        r(12, &[("oil", 2)]),
        r(12, &[(CAKE, 2)]),
        r(12, &[(GUST, 2), ("flare", 1)]),
        Reward {
            glims: 30,
            renown: 10,
            items: &[("oil", 2), ("flare", 2)],
        },
    ]
};
const STRAY: Reward = glims(6, 0);
const BURIAL: Reward = glims(10, 3);
const FOUND: Reward = glims(0, 3);
const WHOLE: Reward = glims(38, 16);

/// Something on its way to whoever took it.
struct Flying {
    what: Find,
    from: Place,
    age: f64,
    /// Out of a chest: up first, and this long there.
    late: f64,
}

#[derive(Default)]
pub struct Finds {
    kept: Kept,
    land: usize,
    lying: Vec<Lying>,
    /// Those near enough to matter, looked for twice a second.
    close: Vec<usize>,
    look: f64,
    /// The land they were laid out on.
    laid: Option<Arc<TerrainData>>,
    flying: Vec<Flying>,
    /// How far open each chest is, dug ones after the others.
    lids: [f32; CHESTS + BURIED],
    next_hum: f64,
    /// Which of this land's materials are wanted, the nearest of them, and
    /// whether any was still short when last looked.
    want: [bool; MATERIALS],
    nearest: Option<usize>,
    /// What a trader still needs for what is being saved for.
    also: Vec<&'static str>,
    short: bool,
    /// How many were gathered one soon after another, and when the last was.
    run: (u32, f64),
    /// Locks that have been gone near, and the chests that they let open.
    locks: Vec<Lock>,
    freed: [bool; CHESTS],
    spark: Option<Spark>,
    /// Seconds until another stray comes by.
    stray: f64,
}

fn far(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

fn yaw_of(at: Place) -> f32 {
    ((at[0] * 0.37 + at[2] * 0.73).sin() * 3.1) as f32
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// What is still hidden in a land: what it is, its number there, and where.
#[derive(Clone, Copy, PartialEq)]
enum Hidden {
    Chest(usize),
    Treasure(usize),
    Mark(usize),
}

fn hidden<'a>(found: &'a Found, h: &'a Hoard) -> impl Iterator<Item = (Hidden, Place)> + 'a {
    let chests = (0..h.chests.len().min(CHESTS)).filter(|&k| !found.chests[k]);
    let loose = (0..h.treasures.len().min(LOOSE)).filter(|&k| !found.treasures[k]);
    let marks = (0..h.buried.len().min(BURIED)).filter(|&k| found.scraps[k] && !found.dug[k]);
    chests
        .map(|k| (Hidden::Chest(k), h.chests[k].at))
        .chain(loose.map(|k| (Hidden::Treasure(k), h.treasures[k])))
        .chain(marks.map(|k| (Hidden::Mark(k), h.buried[k])))
}

impl Part for Finds {
    fn id(&self) -> &'static str {
        "finds"
    }

    fn load(&mut self, kept: Value) {
        self.kept = serde_json::from_value(kept).unwrap_or_default();
    }
    fn save(&self) -> Value {
        serde_json::to_value(&self.kept).unwrap_or_default()
    }

    fn arrive(&mut self, here: &mut Here) {
        self.land = here.land();
        (self.laid, self.look, self.next_hum) = (None, 0.0, here.clock() + 3.0);
        self.lying.clear();
        self.close.clear();
        self.flying.clear();
        self.locks.clear();
        (self.freed, self.spark, self.stray) = ([false; CHESTS], None, 75.0);
        let f = &self.kept.lands[self.land];
        for (l, on) in self.lids.iter_mut().zip(f.chests.iter().chain(&f.dug)) {
            *l = if *on { 1.0 } else { 0.0 };
        }
        for c in here.plan().hoard.chests.iter().filter(|c| !c.afloat) {
            here.solid(here.grounded(c.at), 0.62, 0.75);
        }
    }

    fn step(&mut self, here: &mut Here) {
        let Some(land) = here.terrain() else { return };
        let now = {
            let f = self.found();
            f.time += here.dt;
            f.time
        };
        if self.laid.as_ref().is_none_or(|l| !Arc::ptr_eq(l, &land)) {
            self.lying = lay_out(self.land, &land, here.ways());
            let f = &mut self.kept.lands[self.land];
            f.bare.retain(|b| f64::from(b.2) > now);
            for l in &mut self.lying {
                let bare = f.bare.iter().find(|b| (b.0, b.1) == l.square);
                l.back = bare.map_or(0.0, |b| f64::from(b.2));
            }
            self.laid = Some(land);
            self.look = 0.0;
        }
        self.look -= here.dt;
        if self.look <= 0.0 {
            self.look = 0.5;
            self.look_out(here, now);
            let near = |l: &Lying| here.away(l.at) < self.glimpsed(l.which) + 15.0;
            self.close = (0..self.lying.len())
                .filter(|&k| near(&self.lying[k]))
                .collect();
        }
        self.flying.retain_mut(|f| {
            f.age += here.dt;
            f.age < 0.45 + f.late
        });
        for k in 0..self.lids.len() {
            let f = self.found();
            let open = if k < CHESTS {
                f.chests[k]
            } else {
                f.dug[k - CHESTS]
            };
            if open {
                self.lids[k] = (self.lids[k] + here.dt as f32 / 0.8).min(1.0);
            }
        }
        self.kept.cake = (self.kept.cake - here.dt).max(0.0);
        let plan = here.plan();
        if here.way() != Way::Glide {
            self.gather(here, now);
            self.follow(here, &plan);
            self.keep(here, &plan);
            self.open(here, &plan);
            self.dig(here, &plan);
        }
        self.sparks(here);
        self.pick_treasures(here, &plan);
        self.sense(here, &plan);
        self.use_hand(here);
    }

    fn does(&mut self, here: &mut Here, what: &Value) -> Result<Value, String> {
        if let Some(id) = what["make"].as_str() {
            let made = making::make_one(here.pack_mut(), id)?;
            if HANDY.contains(&made.0) {
                self.kept.hand = made.0.into();
            }
            if self.kept.aim == id {
                self.kept.aim.clear();
            }
            self.look = 0.0;
            here.sound("made");
            here.event(format!("got:{}:{}", made.0, made.1));
            here.event(format!("finds:made:{id}"));
            here.save();
            return Ok(json!(made.1));
        }
        if let Some(id) = what["hand"].as_str() {
            self.kept.hand = id.into();
            here.save();
            return Ok(Value::Null);
        }
        if what["next"].as_bool() == Some(true) {
            self.next_hand(here);
            return Ok(json!(self.kept.hand));
        }
        if let Some(id) = what["aim"].as_str() {
            self.kept.aim = id.into();
            (self.look, self.short) = (0.0, false);
            here.save();
            return Ok(Value::Null);
        }
        if let Some(all) = what["also"].as_array() {
            let ids = all.iter().filter_map(|i| Some(item(i.as_str()?)?.id));
            self.also = ids.collect();
            self.look = 0.0;
            return Ok(Value::Null);
        }
        if what["book"].as_bool() == Some(true) {
            let lands: Vec<_> = self.kept.lands.iter().map(told).collect();
            return Ok(
                json!({ "lands": lands, "hand": self.kept.hand, "aim": self.kept.aim, "sparks": self.kept.sparks }),
            );
        }
        Err("Nothing to do".into())
    }

    /// What is being gathered for, and how much of it there is.
    fn tell(&mut self, here: &mut Here) -> Value {
        let Some((name, needs)) = making::takes(here.pack(), &self.kept.aim) else {
            return Value::Null;
        };
        let have = |(id, n): &(&'static str, u32)| json!([id, here.pack().has(id).min(*n), n]);
        json!({ "name": name, "needs": needs.iter().map(have).collect::<Vec<_>>() })
    }

    fn draw(&mut self, here: &mut Here, set: &mut Set) {
        let plan = here.plan();
        let from = set.from;
        let rel = |q: Place| -> V3 {
            [
                (q[0] - from[0]) as f32,
                q[1] as f32,
                -(q[2] - from[2]) as f32,
            ]
        };
        let stand = |q: Place| rel(here.grounded(q));
        let (you, (s, c)) = (here.at(), here.looking().sin_cos());
        let v = View {
            you,
            eye: [you[0] - 5.0 * s, you[1], you[2] - 5.0 * c],
            lit: here.lit().iter().filter(|l| **l).count(),
            t: set.t,
            rel: &rel,
            stand: &stand,
        };
        let m = &mut set.mesh;
        self.draw_lying(m, &v);
        self.draw_chests(m, &v, &plan.hoard);
        self.draw_buried(m, &v, &plan.hoard);
        self.draw_treasures(m, &v, &plan.hoard);
        self.draw_flying(m, &v);
        for l in &self.locks {
            let c = plan.hoard.chests[l.chest].at;
            if far(v.you, c) < 120.0 {
                l.draw(m, v.t, &stand, stand(c));
            }
        }
        if let Some(s) = &self.spark {
            s.draw(m, v.t, &stand);
        }
        m.mat = MAT_MATT;
    }

    fn signs(&mut self, here: &mut Here) -> Vec<Sign> {
        let plan = here.plan();
        let f = &self.kept.lands[self.land];
        let seen = |k: usize| f.seen.contains(&k);
        let wanted = self.nearest.map(|k| &self.lying[k]).map(|l| Sign {
            kind: "gather",
            at: l.at,
            name: item(MATERIAL[self.land][l.which]).map(|i| i.name.into()),
        });
        let spark = self.spark.as_ref().map(|s| Sign {
            kind: "spark",
            at: s.at,
            name: None,
        });
        hidden(f, &plan.hoard)
            .filter_map(|(what, at)| {
                let (kind, name) = match what {
                    Hidden::Mark(_) => ("dig", "The cross on the scrap"),
                    Hidden::Chest(k) if seen(k) && plan.hoard.chests[k].grand == 2 => {
                        ("chest", "The great chest")
                    }
                    Hidden::Chest(k) if seen(k) => ("chest", "A chest, still shut"),
                    Hidden::Treasure(k) if seen(CHESTS + k) => ("treasure", "Something shining"),
                    _ => return None,
                };
                Some(Sign {
                    kind,
                    at,
                    name: Some(name.into()),
                })
            })
            .chain(wanted)
            .chain(spark)
            .collect()
    }

    fn goal(&mut self, here: &mut Here) -> Option<Goal> {
        if self.kept.needle <= 0.0 {
            return None;
        }
        let (what, at) = self.nearest(here)?;
        Some(Goal {
            title: "Follow the needle".into(),
            hint: match what {
                Hidden::Chest(_) => "It leans towards old wood and iron.",
                Hidden::Treasure(3) => "It leans upwards. You will want the glider.",
                Hidden::Treasure(_) => "It trembles, as near something loved.",
                Hidden::Mark(_) => "It leans at the ground.",
            }
            .into(),
            at: Some(("needle", at)),
        })
    }
}

/// What the page is told of a land.
fn told(f: &Found) -> Value {
    json!({
        "chests": f.chests,
        "treasures": f.treasures,
        "scraps": f.scraps,
        "dug": f.dug,
        "been": f.time > 0.0,
    })
}

impl Finds {
    fn found(&mut self) -> &mut Found {
        &mut self.kept.lands[self.land]
    }

    fn key(&self, what: &str, k: usize) -> String {
        format!("finds:{}:{what}:{k}", self.land)
    }

    fn fly(&mut self, what: Find, from: Place, late: f64) {
        self.flying.push(Flying {
            what,
            from,
            age: 0.0,
            late,
        });
    }

    fn glimpsed(&self, which: usize) -> f64 {
        if self.want[which] {
            WANTED
        } else {
            GLIMPSED[which]
        }
    }

    /// See what is still wanted for what they gather for, and where the
    /// nearest of it lies.
    fn look_out(&mut self, here: &mut Here, now: f64) {
        let takes = making::takes(here.pack(), &self.kept.aim);
        let needs = takes.map_or(&[][..], |t| t.1);
        let short = |id: &str| {
            needs
                .iter()
                .any(|(i, n)| *i == id && here.pack().has(i) < *n)
        };
        self.want = MATERIAL[self.land].map(|id| short(id) || self.also.contains(&id));
        let any = needs.iter().any(|n| short(n.0));
        self.nearest = (0..self.lying.len())
            .filter(|&k| self.want[self.lying[k].which] && self.lying[k].back <= now)
            .min_by(|&a, &b| {
                let away = |k: usize| here.away(self.lying[k].at);
                away(a).total_cmp(&away(b))
            });
        if self.short && !any && takes.is_some() {
            here.event(format!("finds:ready:{}", self.kept.aim));
        }
        self.short = any;
    }

    /// The next of what may be kept at hand, of those carried.
    fn next_hand(&mut self, here: &Here) {
        let at = HANDY.iter().position(|h| *h == self.kept.hand);
        let from = at.map_or(0, |k| k + 1);
        let next = (from..from + HANDY.len()).map(|k| HANDY[k % HANDY.len()]);
        if let Some(id) = next.into_iter().find(|id| here.pack().has(id) > 0) {
            self.kept.hand = id.into();
        }
    }

    /// Materials within reach are picked up in passing.
    fn gather(&mut self, here: &mut Here, now: f64) {
        let on_foot = here.way() == Way::Foot;
        let reach = here.stat(Stat::Reach) + if on_foot { 0.0 } else { 0.7 };
        for i in 0..self.close.len() {
            let l = &mut self.lying[self.close[i]];
            let near = here.away(l.at) < reach && (here.at()[1] - l.at[1]).abs() < 2.5;
            if !near || l.back > now {
                continue;
            }
            l.back = now + REGROWS;
            let (which, at, (x, z)) = (l.which, l.at, l.square);
            let back = l.back as u32;
            self.found().bare.push((x, z, back));
            // What is common comes by the pair now and then; and some have
            // the luck, or the cake, to get two of anything.
            let mut n = 1;
            if which == 0 && chance(x, z, 77) < 0.35 {
                n += 1;
            }
            if self.kept.cake > 0.0 || chance(x, z, now as u32) < here.stat(Stat::Luck) {
                n *= 2;
            }
            self.run = if now - self.run.1 < RUN_GAP {
                (self.run.0 % RUN + 1, now)
            } else {
                (1, now)
            };
            if self.run.0 == RUN {
                n *= 2;
                here.event("finds:run");
            }
            here.gather(MATERIAL[self.land][which], n);
            here.sound(&format!("pick{which}-{}", self.run.0));
            self.look = 0.0;
            self.fly(Find::Material(self.land, which), at, 0.0);
        }
    }

    /// The lights that lead to a chest warm the lantern as they are passed.
    fn follow(&mut self, here: &mut Here, plan: &Plan) {
        for (k, c) in plan.hoard.chests.iter().enumerate().take(CHESTS) {
            if self.found().chests[k] {
                continue;
            }
            for (i, l) in c.trail.iter().enumerate() {
                let new = self.found().lights[k] >> i & 1 == 0;
                if new && here.away(*l) < here.stat(Stat::Reach) + 0.8 && here.near(*l, 9.0) {
                    self.found().lights[k] |= 1 << i;
                    here.dim(-4.0);
                    let n = self.found().lights[k].count_ones();
                    here.sound(&format!("wisp{n}"));
                    here.save();
                }
            }
        }
    }

    /// Some of the land's materials, out of a chest at `at`.
    fn spill(&mut self, here: &mut Here, at: Place, what: [u32; 3]) {
        let mut late = 0.85;
        for (k, n) in what.into_iter().enumerate().filter(|w| w.1 > 0) {
            here.gather(MATERIAL[self.land][k], n);
            self.fly(Find::Material(self.land, k), at, late);
            late += 0.16;
        }
    }

    /// The locks of the chests they are near.
    fn keep(&mut self, here: &mut Here, plan: &Plan) {
        for (k, c) in plan.hoard.chests.iter().enumerate().take(CHESTS) {
            if keeper(k).is_none() || c.afloat || self.found().chests[k] || here.away(c.at) > 45.0 {
                continue;
            }
            let at = here.grounded(c.at);
            let Some(lock) = self.locks.iter_mut().find(|l| l.chest == k) else {
                if here.drawn() {
                    if let Some(l) = Lock::new(here, k, at) {
                        for q in &l.candles {
                            here.solid(q.at, 0.28, 1.0);
                        }
                        self.locks.push(l);
                    }
                }
                continue;
            };
            if lock.step(here, at) {
                here.sound("unlocked");
                here.event("finds:unlocked");
            }
            self.freed[k] |= lock.open;
            if keeper(k) == Some(Keeper::Spark)
                && !self.freed[k]
                && here.away(at) < 13.0
                && self.spark.as_ref().is_none_or(|s| s.of.is_none())
            {
                // Out of the keyhole, and off.
                let (you, away) = (here.at(), here.away(at).max(0.1));
                let past = |k: usize| at[k] + 5.0 * (at[k] - you[k]) / away;
                let out = here.grounded([past(0), at[1], past(2)]);
                here.sound("dart");
                self.spark = Some(Spark::new(out, Some((k, at))));
                here.event("finds:keyspark");
            }
        }
    }

    /// Sparks on the loose, and whether one was caught.
    fn sparks(&mut self, here: &mut Here) {
        let Some(s) = &mut self.spark else {
            let about = matches!(here.way(), Way::Foot | Way::Horse) && !here.carrying();
            let village = here.havens().iter().any(|v| here.away(*v) < 70.0);
            if about && here.drawn() {
                self.stray -= here.dt;
            }
            if self.stray <= 0.0 && about && !village {
                let seed = (here.clock() * 10.0) as u32;
                self.spark = Spark::stray(here, seed);
                self.stray = 8.0;
                if self.spark.is_some() {
                    self.stray = 150.0 + 100.0 * chance(seed as i32, 1, 2);
                    here.sound("dart");
                    here.event("finds:stray");
                }
            }
            return;
        };
        if s.of.is_some_and(|(_, home)| here.away(home) > 95.0) {
            // Back to its lock, to be tried again.
            self.spark = None;
            return;
        }
        match s.step(here) {
            Ran::On => {}
            Ran::Gone => self.spark = None,
            Ran::Caught => {
                let (at, of) = (s.at, s.of);
                self.spark = None;
                here.sound("snatched");
                here.dim(-25.0);
                if let Some((k, _)) = of {
                    self.freed[k] = true;
                    self.locks
                        .iter_mut()
                        .filter(|l| l.chest == k)
                        .for_each(|l| l.open = true);
                    here.event("finds:unlocked");
                    return;
                }
                self.kept.sparks += 1;
                let n = self.kept.sparks;
                here.give(&STRAY, "A stray spark");
                // (Every fifth had something with it.)
                self.spill(here, at, [2, 1, u32::from(n.is_multiple_of(5))]);
                here.event(format!("finds:spark:{n}"));
                here.save();
            }
        }
    }

    fn open(&mut self, here: &mut Here, plan: &Plan) {
        let chests = &plan.hoard.chests;
        let Some(k) = (0..chests.len().min(CHESTS)).find(|&k| {
            let c = &chests[k];
            !self.kept.lands[self.land].chests[k]
                && here.near(c.at, if c.afloat { 5.5 } else { 2.6 })
        }) else {
            return;
        };
        let c = &chests[k];
        let lit = here.lit().iter().filter(|l| **l).count();
        if c.grand == 2 && lit < FOR_GREAT {
            here.offer(format!(
                "Cold light holds it shut until {FOR_GREAT} beacons burn"
            ));
            return;
        }
        if let Some(l) = self.locks.iter().find(|l| l.chest == k && !l.open) {
            here.offer(l.says());
            return;
        }
        if !here.offer("[E] Open the chest") {
            return;
        }
        self.found().chests[k] = true;
        here.sound("chest");
        let key = self.key("chest", k);
        let why = ["A plain chest", "A hidden chest", "The great chest"][c.grand];
        here.give_once(&key, &CHEST[k], why);
        self.spill(here, c.at, [[2, 1, 0], [3, 2, 1], [0, 4, 3]][c.grand]);
        if k < BURIED && !self.found().scraps[k] {
            // The chests by the way hold the scraps of map.
            self.found().scraps[k] = true;
            here.say(
                None,
                "A scrap of map, with a cross on it. Your own map has it now.",
            );
        }
        if c.grand == 2 {
            self.take_treasure(here, TREASURES - 1, c.at, 1.3);
        }
        here.event(format!("finds:chest:{k}"));
        here.save();
    }

    fn dig(&mut self, here: &mut Here, plan: &Plan) {
        for (k, at) in plan.hoard.buried.iter().enumerate().take(BURIED) {
            let due = self.found().scraps[k] && !self.found().dug[k];
            if !due || !here.near(*at, 2.6) || !here.offer("[E] Dig here") {
                continue;
            }
            self.found().dug[k] = true;
            here.sound("dig");
            let key = self.key("dug", k);
            here.give_once(&key, &BURIAL, "What the scrap promised");
            self.spill(here, *at, [0, 2, 1]);
            here.event(format!("finds:dug:{k}"));
            here.save();
        }
    }

    fn pick_treasures(&mut self, here: &mut Here, plan: &Plan) {
        for (k, at) in plan.hoard.treasures.iter().enumerate().take(LOOSE) {
            // (The one in the air is caught in passing.)
            let (r, up) = if k == 3 { (6.0, 6.0) } else { (1.9, 3.5) };
            let near = here.away(*at) < r && (here.at()[1] - at[1]).abs() < up;
            if near && !self.found().treasures[k] {
                self.take_treasure(here, k, [at[0], at[1] + 0.9, at[2]], 0.0);
            }
        }
    }

    fn take_treasure(&mut self, here: &mut Here, k: usize, from: Place, late: f64) {
        self.found().treasures[k] = true;
        let id = TREASURE[self.land][k];
        self.fly(Find::Treasure(self.land, k), from, late);
        let key = self.key("treasure", k);
        if here.give_once(&key, &FOUND, "") {
            here.pack_mut().put(id, 1);
        }
        let n = self.found().treasures.iter().filter(|t| **t).count();
        here.sound("treasure");
        here.event(format!("finds:treasure:{id}:{n}"));
        let key = self.key("set", 0);
        if n == TREASURES && here.give_once(&key, &WHOLE, "A shelf filled") {
            here.pack_mut().put(KEEPSAKES[self.land], 1);
            here.event(format!("finds:set:{}", KEEPSAKES[self.land]));
        }
        here.save();
    }

    fn nearest(&self, here: &Here) -> Option<(Hidden, Place)> {
        let plan = here.plan();
        hidden(&self.kept.lands[self.land], &plan.hoard)
            .min_by(|a, b| here.away(a.1).total_cmp(&here.away(b.1)))
    }

    /// Hidden things are heard before they are seen, and put on the map
    /// once they are.
    fn sense(&mut self, here: &mut Here, plan: &Plan) {
        if here.clock() < self.next_hum {
            return;
        }
        self.next_hum = here.clock() + 0.5;
        let near = self.nearest(here);
        here.set_scent(near.map(|n| n.1));
        let Some((what, at)) = near else {
            return;
        };
        let (away, reach) = (here.away(at), here.stat(Stat::Sense));
        if away < reach {
            let close = 1.0 - away / reach;
            here.sound(&format!("hum{}", (close * 5.0) as u32));
            self.next_hum = here.clock() + 5.0 - 3.8 * close;
        }
        let k = match what {
            Hidden::Chest(k) => k,
            Hidden::Treasure(k) => CHESTS + k,
            Hidden::Mark(_) => return,
        };
        let noted = if k == CHESTS + 3 { 90.0 } else { NOTED };
        if away < noted && !self.found().seen.contains(&k) {
            self.found().seen.push(k);
            if k < CHESTS && plan.hoard.chests[k].grand == 2 {
                here.event("finds:great");
            }
        }
    }

    /// What is kept at hand, on [Q].
    fn use_hand(&mut self, here: &mut Here) {
        self.kept.needle = (self.kept.needle - here.dt).max(0.0);
        if here.pack().has(&self.kept.hand) == 0 {
            self.next_hand(here);
        }
        let id = self.kept.hand.clone();
        let n = here.pack().has(&id);
        if n == 0 {
            return;
        }
        let more = HANDY.iter().filter(|h| here.pack().has(h) > 0).count() > 1;
        let of = |name: &str| format!("{name} ({n}){}", if more { "  [R] next" } else { "" });
        #[allow(clippy::collapsible_match)]
        match id.as_str() {
            GUST if here.way() != Way::Boat => {
                if here.tool(of("Bottled gust")) && here.take(GUST, 1) {
                    here.lift(30.0);
                    here.gust(1.0);
                    here.sound("gust");
                    here.save();
                }
            }
            NEEDLE if self.kept.needle <= 0.0 => {
                if here.tool(of("Straw needle")) {
                    if self.nearest(here).is_none() {
                        here.say(
                            None,
                            "The needle lies still. This land has no more to show it.",
                        );
                    } else if here.take(NEEDLE, 1) {
                        self.kept.needle = NEEDLE_LASTS;
                        here.sound("note");
                        here.save();
                    }
                }
            }
            CAKE if self.kept.cake <= 0.0 => {
                if here.tool(of("Linden cake")) && here.take(CAKE, 1) {
                    self.kept.cake = CAKE_LASTS;
                    here.say(
                        None,
                        "Honey, and something of the tree. For a while, two of all you gather.",
                    );
                    here.sound("note");
                    here.save();
                }
            }
            _ => {}
        }
    }
}

/// Where everything is drawn from.
struct View<'a> {
    you: Place,
    /// About where it is looked at from, behind them.
    eye: Place,
    lit: usize,
    t: f32,
    /// A place in the mesh's own terms, as it is and brought to the ground.
    rel: &'a dyn Fn(Place) -> V3,
    stand: &'a dyn Fn(Place) -> V3,
}

impl Finds {
    fn draw_lying(&self, m: &mut Mesh, v: &View) {
        let now = self.kept.lands[self.land].time;
        for l in self.close.iter().map(|k| &self.lying[*k]) {
            let away = far(v.you, l.at);
            let glimpsed = self.glimpsed(l.which);
            if away > glimpsed || l.back > now {
                continue;
            }
            let p = (v.stand)(l.at);
            let c = GLINTS[l.which];
            let turn = yaw_of(l.at);
            if away < SEEN {
                finds::model(Find::Material(self.land, l.which)).set(m, p, turn, 1.15);
                finds::glint(m, add(p, [0.0, 0.62, 0.0]), 0.2, v.t + turn, c);
            } else {
                // A spark that comes and goes, fading in as you come nearer.
                let k = (1.0 - (away - SEEN) / (glimpsed - SEEN)) as f32;
                let k = 0.4 + k * (0.5 + 0.5 * (v.t * 2.1 + turn * 9.0).sin());
                m.mat = MAT_LAMP;
                // What is wanted, and what is seldom, shows larger.
                let size = [0.06, 0.07, 0.1][l.which] * if self.want[l.which] { 1.8 } else { 1.0 };
                props::speck(m, add(p, [0.0, 0.6, 0.0]), size * k, scale(c, k));
            }
        }
    }

    fn draw_chests(&self, m: &mut Mesh, v: &View, hoard: &Hoard) {
        let found = &self.kept.lands[self.land];
        for (k, c) in hoard.chests.iter().enumerate().take(CHESTS) {
            let open = found.chests[k];
            for (i, q) in c.trail.iter().enumerate() {
                if open || found.lights[k] >> i & 1 == 1 || far(v.you, *q) > 95.0 {
                    continue;
                }
                let s = i as f32 * 1.3;
                // (Over water, not its bed.)
                let (a, b) = ((v.stand)(*q), (v.rel)(*q));
                let p = props::wisp_at([a[0], a[1].max(b[1]) + 1.1, a[2]], s, v.t);
                m.mat = MAT_LAMP;
                let c = lerp([0.36, 0.62, 0.70], GLINTS[3], i as f32 / 8.0);
                // (Next to nothing by the eye, where it would fill the view.)
                let size = ((far(v.eye, *q) - 1.0) / 4.0).clamp(0.0, 1.0) as f32;
                props::speck(m, p, size * (0.1 + 0.02 * (v.t * 3.0 + s).sin()), c);
            }
            if far(v.you, c.at) > 170.0 {
                continue;
            }
            let yaw = yaw_of(c.at);
            let p = if c.afloat {
                let bob = 0.05 + 0.06 * (v.t * 1.1 + k as f32).sin();
                let p = add((v.rel)(c.at), [0.0, bob, 0.0]);
                finds::raft(m, p, yaw);
                add(p, [0.0, 0.1, 0.0])
            } else {
                (v.stand)(c.at)
            };
            finds::chest_at(m, p, yaw, c.grand, ease(self.lids[k]));
            if open {
                continue;
            }
            let cold = c.grand == 2 && v.lit < FOR_GREAT;
            let locked = keeper(k).is_some() && !c.afloat && !self.freed[k];
            let colour = if cold || locked {
                [0.12, 0.50, 0.75]
            } else {
                GLINTS[3]
            };
            finds::glint(m, add(p, [0.0, 1.05, 0.0]), 0.45, v.t, colour);
            if c.grand == 2 {
                finds::glint(m, add(p, [0.0, 1.5, 0.0]), 0.8, -0.7 * v.t, colour);
            }
        }
    }

    fn draw_buried(&self, m: &mut Mesh, v: &View, hoard: &Hoard) {
        let found = &self.kept.lands[self.land];
        for (k, q) in hoard.buried.iter().enumerate().take(BURIED) {
            if !found.scraps[k] || far(v.you, *q) > 120.0 {
                continue;
            }
            let (p, yaw) = ((v.stand)(*q), yaw_of(*q));
            finds::model(Find::Mound).set(m, p, yaw, 1.0);
            if found.dug[k] {
                let up = ease(self.lids[CHESTS + k]);
                let rise = add(p, [0.0, 0.55 * up - 0.5, 0.0]);
                finds::chest_at(m, rise, yaw, 0, (up * 2.0 - 1.0).max(0.0));
            } else {
                finds::glint(m, add(p, [0.0, 0.9, 0.0]), 0.5, v.t, GLINTS[2]);
            }
        }
    }

    fn draw_treasures(&self, m: &mut Mesh, v: &View, hoard: &Hoard) {
        let found = &self.kept.lands[self.land];
        for (k, q) in hoard.treasures.iter().enumerate().take(LOOSE) {
            let sight = if k == 3 { 420.0 } else { 120.0 };
            if found.treasures[k] || far(v.you, *q) > sight {
                continue;
            }
            let what = Find::Treasure(self.land, k);
            if k != 3 {
                finds::shown(m, what, add((v.stand)(*q), [0.0, 0.95, 0.0]), v.t);
                continue;
            }
            // Up in the air it hangs among paper lanterns, to be seen.
            let p = add((v.rel)(*q), [0.0, 1.0, 0.0]);
            finds::shown(m, what, p, v.t);
            for s in 0..3 {
                let a = v.t * 0.3 + s as f32 * 2.094;
                let by = [1.7 * a.cos(), 0.5 + 0.3 * (a * 2.0).sin(), 1.7 * a.sin()];
                props::sky_lantern(m, add(p, by), a, scale(props::EMBER, 0.8));
            }
        }
    }

    fn draw_flying(&self, m: &mut Mesh, v: &View) {
        let to = add((v.rel)(v.you), [0.0, 1.1, 0.0]);
        for f in &self.flying {
            let go = ((f.age - f.late) / 0.45).clamp(0.0, 1.0) as f32;
            let (mut from, mut size) = ((v.rel)(f.from), 1.0);
            if f.late > 0.0 {
                // Out of the lid once it is up, and over it.
                let out = ease(((f.age - 0.3) / (f.late - 0.3)).clamp(0.0, 1.0) as f32);
                let (s, c) = (f.late as f32 * 9.0).sin_cos();
                let by = [0.5 * out * c, 0.4 + 1.3 * out, 0.5 * out * s];
                from = add((v.stand)(f.from), by);
                size = out;
            }
            let hop = 0.8 * (go * std::f32::consts::PI).sin();
            let p = add(lerp(from, to, go * go), [0.0, hop, 0.0]);
            finds::model(f.what).set(m, p, 5.0 * f.age as f32, size * (0.9 - 0.75 * go));
        }
    }
}

/// A picture for the page of an item of this part's: a material, a treasure,
/// something made, or "chest0" to "chest2". `side` points across, four bytes each; empty if
/// there is none.
#[wasm_bindgen]
pub fn find_picture(id: &str, side: usize) -> Vec<u8> {
    let among = |all: &[&[&str]]| {
        all.iter()
            .enumerate()
            .find_map(|(l, ids)| Some((l, ids.iter().position(|i| *i == id)?)))
    };
    let materials: Vec<&[&str]> = MATERIAL.iter().map(|l| &l[..]).collect();
    let treasures: Vec<&[&str]> = TREASURE.iter().map(|l| &l[..]).collect();
    let what = if let Some(k) = THINGS.iter().position(|t| *t == id) {
        Find::Thing(k)
    } else if let Some((l, k)) = among(&materials) {
        Find::Material(l, k)
    } else if let Some((l, k)) = among(&treasures) {
        Find::Treasure(l, k)
    } else if let Some(k) = id.strip_prefix("chest").and_then(|k| k.parse().ok()) {
        Find::Chest(k)
    } else {
        return Vec::new();
    };
    finds::picture(what, side.clamp(16, 256))
}
