//! The branch roads between the villages: lamps that catch from the lantern
//! of whoever goes by and burn for good, four places to stop at in each
//! land, and people on the way from one village to the next. Where it all
//! stands is in `roam/wayside.rs`, how it looks in `roam/rests.rs`.

mod song;
mod walkers;
mod words;

use super::{Part, Set, Sign};
use crate::game::{Here, Way};
use crate::gfx::roam::math::{scale, V3};
use crate::gfx::roam::rests;
use crate::gfx::roam::sparks::{self, GOLD};
use crate::gfx::roam::survey::{Place, Plan};
use crate::gfx::roam::wayside::{Kind, Stop};
use crate::gfx::roam::{props, ways, Mesh};
use crate::rules::Reward;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use song::{Came, Song};
use std::collections::BTreeSet;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;
use walkers::Walker;

const ID: &str = "wayside";

/// How near a lamp catches from (m): from anywhere across the lane.
const CATCHES: f64 = 6.2;
/// How near a place is come upon.
const NOTICED: f64 = 20.0;
/// How far off things are drawn: a lamp is a light for a good way.
const SEEN: f64 = 260.0;
const LAMP_SEEN: f64 = 520.0;
/// What a fire gives back to the lantern (a second).
const WARMS: f64 = 9.0;

/// For finding a place, for the five that sing, and for all a land's lanes.
const FOUND: Reward = reward(5, 2);
const SUNG: Reward = reward(30, 8);
const ALL: Reward = reward(40, 8);

const fn reward(glims: u32, renown: u32) -> Reward {
    Reward {
        glims,
        renown,
        items: &[],
    }
}

/// What is remembered of a land.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    /// The lamps lit: a hundred times the lane, and the number along it.
    lit: BTreeSet<usize>,
    /// By `words::slot`: places come upon, told of, and what there is to do
    /// there done.
    found: [bool; 4],
    known: [bool; 4],
    done: [bool; 4],
}

struct Post {
    at: Place,
    facing: f64,
    id: usize,
    lane: usize,
    lit: bool,
    /// Seconds since it caught.
    age: f32,
}

/// Looking out through a spyglass: at what, one after another.
struct Look {
    from: Place,
    sights: Vec<(Place, String)>,
    k: usize,
    t: f64,
}

/// The models of a land, made as it is come to.
struct Models {
    lamp: [Arc<Mesh>; 2],
    view: Arc<Mesh>,
    singers: [[Arc<Mesh>; 5]; 2],
    frame: Arc<Mesh>,
    bell: Arc<Mesh>,
    shelter: Arc<Mesh>,
    fireside: [Arc<Mesh>; 2],
}

impl Models {
    fn new(land: usize) -> Models {
        let five = |awake| std::array::from_fn(|k| Arc::new(rests::singer(land, k, awake)));
        Models {
            lamp: [false, true].map(|lit| Arc::new(rests::lamp(land, lit))),
            view: Arc::new(rests::view(land)),
            singers: [five(false), five(true)],
            frame: Arc::new(rests::bell_frame(land)),
            bell: Arc::new(rests::bell(land, 0.0)),
            shelter: Arc::new(rests::shelter(land)),
            fireside: [false, true].map(|b| Arc::new(rests::fireside(land, b))),
        }
    }
}

#[derive(Default)]
pub struct Wayside {
    kept: [Kept; 6],
    land: usize,
    posts: Vec<Post>,
    stops: Vec<Stop>,
    models: Option<Models>,
    song: Song,
    walkers: Vec<Walker>,
    look: Option<Look>,
    /// Sat by the fire: which log, for how long, and whether anything has
    /// come of it yet.
    sat: Option<(usize, f64, bool)>,
    remarks: usize,
    /// Seconds since the bell was rung; and what answered, and where from.
    swung: Option<f64>,
    answer: Option<Place>,
    answered: bool,
    fire: f32,
}

fn far(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

fn up(p: Place, by: f64) -> Place {
    [p[0], p[1] + by, p[2]]
}

/// A place `right` and `ahead` of a stop, on the ground.
fn by(here: &Here, s: &Stop, right: f64, ahead: f64) -> Place {
    let (sn, c) = s.facing.sin_cos();
    here.grounded([
        s.at[0] + right * c + ahead * sn,
        s.at[1],
        s.at[2] - right * sn + ahead * c,
    ])
}

/// Where the shelter and the fire of a rest are, about its middle.
const SHELTER: f64 = -1.9;
const FIRE: f64 = 2.1;
const LOG: f64 = 1.62;

/// What a lane is called: by the villages it joins.
fn called(plan: &Plan, lane: usize) -> String {
    let p = &plan.lanes[lane].points;
    let end = |q: Place| {
        let all = plan.villages.iter().filter(|v| far(v.at, q) < 95.0);
        all.map(|v| v.name.as_str()).next()
    };
    match (end(p[0]), end(p[p.len() - 1])) {
        (Some(a), Some(b)) => format!("the lane from {a} to {b}"),
        (Some(a), None) | (None, Some(a)) => format!("the lane out of {a}"),
        _ => "the lane across the fields".into(),
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

fn compass(from: Place, to: Place) -> &'static str {
    const POINTS: [&str; 8] = [
        "north",
        "north-east",
        "east",
        "south-east",
        "south",
        "south-west",
        "west",
        "north-west",
    ];
    let a = (to[0] - from[0]).atan2(to[2] - from[2]);
    POINTS[((a / TAU * 8.0).round() as i64).rem_euclid(8) as usize]
}

impl Wayside {
    fn mine(&mut self) -> &mut Kept {
        &mut self.kept[self.land]
    }

    fn stop(&self, kind: Kind) -> Option<Stop> {
        self.stops.iter().copied().find(|s| s.kind == kind)
    }

    /// Whether every lamp of a lane burns.
    fn whole(&self, lane: usize) -> bool {
        self.posts.iter().all(|p| p.lane != lane || p.lit)
    }

    /// Tell the shades where they are not to come: near a lane that is lit
    /// from end to end, or the fire at a rest.
    fn keep_off(&self, here: &mut Here) {
        let lamps = self.posts.iter().filter(|p| self.whole(p.lane));
        let burns = self.kept[self.land].done[words::slot(Kind::Rest)];
        let fire = self.stop(Kind::Rest).filter(|_| burns);
        here.set_lamplight(lamps.map(|p| p.at).chain(fire.map(|s| s.at)).collect());
    }

    fn lamps(&mut self, here: &mut Here) {
        let you = here.at();
        let dt = here.dt as f32;
        let goes = matches!(here.way(), Way::Foot | Way::Horse) && here.light() > 0.0;
        let mut caught = None;
        for (k, p) in self.posts.iter_mut().enumerate() {
            p.age += dt;
            if goes && !p.lit && here.away(p.at) < CATCHES && (you[1] - p.at[1]).abs() < 4.0 {
                (p.lit, p.age) = (true, 0.0);
                caught = Some(k);
            }
        }
        let Some(k) = caught else { return };
        let (at, lane, id) = (self.posts[k].at, self.posts[k].lane, self.posts[k].id);
        self.mine().lit.insert(id);
        ways::light(at[0], at[2]);
        let of = |f: &dyn Fn(&Post) -> bool| self.posts.iter().filter(|p| f(p)).count();
        let all = of(&|p| p.lane == lane);
        let lit = of(&|p| p.lane == lane && p.lit);
        here.sound(&format!("way-lamp-{}", (lit * 9 / all.max(1)).min(9)));
        here.event(format!("{ID}:lamp:{lit}:{all}"));
        if lit == all {
            let what = called(&here.plan(), lane);
            // (The longer the lane, the more it is worth.)
            let r = reward(6 + 2 * all as u32, 1 + all as u32 / 4);
            here.sound("release");
            here.give_once(&format!("{ID}:{}:{lane}", self.land), &r, "A lane lit");
            let what = capital(&what);
            here.say(
                None,
                &format!("{what} is lit, end to end. Nothing from the dark comes near it now."),
            );
            self.keep_off(here);
            if self.posts.iter().all(|p| p.lit) {
                here.give_once(&format!("{ID}:{}:all", self.land), &ALL, "Every lane lit");
                here.say(
                    None,
                    "Every lane in the land is lit. People will be up late.",
                );
                here.rejoice();
            }
        }
        here.save();
    }

    /// Come upon something for the first time.
    fn notice(&mut self, here: &mut Here) {
        if here.held() || here.way() == Way::Glide {
            return;
        }
        let near = self.stops.iter().find(|s| here.near(s.at, NOTICED));
        let Some(kind) = near.map(|s| s.kind) else {
            return;
        };
        let k = words::slot(kind);
        if std::mem::replace(&mut self.mine().found[k], true) {
            return;
        }
        let land = self.land;
        let name = words::name(land, kind);
        here.event(format!("{ID}:found:{k}"));
        here.say(Some(name), words::noticed(land, kind));
        here.sound("page");
        here.give_once(&format!("{ID}:{land}:found:{k}"), &FOUND, name);
        here.save();
    }

    // --- the long view -------------------------------------------------------

    fn view(&mut self, here: &mut Here) {
        let Some(s) = self.stop(Kind::View) else {
            return;
        };
        if self.look.is_none() {
            let glass = by(here, &s, 1.55, -0.1);
            if here.way() == Way::Foot
                && here.near(glass, 3.2)
                && here.offer("[E] Look through the spyglass")
            {
                let sights = self.sights(here, &s);
                here.sound("touch-spyglass");
                self.look = Some(Look {
                    from: up(glass, 2.1),
                    sights,
                    k: 0,
                    t: 0.0,
                });
                let known = &mut self.mine().known;
                *known = [true; 4];
                self.mine().done[words::slot(Kind::View)] = true;
                here.save();
            }
            return;
        }
        const EACH: f64 = 4.4;
        const TURN: f64 = 1.1;
        let Some(l) = &mut self.look else { return };
        here.hold();
        let new = l.t == 0.0;
        l.t += here.dt;
        if new {
            if let Some((_, says)) = l.sights.get(l.k) {
                here.say(None, says);
            }
        }
        // Turning from the last to this, then a slow way towards it.
        let last = if l.k > 0 {
            l.sights[l.k - 1].0
        } else {
            l.sights[0].0
        };
        let this = l.sights[l.k].0;
        let ease = |u: f64| {
            let u = u.clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        let u = ease(l.t / TURN);
        let from = l.from;
        let way = |to: Place| {
            let d: Place = std::array::from_fn(|i| to[i] - from[i]);
            let long = d[0].hypot(d[2]).max(1.0);
            (d[0].atan2(d[2]), d[1] / long, long)
        };
        let ((a, sa, _), (b, sb, long)) = (way(last), way(this));
        let turn = (b - a + PI).rem_euclid(TAU) - PI;
        let (h, slope) = (a + turn * u, sa + (sb - sa) * u);
        let (sn, c) = h.sin_cos();
        let out = ease((l.t - TURN) / (EACH - TURN)) * (0.34 * long).min(220.0);
        let rise = 6.0 * (out / 40.0).min(1.0);
        let mut eye = [
            from[0] + out * sn,
            from[1] + out * slope + rise,
            from[2] + out * c,
        ];
        if let Some(g) = here.ground(eye[0], eye[2]) {
            eye[1] = eye[1].max(g + 2.0 + rise);
        }
        let reach = long - out;
        let target = [
            eye[0] + reach * sn,
            from[1] + long * slope,
            eye[2] + reach * c,
        ];
        here.watch(eye, target);
        here.offer("[E] Put it down");
        let shut = !new && here.answer();
        if l.t > EACH {
            (l.k, l.t) = (l.k + 1, 0.0);
        }
        if shut || l.k >= l.sights.len() {
            self.look = None;
        }
    }

    /// What there is to see from a view: villages, beacons, and the other
    /// places by the lanes, going round from the left.
    fn sights(&self, here: &Here, s: &Stop) -> Vec<(Place, String)> {
        let plan = here.plan();
        let lit = here.lit();
        let mut all: Vec<(f64, Place, String)> = Vec::new();
        let mut add = |at: Place, high: f64, says: String| {
            all.push((far(at, s.at), up(at, high), says));
        };
        let nearest = |mut l: Vec<(Place, String)>, n: usize| {
            l.sort_by(|a, b| far(a.0, s.at).total_cmp(&far(b.0, s.at)));
            l.truncate(n);
            l
        };
        let homes = plan.villages.iter();
        let homes = homes.map(|v| {
            (
                v.at,
                format!("{}. Somebody has left a window open.", v.name),
            )
        });
        for (at, says) in nearest(homes.collect(), 1) {
            add(at, 5.0, says);
        }
        let dark = plan.beacons.iter().zip(lit);
        let dark = dark.filter(|(_, lit)| !lit);
        let dark = dark.map(|(b, _)| (*b, "A beacon, still dark. It has seen you.".to_string()));
        for (at, says) in nearest(dark.collect(), 1) {
            add(at, 4.0, says);
        }
        let found = self.kept[self.land].found;
        for o in &self.stops {
            if o.kind != Kind::View && !found[words::slot(o.kind)] {
                let name = words::name(self.land, o.kind);
                add(
                    o.at,
                    1.5,
                    format!("By a lane: {name}. It is on your map now."),
                );
            }
        }
        // (Four at most; the nearest.)
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.truncate(4);
        let left = |p: &Place| {
            let a = (p[0] - s.at[0]).atan2(p[2] - s.at[2]);
            (a - s.facing + PI).rem_euclid(TAU)
        };
        all.sort_by(|a, b| left(&a.1).total_cmp(&left(&b.1)));
        if all.is_empty() {
            all.push((
                0.0,
                plan.start,
                "The road you came by. It looks shorter from here.".into(),
            ));
        }
        all.into_iter().map(|(_, at, says)| (at, says)).collect()
    }

    // --- a fire to sit by ------------------------------------------------------

    fn rest(&mut self, here: &mut Here) {
        let Some(s) = self.stop(Kind::Rest) else {
            return;
        };
        let slot = words::slot(Kind::Rest);
        let burns = self.kept[self.land].done[slot];
        let to = if burns { 1.0 } else { 0.0 };
        self.fire += (to - self.fire) * (1.6 * here.dt as f32).min(1.0);
        if !here.near(s.at, 9.0) {
            self.sat = None;
            return;
        }
        let fire = by(here, &s, 0.0, FIRE);
        if burns && here.away(fire) < 6.0 {
            here.dim(-WARMS * here.dt);
        }
        if let Some((k, t, said)) = self.sat {
            let side = if k == 0 { -1.0 } else { 1.0 };
            let log = by(here, &s, side * LOG, FIRE);
            here.sit(log, s.facing - side * PI / 2.0);
            // Seen from across the fire, going slowly round.
            let a = s.facing - side * (0.75 - 0.35 * (0.05 * t).sin());
            let r = 5.4;
            let eye = up([fire[0] + r * a.sin(), 0.0, fire[2] + r * a.cos()], 0.0);
            let g = here.grounded([eye[0], fire[1], eye[2]])[1];
            let eye = [eye[0], g.max(fire[1]) + 1.75, eye[2]];
            here.watch(eye, up(by(here, &s, side * 0.7, FIRE - 0.9), 1.0));
            self.sat = Some((k, t + here.dt, said || t > 2.6));
            if !said && t > 2.6 {
                here.say(None, words::by_fire(self.land, self.remarks));
                self.remarks += 1;
            }
            if here.offer("[E] Get up") && t > 0.4 {
                self.sat = None;
            }
            return;
        }
        if here.way() != Way::Foot {
            return;
        }
        if !burns {
            if here.near(fire, 3.8) && here.offer("[E] Light the fire") {
                self.mine().done[slot] = true;
                here.sound("light");
                here.event(format!("{ID}:fire"));
                ways::light(fire[0], fire[2]);
                self.keep_off(here);
                here.save();
            }
            return;
        }
        let logs = [-1.0, 1.0].map(|side| by(here, &s, side * LOG, FIRE));
        let k = usize::from(here.away(logs[1]) < here.away(logs[0]));
        if here.near(logs[k], 2.1) && here.offer("[E] Sit by the fire") {
            self.sat = Some((k, 0.0, false));
            here.sound("creak");
        }
    }

    // --- a bell that is answered ---------------------------------------------

    fn bell(&mut self, here: &mut Here) {
        let Some(s) = self.stop(Kind::Bell) else {
            return;
        };
        if let Some(t) = &mut self.swung {
            *t += here.dt;
            let t = *t;
            if t > 1.5 && !self.answered {
                self.answered = true;
                match self.answer {
                    Some(at) => {
                        let off = far(at, s.at);
                        let how = match off {
                            _ if off < 130.0 => "close by",
                            _ if off < 380.0 => "not far off",
                            _ => "a long way off",
                        };
                        here.sound("glint");
                        let way = compass(s.at, at);
                        here.say(
                            None,
                            &format!("Something hidden rings back, {how} to the {way}."),
                        );
                    }
                    None => here.say(
                        None,
                        "Nothing rings back. There is nothing left here that is still hiding.",
                    ),
                }
            }
            if t > 7.0 {
                self.swung = None;
            }
            return;
        }
        let reach = matches!(here.way(), Way::Foot | Way::Horse);
        if reach && here.near(s.at, 2.9) && here.offer("[E] Ring the bell") {
            here.sound(&format!("way-bell-{}", self.land));
            (self.swung, self.answered) = (Some(0.0), false);
            let known = self.kept[self.land].found;
            let other = |s: &&Stop| !known[words::slot(s.kind)];
            let other = self.stops.iter().filter(other).map(|s| s.at);
            self.answer = here
                .scent()
                .or_else(|| other.min_by(|a, b| here.away(*a).total_cmp(&here.away(*b))));
            self.mine().done[words::slot(Kind::Bell)] = true;
            here.event(format!("{ID}:bell"));
            here.save();
        }
    }

    // --- those on the way ------------------------------------------------------

    fn meet(&mut self, here: &mut Here) {
        let plan = here.plan();
        for w in &mut self.walkers {
            w.step(here, &plan);
        }
        if !matches!(here.way(), Way::Foot | Way::Horse) || here.speed() > 3.0 {
            return;
        }
        let Some(k) = self.walkers.iter().position(|w| here.near(w.at, 2.9)) else {
            return;
        };
        let (name, said, lane) = {
            let w = &self.walkers[k];
            if w.talks() {
                return;
            }
            (w.name, w.said, w.lane)
        };
        if !here.offer(format!("[E] Talk to {name}")) {
            return;
        }
        // A place nobody has told them of, the nearest first; or the lane.
        let kept = &self.kept[self.land];
        let new = |s: &&Stop| {
            let k = words::slot(s.kind);
            !kept.found[k] && !kept.known[k]
        };
        let stop = (self.stops.iter().filter(new).copied())
            .min_by(|a, b| here.away(a.at).total_cmp(&here.away(b.at)));
        let text = match stop {
            Some(s) => {
                self.mine().known[words::slot(s.kind)] = true;
                let text = words::rumour(self.land, s.kind, &called(&plan, s.lane));
                here.event(format!("{ID}:told"));
                here.save();
                text
            }
            _ if self.whole(lane) => words::pick(words::LIT, said).to_string(),
            _ => words::pick(words::DARK, said).to_string(),
        };
        self.walkers[k].speak(&text);
        here.say(Some(name), &text);
    }
}

impl Part for Wayside {
    fn id(&self) -> &'static str {
        ID
    }

    fn load(&mut self, kept: Value) {
        if let Some(lands) = kept["lands"].as_array() {
            for (k, v) in self.kept.iter_mut().zip(lands) {
                *k = serde_json::from_value(v.clone()).unwrap_or_default();
            }
        }
    }

    fn save(&self) -> Value {
        json!({ "lands": self.kept })
    }

    fn arrive(&mut self, here: &mut Here) {
        let land = here.land();
        self.land = land;
        let plan = here.plan();
        let kept = self.kept[land].clone();
        self.posts = (plan.wayside.lamps.iter())
            .map(|l| {
                let id = l.lane * 100 + l.n;
                Post {
                    at: l.at,
                    facing: l.facing,
                    id,
                    lane: l.lane,
                    lit: kept.lit.contains(&id),
                    age: 99.0,
                }
            })
            .collect();
        self.stops = plan.wayside.stops.clone();
        self.models = Some(Models::new(land));
        self.song = Song::new(self.stop(Kind::Song), land);
        self.walkers = walkers::set_out(land, &plan);
        (self.look, self.sat, self.swung) = (None, None, None);
        for p in &self.posts {
            here.solid(p.at, if land < 2 { 0.16 } else { 0.3 }, 2.2);
            if p.lit {
                ways::light(p.at[0], p.at[2]);
            }
        }
        self.fire = 0.0;
        for s in self.stops.clone() {
            match s.kind {
                Kind::View => {
                    here.solid(by(here, &s, -0.5, -0.8), 0.3, 0.9);
                    here.solid(by(here, &s, 0.5, -0.8), 0.3, 0.9);
                    here.solid(by(here, &s, 1.55, 0.5), 0.3, 1.3);
                    if land == 2 || land == 5 {
                        here.solid(by(here, &s, -2.2, -0.3), 0.95, 2.4);
                    }
                }
                Kind::Song => {
                    for p in self.song.places.clone() {
                        here.solid(p, 0.5, 2.4);
                    }
                }
                Kind::Rest => {
                    let fire = by(here, &s, 0.0, FIRE);
                    here.solid(fire, 0.7, 0.8);
                    let walls: &[(f64, f64, f64)] = match land {
                        0 => &[(-1.0, 0.0, 0.95), (0.0, 0.0, 0.95), (1.0, 0.0, 0.95)],
                        3 => &[(-1.7, 1.3, 0.1), (1.7, 1.3, 0.1)],
                        4 => &[(-1.0, -0.5, 0.95), (0.0, -0.5, 0.95), (1.0, -0.5, 0.95)],
                        5 => &[(-1.5, -0.6, 0.7), (1.5, -0.6, 0.7), (0.0, -1.4, 0.9)],
                        _ => &[
                            (-1.75, 0.6, 0.3),
                            (-1.75, -0.2, 0.3),
                            (1.75, 0.6, 0.3),
                            (1.75, -0.2, 0.3),
                            (-1.0, -1.0, 0.6),
                            (0.0, -1.0, 0.6),
                            (1.0, -1.0, 0.6),
                        ],
                    };
                    for (x, z, r) in walls {
                        here.solid(by(here, &s, *x, SHELTER + z), *r, 2.6);
                    }
                    if kept.done[words::slot(Kind::Rest)] {
                        ways::light(fire[0], fire[2]);
                    }
                }
                Kind::Bell => {
                    let wide = if land == 4 { 1.05 } else { 1.0 };
                    for x in [-wide, wide] {
                        here.solid(by(here, &s, x, 0.0), 0.32, 2.8);
                    }
                }
            }
        }
        self.keep_off(here);
    }

    fn step(&mut self, here: &mut Here) {
        self.view(here);
        self.lamps(here);
        self.notice(here);
        self.rest(here);
        let slot = words::slot(Kind::Song);
        let sung = self.kept[self.land].done[slot];
        if self.song.step(here, sung) == Came::Sung && !sung {
            self.mine().done[slot] = true;
            here.sound("release");
            here.say(None, words::SUNG);
            let name = words::name(self.land, Kind::Song);
            here.give_once(&format!("{ID}:{}:sung", self.land), &SUNG, name);
            here.event(format!("{ID}:sung"));
            here.save();
        }
        self.bell(here);
        self.meet(here);
    }

    /// For scripts that play: where everything is, and how it stands.
    fn does(&mut self, _: &mut Here, _: &Value) -> Result<Value, String> {
        let kept = &self.kept[self.land];
        let posts = self.posts.iter();
        let posts = posts.map(|p| json!({ "at": p.at, "lane": p.lane, "lit": p.lit }));
        let stops = self.stops.iter().map(|s| {
            json!({ "kind": s.kind, "at": s.at, "facing": s.facing, "lane": s.lane,
                "name": words::name(self.land, s.kind), "done": kept.done[words::slot(s.kind)] })
        });
        let walkers = self.walkers.iter();
        let walkers = walkers.map(|w| json!({ "name": w.name, "at": w.at, "lane": w.lane }));
        Ok(
            json!({ "lamps": posts.collect::<Vec<_>>(), "stops": stops.collect::<Vec<_>>(),
            "walkers": walkers.collect::<Vec<_>>(), "next": self.song.next(),
            "singers": self.song.places, "found": kept.found, "known": kept.known }),
        )
    }

    fn draw(&mut self, here: &mut Here, set: &mut Set) {
        let Some(models) = &self.models else { return };
        let t = set.t;
        for p in &self.posts {
            if set.away(p.at) > LAMP_SEEN {
                continue;
            }
            let at = here.grounded(p.at);
            set.stand(&models.lamp[usize::from(p.lit)], at, p.facing, 1.0);
            // It catches with a small burst.
            if p.lit && p.age < 1.7 {
                let f = rests::flame_at(self.land);
                let (sn, c) = p.facing.sin_cos();
                // (The model's front is -z: ahead of it is the way it faces.)
                let ahead = f64::from(-f[2]);
                let q = [
                    at[0] + ahead * sn,
                    at[1] + f64::from(f[1]),
                    at[2] + ahead * c,
                ];
                let q = set.rel(q);
                let k = 1.0 - p.age / 1.7;
                sparks::halo(&mut set.mesh, q, 2.6 * k + 0.4, scale(GOLD, 0.8 * k), 0.0);
                burst(&mut set.mesh, q, p.age);
            }
        }
        let kept = &self.kept[self.land];
        for s in &self.stops {
            if set.away(s.at) > SEEN {
                continue;
            }
            match s.kind {
                Kind::View => {
                    let at = here.grounded(s.at);
                    set.stand(&models.view, at, s.facing, 1.0);
                }
                Kind::Song => {
                    let awake = usize::from(kept.done[words::slot(Kind::Song)]);
                    for (k, p) in self.song.places.iter().enumerate() {
                        let at = here.grounded(*p);
                        let facing = self.song.facing(k);
                        set.stand(&models.singers[awake][k], at, facing, 1.0);
                        let r = self.song.rung[k];
                        if r > 0.02 {
                            let (sn, c) = facing.sin_cos();
                            let q = [at[0] + 0.45 * sn, at[1] + 1.35, at[2] + 0.45 * c];
                            let q = set.rel(q);
                            let c = scale(GOLD, 0.9 * r);
                            sparks::halo(&mut set.mesh, q, 1.9 - 0.7 * r, c, 0.0);
                            sparks::rays(&mut set.mesh, q, 2.0 - r, scale(c, 0.35), k as f32);
                        }
                    }
                }
                Kind::Rest => {
                    let at = by(here, s, 0.0, SHELTER);
                    set.stand(&models.shelter, at, s.facing, 1.0);
                    let at = by(here, s, 0.0, FIRE);
                    let burns = usize::from(kept.done[words::slot(Kind::Rest)]);
                    set.stand(&models.fireside[burns], at, s.facing, 1.0);
                    if self.fire > 0.02 {
                        let q = set.rel(up(at, 0.12));
                        props::flame(&mut set.mesh, q, 0.4 * self.fire, t);
                    }
                }
                Kind::Bell => {
                    let at = here.grounded(s.at);
                    set.stand(&models.frame, at, s.facing, 1.0);
                    let hook = up(at, rests::HOOK[self.land]);
                    match self.swung {
                        Some(age) => {
                            let a = 0.5 * (-0.55 * age).exp() * (4.1 * age).sin();
                            let m = rests::bell(self.land, a as f32);
                            set.model(&m, hook, s.facing, 1.0);
                            if let Some(to) = self.answer.filter(|_| age > 1.5) {
                                fly(set, hook, to, (age - 1.5) as f32);
                            }
                        }
                        None => set.stand(&models.bell, hook, s.facing, 1.0),
                    }
                }
            }
        }
        for (n, w) in self.walkers.iter().enumerate() {
            w.draw(here, set, n);
        }
    }

    fn signs(&mut self, here: &mut Here) -> Vec<Sign> {
        let kept = &self.kept[self.land];
        let signs = self.stops.iter().filter_map(|s| {
            let k = words::slot(s.kind);
            let near = here.away(s.at) < 240.0;
            let kind = match (kept.found[k], kept.known[k] || near) {
                (true, _) => "wayside",
                (_, true) => "wayside-new",
                _ => return None,
            };
            Some(Sign {
                kind,
                at: up(s.at, 2.0),
                name: Some(words::name(self.land, s.kind).into()),
            })
        });
        signs.collect()
    }

    /// Which of the lamps burn, in the order of the plan's, for the map.
    fn tell(&mut self, _: &mut Here) -> Value {
        let lit = self.posts.iter().map(|p| if p.lit { '1' } else { '0' });
        json!({ "lit": lit.collect::<String>() })
    }
}

/// Sparks thrown up as a lamp catches, `t` seconds ago.
fn burst(m: &mut Mesh, p: V3, t: f32) {
    for k in 0..16 {
        let k = k as f32;
        let a = k * 2.4;
        let v = 0.7 + 0.5 * (k * 0.618).fract();
        let q = [
            p[0] + a.cos() * v * t,
            p[1] + (1.1 + 0.6 * (k * 0.37).fract()) * t - 1.4 * t * t,
            p[2] + a.sin() * v * t,
        ];
        let c = scale(GOLD, 1.3 * (1.0 - t / 1.7).powi(2));
        sparks::spark(m, q, 0.022, c, [a.cos() * 0.02, 0.02, a.sin() * 0.02]);
    }
}

/// Small lights that go off from a bell the way its answer came from.
fn fly(set: &mut Set, from: Place, to: Place, t: f32) {
    if t > 4.5 {
        return;
    }
    let long = far(from, to).max(1.0);
    let d = [(to[0] - from[0]) / long, (to[2] - from[2]) / long];
    for k in 0..9 {
        let t = f64::from(t) - 0.12 * f64::from(k);
        if t < 0.0 {
            continue;
        }
        let gone = (17.0 * t).min(long);
        let sway = 0.5 * (3.0 * t + f64::from(k)).sin();
        let q = [
            from[0] + d[0] * gone + d[1] * sway,
            from[1] + 0.9 * t + 0.25 * (2.3 * t + f64::from(k)).sin(),
            from[2] + d[1] * gone - d[0] * sway,
        ];
        let fade = (1.0 - t / 4.5).max(0.0) as f32;
        let q = set.rel(q);
        let way = [d[0] as f32 * 0.25, 0.01, -d[1] as f32 * 0.25];
        sparks::spark(&mut set.mesh, q, 0.05, scale(GOLD, 1.5 * fade), way);
        sparks::halo(&mut set.mesh, q, 0.5, scale(GOLD, 0.25 * fade), 0.0015);
    }
}
