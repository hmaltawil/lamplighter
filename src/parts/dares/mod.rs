//! Challenges, and what comes out in the dark. Here the rules in the other
//! files meet the game: they are told how the player stands, and what they
//! say is done, drawn and shown.
//!
//! - `dark.rs`: the lantern's light, thrown as a flare or a beam on [Q]
//! - `shades.rs`: the shades that keep beacons dark and roam at night
//! - `night.rs`: the great one that is met once a land's beacons burn
//! - `trials.rs`: gates against the clock, and medals
//!
//! Their models are in `gfx/roam/gloom.rs`, and where trials run is worked
//! out in `gfx/roam/courses.rs`.

mod dark;
pub mod night;
mod pace;
mod rival;
mod shades;
pub mod trials;

use super::{Goal, Part, Set, Sign};
use crate::game::{Here, Way};
use crate::gfx::roam::character::Boat;
use crate::gfx::roam::gloom::{self, Bearing, GateIs, GateKind, Great};
use crate::gfx::roam::haunts;
use crate::gfx::roam::math::{norm, V3};
use crate::gfx::roam::props;
use crate::world::TimeOfDay;
use dark::{flat, Going, Hazard, Lantern, Now, Out, Place, Power, FLARE_LASTS, SHELTER};
use lamplighter_rules::pack::Reward;
use lamplighter_rules::Stat;
use night::{Fight, Stands};
use rival::Rival;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use shades::{Kind, Shades};
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use trials::{Best, By, Do, Trials, Twist};

const ID: &str = "dares";

// --- what it all gives ------------------------------------------------------

const fn pays(glims: u32, renown: u32, items: &'static [(&'static str, u32)]) -> Reward {
    Reward {
        glims,
        renown,
        items,
    }
}
/// Bronze, silver, gold and the flame, the first time each is had; a gold
/// does not leave out the others.
const MEDALS: [Reward; 4] = [
    pays(15, 4, &[]),
    pays(15, 4, &[("flare", 1)]),
    pays(20, 6, &[("oil", 1)]),
    pays(30, 6, &[("oil", 1), ("flare", 1)]),
];
/// The day's round, in any medal's time.
const ROUND: Reward = pays(24, 2, &[("flare", 1)]);
/// A medal had again.
const AGAIN: Reward = pays(8, 0, &[]);
/// The great ones, first and again. (What each leaves is in `DARES`, in
/// `goods.rs`.)
const GREAT: [Reward; 6] = [
    pays(130, 38, &[("murkstraw", 1)]),
    pays(130, 38, &[("clapper", 1)]),
    pays(130, 38, &[("hornring", 1)]),
    pays(130, 38, &[("falselight", 1)]),
    pays(130, 38, &[("mothwing", 1)]),
    pays(130, 38, &[("nightthread", 1)]),
];
const GREAT_AGAIN: Reward = pays(26, 0, &[]);

fn worth(kind: Kind) -> Reward {
    match kind {
        Kind::Moth => pays(1, 0, &[]),
        Kind::Shade => pays(3, 0, &[]),
        Kind::Thief => pays(4, 0, &[]),
        Kind::Walker => pays(6, 0, &[]),
        Kind::Straw | Kind::Drowned | Kind::Paper => pays(4, 0, &[]),
        Kind::Ram | Kind::Lure => pays(5, 0, &[]),
        Kind::Rime => pays(7, 0, &[]),
    }
}

/// How near the middle of its ground the great one is called from.
const HOLD: f64 = 6.0;

/// What is kept of a land.
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    best: Vec<Best>,
    /// The last day whose round was finished.
    round: u64,
    /// Whether its great one has been met and has gone.
    won: bool,
    /// Glims spilt where the light last went out: how many, and where.
    spilt: Option<(u32, Place)>,
}

#[derive(Default)]
pub struct Dares {
    kept: BTreeMap<usize, Kept>,
    land: usize,
    lantern: Lantern,
    power: Power,
    shades: Shades,
    trials: Trials,
    /// Who goes against them in the trial now on.
    rival: Option<Rival>,
    /// The boat Pim has.
    boat: Option<Boat>,
    /// Which day it is where the player is, once the page has told it.
    today: u64,
    fight: Option<Fight>,
    arena: Place,
    /// Where they were a frame ago (they are elsewhere once put out).
    was: Place,
    /// Seconds of the wind that eats at the light, where there is one: above
    /// nought it blows.
    wind: f64,
    /// Seconds that time still drags for.
    drag: f64,
    /// The beacon they are at that shades keep dark, and how many do.
    keeping: Option<(usize, usize)>,
}

fn going(way: Way) -> Going {
    match way {
        Way::Foot => Going::Foot,
        Way::Glide => Going::Glide,
        Way::Horse => Going::Horse,
        Way::Boat => Going::Boat,
    }
}

/// Pass on what was said: sounds as they are, the rest as this part's.
fn tell_on(here: &mut Here, say: &mut Vec<String>) {
    for e in say.drain(..) {
        if e.starts_with("sound:") {
            here.event(e);
        } else {
            here.event(format!("{ID}:{e}"));
        }
    }
}

impl Dares {
    fn mine(&mut self) -> &mut Kept {
        self.kept.entry(self.land).or_default()
    }
    fn won(&self) -> bool {
        self.kept.get(&self.land).is_some_and(|k| k.won)
    }
    /// Every beacon burns, and the great one has still to be met.
    fn due(&self, here: &Here) -> bool {
        here.lit().iter().all(|l| *l) && !self.won()
    }

    /// The day's round here, if it has still to be gone.
    fn round(&self) -> Option<(usize, Twist)> {
        let done = self.kept.get(&self.land).map_or(0, |k| k.round);
        if self.today == 0 || done == self.today {
            return None;
        }
        trials::round(&self.trials.courses, self.land, self.today)
    }

    fn end_fight(&mut self, here: &mut Here) {
        self.fight = None;
        self.shades.clear();
        here.benight(false);
    }

    fn trial(&mut self, here: &mut Here, did: Do) {
        match did {
            Do::Hold(_) => {
                let Some(run) = &self.trials.on else {
                    return;
                };
                let c = &run.course;
                if self.rival.is_none() || run.ready > 2.99 {
                    // At the pace of the next medal to be had.
                    let next = match run.twist {
                        Some(_) => 1,
                        None => usize::from(self.trials.best[run.k].medal).min(3),
                    };
                    let time = trials::times(c, self.land)[next];
                    self.rival = Some(Rival::new(c, time - 0.3));
                }
                let [x, y, z] = here.grounded(c.start);
                let (way, at) = match c.by {
                    By::Glider => (Way::Glide, [x, y + 5.0, z]),
                    By::Horse => (Way::Horse, [x, c.start[1].max(y) + 0.03, z]),
                    By::Boat => (Way::Boat, [x, here.water().unwrap_or(y), z]),
                    By::Foot => (Way::Foot, [x, y + 0.03, z]),
                };
                here.set_off(way, at, c.heading);
                here.hold();
            }
            Do::Go => {
                if here.way() == Way::Glide {
                    here.spur(here.stat(Stat::Glide));
                }
            }
            Do::Push(k) => match here.way() {
                Way::Glide => {
                    here.spur(3.0 * k);
                    here.gust(k);
                    here.lift(here.velocity()[1].max(0.0) + 3.0 * k);
                }
                _ => here.spur(2.2 * k),
            },
            Do::Finished {
                k,
                medal,
                before,
                twist,
            } => {
                self.rival = None;
                let words = match twist {
                    None if before == 4 => 5,
                    _ => usize::from(medal),
                };
                here.say(Some(rival::NAME), rival::WORDS[words]);
                if twist.is_some() {
                    let today = self.today;
                    if medal > 0 && self.mine().round != today {
                        self.mine().round = today;
                        here.give(&ROUND, "The day's round");
                        here.save();
                    }
                    return;
                }
                let best = self.trials.best.clone();
                self.mine().best = best;
                let by = self.trials.courses[k].by;
                let name = trials::name(by);
                let mut new = false;
                for m in 0..medal as usize {
                    let key = format!("{ID}:{}:{by:?}:{m}", self.land);
                    new |= here.give_once(&key, &MEDALS[m], name);
                }
                if medal > 0 && !new {
                    here.give(&AGAIN, name);
                }
                if medal > 0 {
                    here.event(format!("{ID}:medal:{}:{medal}", self.land));
                }
                here.save();
            }
            Do::Over => self.rival = None,
        }
    }

    /// The dark rules: shades, the great one, and the lantern against them.
    fn darkness(&mut self, here: &mut Here) {
        let dt = here.dt;
        let plan = here.plan();
        let lit = here.lit();
        let fighting = self.fight.is_some();
        let fires: Vec<Place> = plan
            .beacons
            .iter()
            .zip(lit)
            .filter(|(_, lit)| *lit && !fighting)
            .map(|(b, _)| *b)
            .collect();
        let mut havens = here.havens();
        havens.extend_from_slice(here.lamplight());
        let beacons: Vec<(Place, bool)> = plan
            .beacons
            .iter()
            .enumerate()
            // (Shades of the woods do not go to sea.)
            .map(|(k, b)| (*b, lit[k] || k == 2 && plan.afloat))
            .collect();
        // Before the first beacon of all is lit, nothing stirs.
        let dark = match here.hour() {
            _ if self.land == 0 && !lit[0] => 0.0,
            TimeOfDay::Night => 1.0,
            TimeOfDay::Evening => 0.5,
            TimeOfDay::Day => 0.0,
        };
        let water = here.water().unwrap_or(f64::MIN);
        let at = here.at();
        let about = fighting || self.shades.about(at);
        let paper = here.pack().has("flare");
        // Taking [Q] only while there is something to use it on.
        let act = fighting && self.offer_lamp(here);
        let light = (about || self.lantern.beam) && {
            here.tool("Throw light");
            here.using()
        };
        let purse = i64::from(here.pack().glims);
        let held = here.light();
        self.lantern.flame = held;
        let mut out = Out::default();
        let mut stands = Stands::On;
        let gone = {
            let ground = |x: f64, z: f64| here.ground(x, z).unwrap_or(at[1]).max(water);
            let now = Now {
                land: self.land,
                at,
                v: here.velocity(),
                going: going(here.way()),
                view: here.looking(),
                ground: &ground,
                fires: &fires,
                havens: &havens,
                dark,
                power: self.power,
                clock: here.clock(),
            };
            let heart = self.fight.as_ref().filter(|f| f.shroud < 0.5);
            self.lantern.mark = heart
                .and_then(|f| f.mark(&now))
                .or_else(|| self.shades.mark(&now))
                .or_else(|| self.fight.as_ref().and_then(|f| f.mark(&now)));
            self.lantern.step(light, paper, &now, about, &mut out, dt);
            self.shades
                .step(&now, &self.lantern, &beacons, purse, fighting, &mut out, dt);
            if let Some(f) = &mut self.fight {
                stands = f.step(&now, &self.lantern, &mut self.shades, act, &mut out, dt);
                if f.ending().is_some() {
                    out.hurt = 0.0;
                }
            }
            self.lantern.suffer(&now, &mut out)
        };
        if self.lantern.burst && self.lantern.white {
            here.take("flare", 1);
        }
        self.keeping = None;
        for (k, b) in plan.beacons.iter().enumerate() {
            let n = self.shades.keeping(k);
            if n > 0 {
                here.keep_dark(k, n);
                if here.away(*b) < 34.0 {
                    self.keeping = Some((k, n));
                    here.press(ID);
                }
            }
        }
        if out.knock != [0.0; 2] {
            here.shove(out.knock);
        }
        for kind in out.released.drain(..) {
            here.give(&worth(kind), "");
        }
        if out.purse != 0 {
            // (Taken and given back, not earned.)
            let left = (purse + out.purse).max(0);
            here.pack_mut().glims = u32::try_from(left).unwrap_or(u32::MAX);
            here.save();
        }
        if out
            .say
            .iter()
            .any(|e| e == "hurt" || e.starts_with("stolen"))
        {
            // (A horse has more sense than its rider.)
            if let Some(near) = self.shades.nearest(at) {
                here.spook(near);
            }
        }
        tell_on(here, &mut out.say);
        if gone && fighting {
            // It only wants to be let alone: they keep a little light, and
            // may try again.
            self.lantern.flame = 0.4 * self.power.flame;
            self.end_fight(here);
            here.event(format!("{ID}:beaten"));
            here.sound("out");
        }
        here.dim(held - self.lantern.flame);
        match stands {
            Stands::On => {}
            Stands::Left => {
                self.end_fight(here);
                here.event(format!("{ID}:left"));
            }
            Stands::Won => {
                self.end_fight(here);
                let name = night::NAMES[self.land].0;
                let land = self.land;
                self.mine().won = true;
                if !here.give_once(&format!("{ID}:{land}:great"), &GREAT[land], name) {
                    here.give(&GREAT_AGAIN, name);
                }
                here.rejoice();
                here.event(format!("{ID}:won:{land}"));
                here.save();
            }
        }
        if let Some(f) = &self.fight {
            here.stand_back();
            here.press(ID);
            // It takes the day with it, and gives it back.
            here.benight(f.ending().is_none_or(|t| t < 2.2));
        }
        // Caught one: a breath to see it in.
        self.drag = if out.caught {
            0.32
        } else {
            (self.drag - dt).max(0.0)
        };
        if self.drag > 0.0 {
            here.slow(0.35);
        }
        if self.lantern.beam {
            here.hold_out();
            // The view goes along with what the beam has found.
            if let Some(p) = self.lantern.mark {
                here.look_to(dark::toward(at, p), 1.7);
            }
        }
        self.shed_light(here);
    }

    /// Thrown light falls on the land about.
    fn shed_light(&self, here: &mut Here) {
        let you = here.at();
        if self.lantern.flared < FLARE_LASTS {
            // (From further off as it dies away.)
            let up = 2.0 + 26.0 * (self.lantern.flared / FLARE_LASTS).powi(2);
            here.throw_light([you[0], you[1] + up, you[2]]);
        } else if self.lantern.beam {
            let (s, c) = here.looking().sin_cos();
            here.throw_light([you[0] + 5.0 * s, you[1] + 3.2, you[2] + 5.0 * c]);
        } else if let Some(f) = &self.fight {
            let lit = f.lamps.iter().filter(|l| l.1).map(|l| l.0);
            if let Some(q) = lit.min_by(|a, b| here.away(*a).total_cmp(&here.away(*b))) {
                here.throw_light([q[0], q[1] + 2.6, q[2]]);
            }
        }
    }

    fn offer_lamp(&self, here: &mut Here) -> bool {
        let near = self.fight.as_ref().and_then(|f| f.lamp_by(here.at()));
        near.is_some() && here.offer("[E] Light the lamp")
    }

    /// Midwinter's wind, which eats at the light away from fire and houses.
    fn cold(&mut self, here: &mut Here) {
        if self.land != 5 || self.fight.is_some() || here.hour() == TimeOfDay::Day {
            self.wind = -20.0;
            return;
        }
        let was = self.wind;
        self.wind += here.dt;
        if self.wind > 9.0 {
            self.wind = -26.0 - 14.0 * (here.clock() * 0.37).sin();
        }
        if self.wind <= 0.0 {
            return;
        }
        if was <= 0.0 {
            here.sound("gust");
            here.event(format!("{ID}:wind"));
        }
        let plan = here.plan();
        let warm = plan.beacons.iter().zip(here.lit());
        let sheltered = warm
            .filter(|(_, on)| *on)
            .any(|(b, _)| here.away(*b) < 30.0)
            || here.havens().iter().any(|h| here.away(*h) < 60.0);
        // (It never blows the light right out.)
        if !sheltered && here.light() > 0.25 * self.power.flame {
            here.dim(2.4 * here.dt);
        }
    }

    /// Posts, the great one's ground, and what was spilt.
    fn offers(&mut self, here: &mut Here) {
        let you = here.at();
        if let Some((n, at)) = self.mine().spilt {
            if here.near(at, 2.4) {
                self.mine().spilt = None;
                here.pack_mut().glims += n;
                here.event(format!("{ID}:gathered:{n}"));
                here.sound("wisp5");
                here.save();
            }
        }
        if let Some(k) = self.trials.by(you) {
            let c = &self.trials.courses[k];
            let name = trials::name(c.by);
            let text = if self.trials.best[k].time > 0.0 {
                format!(
                    "[E] {name}: best {}",
                    trials::clock(self.trials.best[k].time)
                )
            } else {
                let t = trials::times(c, self.land);
                format!("[E] {name}: bronze in {}", trials::clock(t[0]))
            };
            if here.carrying() {
                return;
            }
            // The day's own way of going, on [Q].
            let round = self.round().filter(|(of, _)| *of == k).map(|r| r.1);
            let twist = round.filter(|_| here.tool("Today's round"));
            if twist.is_some() || here.offer(text) {
                let mut out = Out::default();
                self.trials.begin(k, twist, &mut out);
                if let Some(t) = twist {
                    out.say(format!("round:{}", t.name()));
                }
                tell_on(here, &mut out.say);
                self.shades.scatter();
                self.trial(here, Do::Hold(k));
            }
            return;
        }
        let all = here.lit().iter().all(|l| *l);
        if all && here.near(self.arena, HOLD) && here.way() == Way::Foot && here.on_ground() {
            let text = if self.won() {
                format!("[E] Call out {} again", night::NAMES[self.land].0)
            } else {
                "[E] Put up your lantern and call out the dark".to_string()
            };
            if here.offer(text) {
                self.shades.clear();
                let fight = {
                    let ground = |x: f64, z: f64| here.ground(x, z).unwrap_or(you[1]);
                    Fight::new(self.land, self.arena, &ground)
                };
                self.fight = Some(fight);
                here.dim(here.light() - self.power.flame);
                here.event(format!("{ID}:great:{}", self.land));
                here.sound("great");
            }
        }
    }
}

impl Part for Dares {
    fn id(&self) -> &'static str {
        ID
    }

    fn load(&mut self, kept: Value) {
        // (Each land by itself, so that one that will not read is all that
        // is lost.)
        let lands = kept.get("lands").and_then(Value::as_object);
        for (k, v) in lands.into_iter().flatten() {
            if let (Ok(k), Ok(v)) = (k.parse(), serde_json::from_value(v.clone())) {
                self.kept.insert(k, v);
            }
        }
    }

    fn save(&self) -> Value {
        json!({ "lands": self.kept })
    }

    fn arrive(&mut self, here: &mut Here) {
        let plan = here.plan();
        self.land = here.land().min(5);
        let n = plan.dares.courses.len();
        self.mine().best.resize(n, Best::default());
        self.trials = Trials {
            courses: plan.dares.courses.clone(),
            best: self.mine().best.clone(),
            on: None,
        };
        self.arena = plan.dares.arena;
        self.fight = None;
        self.shades = Shades::default();
        self.shades.clear();
        self.lantern = Lantern::default();
        self.was = here.at();
        self.wind = -20.0;
    }

    fn step(&mut self, here: &mut Here) {
        self.power = Power::of(here.stat(Stat::Light), here.stat(Stat::Shine));
        self.lantern.beam &= self.trials.on.is_none();
        if self.trials.on.is_some() {
            here.press(ID);
            let again = self.trials.on.as_ref().is_some_and(|r| r.clock > 1.0)
                && here.offer("[E] Begin again");
            here.hurry();
            let at = here.at();
            let mut out = Out::default();
            let did = {
                let ground = |x: f64, z: f64| here.ground(x, z).unwrap_or(at[1]);
                let now = Now {
                    land: self.land,
                    at,
                    v: here.velocity(),
                    going: going(here.way()),
                    view: here.looking(),
                    ground: &ground,
                    fires: &[],
                    havens: &[],
                    dark: 0.0,
                    power: self.power,
                    clock: here.clock(),
                };
                self.trials.step(&now, again, &mut out, here.dt)
            };
            tell_on(here, &mut out.say);
            if let Some(did) = did {
                self.trial(here, did);
            }
        } else {
            self.darkness(here);
            self.cold(here);
            if self.fight.is_none() {
                self.offers(here);
            }
        }
        self.was = here.at();
    }

    fn heard(&mut self, here: &mut Here, event: &str) {
        if let Some(n) = event.strip_prefix("snuffed:") {
            // What was dropped lies where they fell.
            let n = n.parse().unwrap_or(0);
            let fell = self.was;
            if n > 0 {
                self.mine().spilt = Some((n, fell));
            }
            if self.shades.fed(fell, self.land) {
                here.event(format!("{ID}:fed"));
            }
            self.shades.clear();
            here.save();
        } else if event.starts_with("lit:") {
            self.shades.scatter();
        }
    }

    fn does(&mut self, here: &mut Here, what: &Value) -> Result<Value, String> {
        if what.get("trials").is_some() {
            let all = self.trials.courses.iter().zip(&self.trials.best);
            let all: Vec<Value> = all
                .map(|(c, b)| {
                    json!({
                        "name": trials::name(c.by), "by": c.by, "away": here.away(c.start),
                        "times": trials::times(c, self.land), "best": b.time, "medal": b.medal,
                    })
                })
                .collect();
            let round = trials::round(&self.trials.courses, self.land, self.today);
            let round = round.filter(|_| self.today > 0).map(|(k, twist)| {
                json!({
                    "k": k, "how": twist.name(), "pays": ROUND.glims,
                    "done": self.round().is_none(),
                })
            });
            let (name, line) = night::NAMES[self.land];
            let lit = here.lit().iter().filter(|l| **l).count();
            return Ok(json!({
                "trials": all, "round": round,
                "great": { "name": name, "line": line, "met": self.won(), "lit": lit },
            }));
        }
        if let Some(day) = what.get("day").and_then(Value::as_u64) {
            self.today = day;
            return Ok(Value::Null);
        }
        if what.get("leave").is_some() {
            self.rival = None;
            let mut out = Out::default();
            self.trials.give_up(&mut out);
            tell_on(here, &mut out.say);
            return Ok(Value::Null);
        }
        // (For looking at it all while building the game.)
        if let Some(which) = what.get("show") {
            let you = here.at();
            let mut all = vec![Kind::Moth, Kind::Shade, Kind::Walker, Kind::Thief];
            if which == "own" {
                all = vec![Kind::of(self.land)];
            }
            for (k, kind) in all.into_iter().enumerate() {
                let a = here.looking() + 0.32 * (k as f64 - if which == "own" { 0.0 } else { 1.5 });
                let q = [you[0] + 9.0 * a.sin(), you[1], you[2] + 9.0 * a.cos()];
                self.shades.call(kind, here.grounded(q), self.land);
            }
            return Ok(Value::Null);
        }
        Err("Nothing to do".into())
    }

    fn draw(&mut self, here: &mut Here, set: &mut Set) {
        let you = here.at();
        let t = set.t;
        for s in &self.shades.all {
            if set.away(s.at) > 150.0 {
                continue;
            }
            let b = Bearing {
                heading: s.heading as f32,
                rear: s.rear as f32,
                burnt: s.burnt as f32,
                there: s.there as f32,
                seed: s.seed as f32,
                worn: s.worn() as f32,
                glint: s.glint as f32,
                caught: (s.caught / 0.4).min(1.0) as f32,
            };
            let at = set.rel(s.at);
            let stride = s.stride as f32;
            let m = &mut set.mesh;
            match s.kind {
                Kind::Moth => gloom::moth(m, at, 1.5, &b, t),
                Kind::Shade => gloom::shade(m, at, 1.0, 1.0, &b, t),
                Kind::Walker => gloom::shade(m, at, 2.3, 0.62, &b, t),
                Kind::Thief => gloom::thief(m, at, &b, stride, s.loot > 0, t),
                Kind::Straw => haunts::straw(m, at, &b, stride, t),
                Kind::Drowned => haunts::drowned(m, at, &b, s.sunk as f32, t),
                Kind::Ram => haunts::ram(m, at, &b, stride, t),
                Kind::Lure => haunts::lure(m, at, &b, t),
                Kind::Paper => haunts::paper(m, at, &b, t),
                Kind::Rime => haunts::rime(m, at, &b, shades::CHILL as f32, t),
            }
        }
        for g in &self.shades.gone {
            let at = set.rel(g.at);
            gloom::released(&mut set.mesh, at, g.size as f32, g.age as f32);
            let to = set.rel(here.lantern());
            gloom::returned(&mut set.mesh, at, to, g.size as f32, g.age as f32);
        }
        self.draw_hazards(here, set);
        self.draw_night(here, set);
        self.draw_trials(here, set);
        if let (Some(run), Some(rival)) = (&self.trials.on, &mut self.rival) {
            let water = here.water().unwrap_or(f64::MIN);
            let ground = |x: f64, z: f64| here.ground(x, z).unwrap_or(you[1]).max(water);
            let boat = self.boat.get_or_insert_with(|| {
                let mut boat = Boat::default();
                boat.fit(&rival::clothes());
                boat
            });
            rival.draw(set, run.clock, &ground, boat);
        }
        if let Some((_, at)) = self.mine().spilt {
            if set.away(at) < 500.0 {
                let at = set.rel(at);
                gloom::spilt(&mut set.mesh, at, t);
            }
        }
        // The light thrown.
        if self.lantern.flared < FLARE_LASTS {
            let age = (self.lantern.flared / FLARE_LASTS) as f32;
            let at = set.rel(you);
            gloom::flare(
                &mut set.mesh,
                at,
                self.lantern.wide(&self.power) as f32,
                age,
            );
        }
        if self.lantern.beam {
            let hand = here.lantern();
            // (At a shade's breast, or at the great one's heart.)
            let bare = self.fight.as_ref().is_some_and(|f| f.shroud < 0.5);
            let (way, tilt, far) = match self.lantern.mark {
                Some(p) => {
                    let high = p[1] + if bare { 5.6 } else { 1.2 };
                    let d = set.away(p).max(1.5);
                    let tilt = ((high - hand[1]) / d).clamp(-0.6, 0.9);
                    (dark::toward(you, p), tilt, (d + 1.0).min(self.power.throw))
                }
                None => {
                    let tilt = (0.35 * here.looking_up()).clamp(-0.2, 0.25);
                    (here.looking(), tilt, self.power.throw)
                }
            };
            let (s, c) = (way as f32).sin_cos();
            let at = set.rel(hand);
            let (tilt, far) = (tilt as f32, far as f32);
            gloom::beam(&mut set.mesh, at, norm([s, tilt, -c]), far, 1.5, t);
        }
        if self.wind > 0.0 {
            let k = (self.wind.min(9.0 - self.wind) / 1.5).clamp(0.0, 1.0);
            let at = set.rel(you);
            gloom::blown(&mut set.mesh, at, k as f32, t);
        }
    }

    fn signs(&mut self, here: &mut Here) -> Vec<Sign> {
        if self.trials.on.is_some() || self.fight.is_some() {
            return Vec::new();
        }
        let round = self.round();
        let mut all: Vec<Sign> = self
            .trials
            .courses
            .iter()
            .enumerate()
            .map(|(k, c)| Sign {
                kind: "trial",
                at: [c.start[0], c.start[1] + 4.4, c.start[2]],
                name: Some(match round {
                    Some((of, _)) if of == k => {
                        format!("{}, and today's round", trials::name(c.by))
                    }
                    _ => trials::name(c.by).into(),
                }),
            })
            .collect();
        if here.lit().iter().all(|l| *l) {
            let [x, y, z] = self.arena;
            all.push(Sign {
                kind: "night",
                at: [x, y + 5.0, z],
                name: Some(night::NAMES[self.land].0.into()),
            });
        }
        if let Some((n, [x, y, z])) = self.mine().spilt {
            all.push(Sign {
                kind: "spilt",
                at: [x, y + 1.5, z],
                name: Some(format!("{n} glims you dropped")),
            });
        }
        all
    }

    fn goal(&mut self, here: &mut Here) -> Option<Goal> {
        let goal = |title: &str, hint: String, at| {
            Some(Goal {
                title: title.into(),
                hint,
                at,
            })
        };
        if let Some(run) = &self.trials.on {
            let c = &run.course;
            let how = match c.by {
                By::Glider => "Through the rings, high and low. The middle of one lifts you.",
                By::Horse => "Between the posts. The middle carries you on.",
                By::Boat => "Between the buoys, near and far by turns.",
                By::Foot => "Up through the posts. Run where it is level.",
            };
            let [x, y, z] = c.gates[run.gate.min(c.gates.len() - 1)].at;
            let up = if c.by == By::Glider { 0.0 } else { 3.6 };
            return goal(
                trials::name(c.by),
                how.into(),
                Some(("gate", [x, y + up, z])),
            );
        }
        if let Some(f) = &self.fight {
            if f.ending().is_some() {
                return goal("Let it go", "It is giving back what it took.".into(), None);
            }
            if f.shroud < 0.5 {
                let how = "Its heart is bare. Throw your light, and keep the beam on it.";
                return goal("Throw the light back", how.into(), None);
            }
            if let Some([x, y, z]) = f.shelter(&self.shades, here.at()) {
                let how = "The dark is closing in. Stand in the light of a lamp that burns.";
                return goal("Get to a lamp", how.into(), Some(("lamp", [x, y + 2.4, z])));
            }
            let out: Vec<Place> = f.lamps.iter().filter(|l| !l.1).map(|l| l.0).collect();
            let near = out
                .iter()
                .min_by(|a, b| here.away(**a).total_cmp(&here.away(**b)));
            let at = near.map(|q| ("lamp", [q[0], q[1] + 2.4, q[2]]));
            let hint = format!("{} to go. Jump the rings of dark.", out.len());
            return goal("Light the lamps round it", hint, at);
        }
        if let Some((k, n)) = self.keeping {
            let [x, y, z] = here.plan().beacons[k];
            let hint = match n {
                1 => "One of them keeps this beacon dark. Turn your light on it until it goes."
                    .into(),
                _ => format!(
                    "{n} of them keep this beacon dark. Turn your light on them until they go."
                ),
            };
            return goal("See off the shades", hint, Some(("night", [x, y + 5.0, z])));
        }
        if self.due(here) {
            let [x, y, z] = self.arena;
            return goal(
                "Call out the dark",
                "Six beacons burn, and still something stands out there.".into(),
                Some(("night", [x, y + 5.0, z])),
            );
        }
        None
    }

    fn tell(&mut self, here: &mut Here) -> Value {
        let great = self.fight.as_ref().map(|f| {
            json!({
                "name": night::NAMES[self.land].0, "line": night::NAMES[self.land].1, "left": f.left(), "torn": f.shroud < 0.5,
                "at": [f.at[0], f.at[2]],
            })
        });
        let run = self.trials.on.as_ref().map(|r| {
            let c = &r.course;
            json!({
                "best": self.trials.best[r.k].medal, "round": r.twist.is_some(),
                "ahead": self.rival.as_ref().is_some_and(|p| p.pace.through(r.clock)),
                "name": trials::name(c.by), "gate": r.gate, "gates": c.gates.len(),
                "clock": r.clock, "ready": r.ready.max(0.0), "missed": r.missed,
                "times": trials::times(c, self.land),
            })
        });
        let you = here.at();
        let near = self.shades.nearest(you);
        let near = near.filter(|p| flat(*p, you) < 30.0).map(|p| [p[0], p[2]]);
        let own = self.shades.own(you, self.land);
        if great.is_none() && run.is_none() && near.is_none() && !self.lantern.beam {
            return Value::Null;
        }
        json!({ "great": great, "run": run, "near": near, "own": own, "beam": self.lantern.beam })
    }
}

// --- the drawing of it -------------------------------------------------------

impl Dares {
    fn draw_hazards(&self, here: &Here, set: &mut Set) {
        let t = set.t;
        let water = here.water().unwrap_or(f64::MIN);
        // The ground at `r` from `at`, all the way round.
        let ring = |set: &Set, at: &Place, r: f64, n: usize| -> Vec<V3> {
            let on = |k: usize| {
                let a = k as f64 / n as f64 * TAU;
                let (x, z) = (at[0] + r * a.cos(), at[2] - r * a.sin());
                set.rel([x, here.ground(x, z).unwrap_or(at[1]).max(water), z])
            };
            (0..=n).map(on).collect()
        };
        for (i, h) in self.shades.hazards.0.iter().enumerate() {
            match h {
                Hazard::Crow { at, v, .. } => {
                    let (at, v) = (set.rel(*at), [v[0] as f32, v[1] as f32, -v[2] as f32]);
                    haunts::crow(&mut set.mesh, at, v, i as f32, t);
                }
                Hazard::Runner { at, way, .. } => {
                    let at = set.rel(*at);
                    haunts::sheep(&mut set.mesh, at, *way as f32, i as f32, t);
                }
                Hazard::Ray { at, way, far, .. } => {
                    let (s, c) = way.sin_cos();
                    let on = |k: usize| {
                        let r = 2.0 + (far - 2.0) * k as f64 / 16.0;
                        let (x, z) = (at[0] + r * s, at[2] + r * c);
                        set.rel([x, here.ground(x, z).unwrap_or(at[1]).max(water), z])
                    };
                    let along: Vec<V3> = (0..=16).map(on).collect();
                    // (From the lamp on its crook.)
                    let (hs, hc) = self.fight.as_ref().map_or(0.0, |f| f.heading).sin_cos();
                    let (x, z) = (2.85 * hc + 2.3 * hs, 2.3 * hc - 2.85 * hs);
                    let from = set.rel([at[0] + x, at[1] + 6.7, at[2] + z]);
                    haunts::ray(&mut set.mesh, from, &along, t);
                }
                Hazard::Dusk { at, r, safe, .. } => {
                    let round = ring(set, at, *r, 56);
                    haunts::dusk(&mut set.mesh, &round, t);
                    for p in safe {
                        let round = ring(set, p, SHELTER, 28);
                        haunts::shelter(&mut set.mesh, &round, t);
                    }
                }
                Hazard::Wave {
                    at, r, reach, wait, ..
                } => {
                    if *wait > 0.0 {
                        continue;
                    }
                    let round = ring(set, at, *r, gloom::WAVE);
                    let fade = (1.0 - r / reach).clamp(0.0, 1.0).sqrt();
                    gloom::wave(&mut set.mesh, &round, fade as f32, t);
                }
                Hazard::Grasp {
                    at, r, age, due, ..
                } => {
                    let k = if age < due {
                        age / due
                    } else {
                        1.0 + (age - due)
                    };
                    let at = set.rel(*at);
                    gloom::grasp(&mut set.mesh, at, *r as f32, k as f32, t);
                }
                Hazard::Bolt { at, .. } => {
                    let at = set.rel(*at);
                    gloom::bolt(&mut set.mesh, at, 0.42, t);
                }
            }
        }
    }

    fn draw_night(&self, here: &Here, set: &mut Set) {
        let t = set.t;
        if let Some(f) = &self.fight {
            let g = Great {
                bearing: Bearing {
                    heading: f.heading as f32,
                    rear: f.rear as f32,
                    burnt: f.burnt as f32,
                    there: f.there as f32,
                    seed: 1.0,
                    ..Default::default()
                },
                shroud: f.shroud as f32,
                heart: f.heart() as f32,
                down: f.down as f32,
            };
            let at = set.rel(f.at);
            gloom::great(&mut set.mesh, self.land, at, &g, t);
            if let Some(age) = f.ending() {
                for k in 0..4 {
                    let from = 0.5 * f64::from(k);
                    if age > from {
                        let a = ((age - from) as f32 * 0.45).fract();
                        gloom::released(&mut set.mesh, at, 4.5, a);
                    }
                }
            }
            for ((q, lit), b) in f.lamps.iter().zip(&f.burning) {
                let q = set.rel(*q);
                gloom::lamp(&mut set.mesh, q, *b as f32, !lit, t);
            }
        } else if self.due(here) && set.away(self.arena) < 900.0 {
            // Its ground, waiting: the lamps, and a ring where it will be.
            let ground = |x: f64, z: f64| here.ground(x, z).unwrap_or(self.arena[1]);
            if set.away(self.arena) < 250.0 {
                for q in night::lamps(self.land, self.arena, &ground) {
                    let q = set.rel(q);
                    gloom::lamp(&mut set.mesh, q, 0.0, false, t);
                }
            }
            let at = set.rel(here.grounded(self.arena));
            gloom::grasp(&mut set.mesh, at, HOLD as f32, 0.55, t);
            props::shaft(&mut set.mesh, at, t, 1.0);
        }
    }

    fn draw_trials(&self, here: &Here, set: &mut Set) {
        let t = set.t;
        let water = here.water().unwrap_or(f64::MIN);
        let Some(run) = &self.trials.on else {
            if self.fight.is_some() {
                return;
            }
            let round = self.round().map(|r| r.0);
            let all = self.trials.courses.iter().zip(&self.trials.best);
            for (k, (c, best)) in all.enumerate() {
                if set.away(c.start) > 320.0 {
                    continue;
                }
                let afloat = c.by == By::Boat;
                let (s, co) = c.heading.sin_cos();
                // (Beside the way, not in it.)
                let off = if afloat { 0.0 } else { 2.2 };
                let (x, z) = (c.start[0] + off * co, c.start[2] - off * s);
                let y = here.ground(x, z).unwrap_or(c.start[1]).max(water);
                let at = set.rel([x, y, z]);
                let facing = c.heading as f32;
                gloom::post(&mut set.mesh, at, facing, best.medal, afloat, t);
                if round == Some(k) {
                    gloom::today(&mut set.mesh, at, t);
                }
            }
            return;
        };
        let c = &run.course;
        let kind = match c.by {
            By::Glider => GateKind::Sky,
            By::Horse => GateKind::Road,
            By::Boat => GateKind::Water,
            By::Foot => GateKind::Path,
        };
        for (i, g) in c.gates.iter().enumerate() {
            if set.away(g.at) > 600.0 || i + 2 < run.gate || i > run.gate + 4 {
                continue;
            }
            let is = match i as i64 - run.gate as i64 {
                0 => GateIs::Next,
                1 => GateIs::After,
                n if n < 0 => GateIs::Done,
                _ => GateIs::Later,
            };
            let at = match kind {
                GateKind::Path | GateKind::Road => here.grounded(g.at),
                _ => g.at,
            };
            let at = set.rel(at);
            let (h, up, r) = (g.heading as f32, g.climb as f32, g.r as f32);
            gloom::gate(&mut set.mesh, kind, at, h, up, r, is, t);
        }
        let trail: Vec<V3> = self
            .trials
            .ghost()
            .into_iter()
            .map(|p| set.rel(p))
            .collect();
        if set.away(c.start) > 1.0 && !trail.is_empty() {
            gloom::ghost(&mut set.mesh, &trail, t);
        }
    }
}
