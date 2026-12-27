//! The creatures of each land: they graze, look up when someone comes, bolt
//! from whoever rushes them and come to whoever stands still. Each kind can
//! be got to know once, and some do a good turn after that.

use super::{Part, Set};
use crate::game::{Here, Way};
use crate::gfx::roam::survey::Place;
use crate::gfx::roam::wild::{self as shapes, Aloft, Doing, Kind};
use crate::rules::goods::item;
use crate::rules::making::MATERIAL;
use crate::rules::Reward;
use crate::world::TimeOfDay;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::f64::consts::{PI, TAU};

mod life;
mod sea;

use life::{Band, Mood};
use sea::{Leaps, Pod};

/// Each land's three.
const LANDS: [[Kind; 3]; 6] = [
    [Kind::Hare, Kind::Fallow, Kind::Owl],
    [Kind::Swan, Kind::Heron, Kind::Otter],
    [Kind::Marmot, Kind::Chamois, Kind::Eagle],
    [Kind::Gull, Kind::Flamingo, Kind::Dolphin],
    [Kind::Sika, Kind::Crane, Kind::Fox],
    [Kind::WhiteFox, Kind::WhiteHare, Kind::Whale],
];

/// For getting to know one, and for knowing all three of a land.
const KNOWN: Reward = Reward {
    glims: 10,
    renown: 4,
    items: &[],
};
const ALL_THREE: Reward = Reward {
    glims: 20,
    renown: 8,
    items: &[],
};

/// Across the squares of land that hold one band at most (m), and how far
/// off they are looked after and drawn.
const SQUARE: f64 = 128.0;
const TENDED: f64 = 290.0;
const DRAWN: f64 = 230.0;
/// The most corners a frame.
const CORNERS: usize = 19_000;

/// Where a kind lives.
#[derive(Clone, Copy, PartialEq)]
pub enum Likes {
    /// Open ground, dry.
    Open,
    /// Open ground with trees near it.
    Edges,
    /// Steep ground, high up.
    Crags,
    /// Within reach of the water, dry or just in it.
    Beach,
    Shallows,
    /// Water to swim in, not far from the land.
    Water,
}

/// How a kind goes on.
pub struct Habit {
    pub likes: Likes,
    /// How many go together.
    pub band: (u32, u32),
    /// How far off it notices someone on foot (m), and how fast it bolts and
    /// how fast it ambles (m/s).
    pub hears: f64,
    pub bolts: f64,
    pub ambles: f64,
    /// How far from each other they keep.
    pub apart: f64,
    /// How often a square that suits it has it.
    pub often: f64,
}

pub fn habit(kind: Kind) -> Habit {
    use Likes::*;
    let h = |likes, band, hears, bolts, ambles, apart, often| Habit {
        likes,
        band,
        hears,
        bolts,
        ambles,
        apart,
        often,
    };
    match kind {
        Kind::Hare => h(Open, (2, 4), 26.0, 14.0, 0.7, 4.0, 0.55),
        Kind::WhiteHare => h(Open, (2, 4), 24.0, 14.0, 0.7, 4.0, 0.55),
        Kind::Fallow => h(Edges, (4, 7), 38.0, 12.5, 0.7, 3.2, 0.60),
        Kind::Sika => h(Open, (3, 6), 26.0, 11.5, 0.7, 3.2, 0.65),
        Kind::Chamois => h(Crags, (3, 6), 40.0, 11.0, 0.7, 3.4, 0.70),
        Kind::Marmot => h(Open, (3, 5), 30.0, 5.5, 0.5, 3.4, 0.60),
        Kind::Fox | Kind::WhiteFox => h(Open, (1, 1), 24.0, 11.0, 1.3, 3.0, 0.55),
        Kind::Swan => h(Water, (2, 5), 20.0, 9.5, 0.6, 3.0, 0.70),
        Kind::Heron => h(Shallows, (1, 2), 34.0, 9.5, 0.35, 7.0, 0.80),
        Kind::Flamingo => h(Shallows, (7, 12), 32.0, 10.5, 0.35, 1.7, 0.90),
        Kind::Crane => h(Open, (2, 4), 34.0, 10.0, 0.5, 2.8, 0.50),
        Kind::Gull => h(Beach, (6, 11), 13.0, 9.0, 0.5, 1.8, 0.75),
        Kind::Otter => h(Water, (1, 2), 14.0, 5.0, 1.4, 1.6, 0.60),
        Kind::Owl => h(Open, (1, 1), 0.0, 6.0, 6.0, 0.0, 0.55),
        Kind::Eagle => h(Open, (1, 1), 0.0, 11.0, 11.0, 0.0, 0.45),
        // (These two are the sea's: see `sea`.)
        Kind::Dolphin | Kind::Whale => h(Water, (0, 0), 0.0, 0.0, 0.0, 0.0, 0.0),
    }
}

/// What it is called here, for the prompt.
fn called(kind: Kind) -> &'static str {
    match kind {
        Kind::Hare | Kind::WhiteHare => "hare",
        Kind::Fallow | Kind::Sika => "deer",
        Kind::Chamois => "chamois",
        Kind::Marmot => "marmot",
        Kind::Fox | Kind::WhiteFox => "fox",
        Kind::Swan => "swan",
        Kind::Heron => "heron",
        Kind::Flamingo => "flamingo",
        Kind::Crane => "crane",
        Kind::Gull => "gull",
        Kind::Otter => "otter",
        Kind::Owl => "owl",
        Kind::Eagle => "eagle",
        Kind::Dolphin => "dolphin",
        Kind::Whale => "whale",
    }
}

/// A number from 0 to 1, always the same for the same three.
fn chance(i: i32, j: i32, salt: u32) -> f64 {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B1)
        ^ (j as u32).wrapping_mul(0x85EB_CA77)
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    f64::from(h ^ (h >> 15)) / f64::from(u32::MAX)
}

fn far(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

fn ease(from: f64, to: f64, rate: f64, dt: f64) -> f64 {
    from + (to - from) * (1.0 - (-rate * dt).exp())
}

fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

fn toward(a: Place, b: Place) -> f64 {
    (b[0] - a[0]).atan2(b[2] - a[2])
}

/// The player, as a creature sees them.
pub struct Seen {
    pub at: Place,
    /// How much of a fright they are: nought stood still, one at a walk.
    pub fuss: f64,
    /// Seconds they have stood still, and whether they are on foot.
    pub still: f64,
    pub on_foot: bool,
    pub way: Way,
}

/// What a band asks of the game this frame.
#[derive(Default)]
pub struct Asks {
    pub sounds: Vec<(&'static str, Place)>,
    /// Someone it has let come near enough to know it.
    pub known: bool,
    /// Something laid at their feet.
    pub gift: bool,
}

#[derive(Default)]
pub struct Wild {
    /// Those known, by land and number.
    known: BTreeSet<(usize, usize)>,
    land: usize,
    bands: Vec<Band>,
    /// The squares looked at, near enough to matter.
    looked: BTreeSet<(i32, i32)>,
    next_look: f64,
    pod: Option<Pod>,
    leaps: Leaps,
    still: f64,
    was: Place,
    /// Small lights over one just come to know them: where, and since when.
    glad: Option<(Place, f32, f64)>,
    told_alert: bool,
    /// The kind being met for the first time, while it is looked at from
    /// the side.
    meeting: Option<Kind>,
    next_gift: f64,
}

impl Wild {
    fn knows(&self, kind: Kind) -> bool {
        let k = LANDS[self.land].iter().position(|x| *x == kind);
        k.is_some_and(|k| self.known.contains(&(self.land, k)))
    }

    /// Look over the land about them for where bands would be.
    fn look(&mut self, here: &Here) {
        let you = here.at();
        let near = |c: &(i32, i32)| {
            let mid = [
                (f64::from(c.0) + 0.5) * SQUARE,
                0.0,
                (f64::from(c.1) + 0.5) * SQUARE,
            ];
            far(mid, you) < TENDED + SQUARE
        };
        self.looked.retain(near);
        self.bands.retain(|b| far(b.home, you) < TENDED + SQUARE);
        let mid = ((you[0] / SQUARE).floor(), (you[2] / SQUARE).floor());
        let mid = (mid.0 as i32, mid.1 as i32);
        for dj in -2..=2 {
            for di in -2..=2 {
                let c = (mid.0 + di, mid.1 + dj);
                if self.looked.contains(&c) || !near(&c) {
                    continue;
                }
                self.looked.insert(c);
                if let Some(band) = self.settle(here, c) {
                    self.bands.push(band);
                }
            }
        }
    }

    /// The band of square `c`, if any kind of the land's likes it there.
    fn settle(&self, here: &Here, c: (i32, i32)) -> Option<Band> {
        let kinds = LANDS[self.land];
        let salt = 7000 + 100 * self.land as u32;
        let first = (chance(c.0, c.1, salt) * 3.0) as usize;
        for turn in 0..3 {
            let kind = kinds[(first + turn) % 3];
            let h = habit(kind);
            if chance(c.0, c.1, salt + 1 + turn as u32) > h.often {
                continue;
            }
            // (The water's edge is harder to come upon.)
            let tries = match h.likes {
                Likes::Open | Likes::Edges => 10,
                _ => 60,
            };
            for k in 0..tries {
                let r = |n: u32| chance(c.0, c.1, salt + 1000 + 2 * k + n + 200 * turn as u32);
                let (x, z) = (
                    (f64::from(c.0) + 0.08 + 0.84 * r(0)) * SQUARE,
                    (f64::from(c.1) + 0.08 + 0.84 * r(1)) * SQUARE,
                );
                // (Not under someone's nose.)
                if far([x, 0.0, z], here.at()) < 30.0 {
                    continue;
                }
                if let Some(at) = life::suits(here, h.likes, x, z) {
                    return Some(Band::new(here, kind, at, (c.0 * 31 + c.1) as u32));
                }
            }
        }
        None
    }

    fn meet(&mut self, here: &mut Here, kind: Kind, at: Place) {
        let Some(k) = LANDS[self.land].iter().position(|x| *x == kind) else {
            return;
        };
        if !self.known.insert((self.land, k)) {
            return;
        }
        self.glad = Some((at, shapes::tall(kind), here.clock()));
        here.event(format!("wild:met:{}:{k}", self.land));
        here.give_once(&format!("wild:{}:{k}", self.land), &KNOWN, "");
        if (0..3).all(|k| self.known.contains(&(self.land, k))) {
            let why = "All three of this land's creatures know you";
            here.give_once(&format!("wild:{}:all", self.land), &ALL_THREE, why);
            here.event(format!("wild:all:{}", self.land));
        }
        here.sound("friend");
        here.save();
    }

    /// The things only a friend does.
    fn good_turns(&mut self, here: &mut Here) {
        // An eagle turns where the air goes up, and a glider rises there too,
        // friend or not: that is how it is got to know.
        if here.way() == Way::Glide {
            let you = here.at();
            for b in &self.bands {
                if b.kind == Kind::Eagle {
                    let k = 1.0 - far(b.home, you) / 34.0;
                    if k > 0.0 && you[1] < b.home[1] + 95.0 {
                        here.warm_air(9.0 * k.sqrt());
                    }
                }
            }
        }
        // A fox who knows them goes ahead to whatever is hidden nearest.
        let fox = if self.land == 5 {
            Kind::WhiteFox
        } else {
            Kind::Fox
        };
        if self.knows(fox) {
            let scent = here.scent().filter(|p| here.away(*p) < 190.0);
            for b in &mut self.bands {
                if b.kind == fox {
                    b.leads = scent;
                }
            }
        }
    }
}

impl Part for Wild {
    fn id(&self) -> &'static str {
        "wild"
    }

    fn load(&mut self, kept: Value) {
        let known = kept["known"].as_array().cloned().unwrap_or_default();
        self.known = (known.iter())
            .filter_map(|k| Some((k[0].as_u64()? as usize, k[1].as_u64()? as usize)))
            .filter(|k| k.0 < 6 && k.1 < 3)
            .collect();
    }
    fn save(&self) -> Value {
        json!({ "known": self.known })
    }

    fn arrive(&mut self, here: &mut Here) {
        *self = Wild {
            known: std::mem::take(&mut self.known),
            land: here.land(),
            told_alert: self.told_alert,
            was: here.at(),
            next_gift: here.clock() + 20.0,
            ..Wild::default()
        };
        self.pod = Pod::of(here, LANDS[self.land][2]);
    }

    fn step(&mut self, here: &mut Here) {
        if here.dt <= 0.0 || !here.drawn() {
            return;
        }
        let you = here.at();
        // (Pushed or put somewhere counts as moving, too.)
        let went = far(you, self.was) / here.dt.max(1e-3);
        self.was = you;
        let went = went.min(30.0);
        self.still = if went < 0.6 {
            self.still + here.dt
        } else {
            0.0
        };
        let way = here.way();
        let loud = match way {
            Way::Foot => 1.0,
            Way::Horse => 0.9,
            Way::Boat => 0.45,
            Way::Glide => 0.35,
        };
        let seen = Seen {
            at: you,
            fuss: went / 5.6 * loud,
            still: self.still,
            on_foot: way == Way::Foot,
            way,
        };
        if here.clock() > self.next_look {
            self.next_look = here.clock() + 0.7;
            self.look(here);
        }
        self.good_turns(here);
        let busy = here.pressing().is_some() || here.carrying();
        let mut bands = std::mem::take(&mut self.bands);
        for b in &mut bands {
            let knows = self.knows(b.kind);
            let mut asks = Asks::default();
            let was = b.mood;
            b.step(here, &seen, knows, &mut asks);
            if was == Mood::Easy && b.mood == Mood::Wary && !self.told_alert && !busy {
                self.told_alert = true;
                here.event("wild:wary");
            }
            for (name, at) in asks.sounds {
                call(here, name, at);
            }
            if busy {
                continue;
            }
            if let Some((k, reach)) = b.within_reach(&seen) {
                let words = match b.kind {
                    Kind::Sika => "[E] Bow to the deer".to_string(),
                    kind if knows => format!("[E] Say good evening to the {}", called(kind)),
                    kind => format!("[E] Hold out your hand to the {}", called(kind)),
                };
                if reach && here.offer(words) {
                    if b.kind == Kind::Sika {
                        here.bow();
                    }
                    b.greeted(k);
                    self.meeting = (!knows).then_some(b.kind);
                    asks.known = true;
                }
            }
            if self.meeting == Some(b.kind) {
                if b.kind != Kind::Sika && b.greeting(2.4).is_some() {
                    here.hold_hand_out();
                }
                if let Some(one) = b.greeting(3.6) {
                    from_the_side(here, one.at);
                } else if b.is_greeted() {
                    self.meeting = None;
                }
            }
            if asks.known {
                let at = b.nearest(you).map_or(b.home, |k| b.all[k].at);
                if knows {
                    self.glad
                        .get_or_insert((at, shapes::tall(b.kind), here.clock()));
                }
                self.meet(here, b.kind, at);
            }
            if asks.gift && here.clock() > self.next_gift {
                self.next_gift = here.clock() + 200.0;
                let id = MATERIAL[self.land][0];
                if item(id).is_some() {
                    here.event("wild:gift");
                    here.gather(id, 1);
                }
            }
        }
        self.bands = bands;
        if let Some(mut pod) = self.pod.take() {
            let mut asks = Asks::default();
            let kind = pod.kind;
            pod.step(here, &seen, self.knows(kind), &mut asks);
            for (name, at) in asks.sounds {
                call(here, name, at);
            }
            if asks.known {
                self.meet(here, kind, pod.at);
            }
            self.pod = Some(pod);
        }
        let mut heard = Vec::new();
        self.leaps.step(here, &mut heard);
        for at in heard {
            call(here, "plop", at);
        }
        if (self.glad).is_some_and(|g| here.clock() - g.2 > 2.6) {
            self.glad = None;
        }
    }

    fn does(&mut self, here: &mut Here, what: &Value) -> Result<Value, String> {
        if what["book"].as_bool() == Some(true) {
            let of =
                |l: usize| -> Vec<bool> { (0..3).map(|k| self.known.contains(&(l, k))).collect() };
            return Ok(json!((0..6).map(of).collect::<Vec<_>>()));
        }
        // (For the tests in tools/play: what is where.)
        if what["where"].as_bool() == Some(true) {
            let mut all: Vec<_> = (self.bands.iter())
                .map(|b| {
                    let near = b.nearest(here.at()).map_or(b.home, |k| b.all[k].at);
                    json!({
                        "kind": format!("{:?}", b.kind), "at": near, "home": b.home,
                        "mood": format!("{:?}", b.mood), "nerve": b.nerve, "n": b.all.len(),
                        "away": here.away(near),
                    })
                })
                .collect();
            if let Some(p) = &self.pod {
                all.push(json!({
                    "kind": format!("{:?}", p.kind), "at": p.at, "home": p.home,
                    "mood": "Easy", "nerve": 0, "n": 1, "away": here.away(p.at),
                }));
            }
            return Ok(json!(all));
        }
        Err("Nothing to do".into())
    }

    fn draw(&mut self, here: &mut Here, set: &mut Set) {
        if !here.drawn() {
            return;
        }
        let (you, (ls, lc)) = (here.eye(), here.looking().sin_cos());
        // Near things first, and nothing behind the view.
        let seen = |p: Place| {
            let (x, z) = (p[0] - you[0], p[2] - you[2]);
            let off = x.hypot(z);
            (off < DRAWN && (off < 14.0 || x * ls + z * lc > 0.35 * off)).then_some(off)
        };
        let before = set.mesh.v.len();
        if let Some(pod) = &self.pod {
            pod.draw(set, &seen, here.clock());
        }
        self.leaps.draw(set);
        let mut all: Vec<(f64, &Band, usize)> = Vec::new();
        for b in &self.bands {
            for (k, a) in b.all.iter().enumerate() {
                if let Some(off) = seen(a.at) {
                    all.push((off, b, k));
                }
            }
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (off, b, k) in all {
            if (set.mesh.v.len() - before) / 10 > CORNERS {
                break;
            }
            let c = &b.all[k];
            if c.hidden > 0.98 {
                continue;
            }
            let at = set.rel(c.at);
            let off = off as f32;
            if b.flies() {
                let frame = shapes::stood(at, c.heading as f32, c.pitch as f32, c.roll as f32);
                let d = Aloft {
                    fly: c.fly as f32,
                    beat: c.beat as f32,
                    flap: c.flap as f32,
                    feed: c.graze as f32,
                    look: c.look as f32,
                    dance: c.dance as f32,
                    stride: c.stride as f32,
                    speed: c.speed as f32,
                    afloat: b.kind == Kind::Swan,
                    size: c.size as f32,
                    off,
                };
                shapes::bird(&mut set.mesh, b.kind, &frame, &d);
            } else {
                let mut at = at;
                at[1] -= (c.hidden * 0.7) as f32;
                let frame = shapes::stood(at, c.heading as f32, c.pitch as f32, 0.0);
                let d = Doing {
                    stride: c.stride as f32,
                    speed: c.speed as f32,
                    graze: c.graze as f32,
                    look: c.look as f32,
                    sit: c.sit as f32,
                    bow: c.dance as f32,
                    swim: b.kind == Kind::Otter,
                    buck: k == 0 && b.all.len() > 2,
                    size: c.size as f32,
                    t: (here.clock() % 600.0) as f32 + c.seed as f32 * 9.0,
                    off,
                };
                shapes::beast(&mut set.mesh, b.kind, &frame, &d);
                if off < 70.0 && b.kind != Kind::Otter && c.hidden < 0.3 {
                    let (wide, long) = shapes::broad(b.kind);
                    let z = c.size as f32;
                    set.shade(c.at, c.heading, wide * z, long * z);
                }
            }
        }
        if let Some((at, size, since)) = self.glad {
            let at = set.rel(at);
            let age = ((here.clock() - since) / 2.6) as f32;
            shapes::glad(&mut set.mesh, at, size, age);
        }
    }
}

/// The two of them seen from the side, the player held still and facing it.
fn from_the_side(here: &mut Here, it: Place) {
    let you = here.at();
    let to = toward(you, it);
    here.hold();
    here.face(to);
    let away = far(you, it);
    let mid = [
        (you[0] + it[0]) / 2.0,
        you[1].min(it[1]) + 0.85,
        (you[2] + it[2]) / 2.0,
    ];
    // From whichever side is open; from behind, if neither is.
    let off = 2.7 + 0.5 * away;
    for side in [1.25, -1.25] {
        let (s, c) = (to + side).sin_cos();
        let at = |r: f64| [mid[0] + r * s, mid[1] + 0.25, mid[2] + r * c];
        let open = |r: f64| {
            let p = at(r);
            !here.wall(p)
                && !here.blocked(p)
                && here.ground(p[0], p[2]).is_none_or(|g| g < p[1] - 0.3)
        };
        if [0.4, 0.7, 1.0].iter().all(|k| open(k * off)) {
            here.watch(at(off), mid);
            return;
        }
    }
}

/// A sound from `at`, on the side it is on.
fn call(here: &mut Here, name: &str, at: Place) {
    if here.away(at) > 130.0 {
        return;
    }
    let side = wrap(toward(here.at(), at) - here.looking()).sin();
    let on = match side {
        s if s < -0.35 => "-left",
        s if s > 0.35 => "-right",
        _ => "",
    };
    here.sound(&format!("{name}{on}"));
}

/// Whether it is dark enough for what goes about by night.
fn dark(here: &Here) -> bool {
    here.hour() != TimeOfDay::Day
}
