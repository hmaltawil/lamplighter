//! The people of the villages who have no part in the story: they come out
//! as the beacons are lit, fetch water, sweep, carry, sit, talk to each
//! other and to whoever stops, and get out of a horse's way. What they say
//! is in `lines.rs`.

mod day;
pub mod lines;

use super::{Part, Set};
use crate::folk::{self, Own};
use crate::game::{Here, Way};
use crate::gfx::roam::character::{joints, Doing, Moves, GRANDFATHER, GRANDMOTHER, WOMAN};
use crate::gfx::roam::math::{add, cross, norm, scale, V3};
use crate::gfx::roam::people::{self, Held};
use crate::gfx::roam::survey::Place;
use crate::gfx::roam::Mesh;
use crate::parts::quests::story::Dress;
use crate::world::TimeOfDay;
use day::{Errand, Town, What};
use serde_json::{json, Value};
use std::f64::consts::{PI, TAU};

/// The most who are out in a village at once.
const MOST: usize = 8;
/// How near someone is spoken to from (m).
const NEAR: f64 = 2.6;
/// Metres a second at a walk.
const PACE: f64 = 1.25;

/// One of them.
struct Soul {
    name: &'static str,
    own: Own,
    dress: Dress,
    /// Along the village's street and right of it.
    at: [f64; 2],
    heading: f64,
    speed: f64,
    pace: f64,
    gait: f64,
    /// Where they are going, the way there still to walk, and what they are
    /// at once there.
    errand: Errand,
    way: Vec<[f64; 2]>,
    /// Seconds left of it; and how long they have been held up on the way.
    left: f64,
    stuck: f64,
    /// Indoors.
    inside: bool,
    hands: Held,
    doing: Doing,
    much: f64,
    /// How far they have turned their head, and seconds left of a wave, of
    /// a cheer, of talking to the lamplighter, and until they wave again.
    turned: f64,
    wave: f64,
    cheer: f64,
    talk: f64,
    again: f64,
    /// Jumping out of the way: which way, and how long for.
    leap: ([f64; 2], f64),
    said: usize,
}

#[derive(Default)]
pub struct Villagers {
    /// Which of the land's villages they are drawn up for.
    town: Option<Town>,
    souls: Vec<Soul>,
    /// How many beacons were burning when each land's villagers last spoke
    /// of it.
    told: [u8; 6],
    /// Those who have given something, by land.
    gave: Vec<String>,
    seed: u32,
    /// Seconds until anyone calls out again.
    hush: f64,
}

fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

impl Villagers {
    /// A number from 0 to 1, another each time.
    fn chance(&mut self) -> f64 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        f64::from(self.seed >> 8) / f64::from(1u32 << 24)
    }

    /// How many are out, with so many beacons burning.
    fn out(lit: usize) -> usize {
        (2 + lit).min(MOST)
    }

    /// People a village: the same ones each time they come to it.
    fn draw_up(&mut self, here: &Here, k: usize) {
        let plan = here.plan();
        let Some(v) = plan.villages.get(k) else {
            return;
        };
        let land = here.land();
        let town = Town::new(k, v);
        self.seed = (land * 97 + k * 31 + 5) as u32;
        self.souls.clear();
        for n in 0..MOST {
            let own = folk::stranger((1000 + land * 100 + k * 10 + n) as u32);
            let she = [WOMAN, GRANDMOTHER].contains(&own.face);
            let old = [GRANDFATHER, GRANDMOTHER].contains(&own.face);
            let first = n + k * MOST;
            let name = lines::name(land, she, first);
            let mut soul = Soul {
                name,
                dress: lines::dress(land, she, old, first),
                own,
                at: [0.0; 2],
                heading: self.chance() * TAU,
                speed: 0.0,
                pace: PACE
                    * if old {
                        0.72
                    } else {
                        0.92 + 0.2 * self.chance()
                    },
                gait: self.chance(),
                errand: Errand::default(),
                way: Vec::new(),
                left: 0.0,
                stuck: 0.0,
                inside: false,
                hands: Held::Nothing,
                doing: Doing::Nothing,
                much: 1.0,
                turned: 0.0,
                wave: 0.0,
                cheer: 0.0,
                talk: 0.0,
                again: 0.0,
                leap: ([0.0; 2], 0.0),
                said: n,
            };
            // They are in the middle of something already.
            soul.errand = town.errand(n, old, &self.taken(), || self.chance());
            soul.at = soul.errand.at;
            soul.heading = soul.errand.heading;
            soul.left = soul.errand.takes * self.chance();
            soul.hands = soul.errand.what.with(land);
            self.souls.push(soul);
        }
        self.town = Some(town);
    }

    /// The places someone is at, or on their way to.
    fn taken(&self) -> Vec<[f64; 2]> {
        self.souls.iter().map(|s| s.errand.at).collect()
    }
}

impl Part for Villagers {
    fn id(&self) -> &'static str {
        "villagers"
    }

    fn load(&mut self, kept: Value) {
        if let Ok(told) = serde_json::from_value(kept["told"].clone()) {
            self.told = told;
        }
        if let Ok(gave) = serde_json::from_value(kept["gave"].clone()) {
            self.gave = gave;
        }
    }

    fn save(&self) -> Value {
        json!({ "told": self.told, "gave": self.gave })
    }

    /// Where everyone is and what they are at, for `tools/play/village.js`.
    fn does(&mut self, here: &mut Here, _: &Value) -> Result<Value, String> {
        let Some(town) = &self.town else {
            return Ok(json!([]));
        };
        let out = Self::out(here.lit().iter().filter(|l| **l).count());
        let of = |s: &Soul| {
            let what = format!("{:?}", s.errand.what);
            let doing = format!("{:?}", s.doing);
            json!({ "name": s.name, "at": town.world(s.at), "local": s.at, "facing": s.heading,
                "what": what, "doing": doing, "walks": !s.way.is_empty(), "inside": s.inside,
                "stuck": s.stuck })
        };
        Ok(self.souls.iter().take(out).map(of).collect())
    }

    fn arrive(&mut self, _: &mut Here) {
        self.town = None;
        self.souls.clear();
    }

    fn heard(&mut self, _: &mut Here, event: &str) {
        // Whoever is about sees a beacon take.
        if event.starts_with("lit:") {
            for (n, s) in self.souls.iter_mut().enumerate() {
                s.cheer = 5.0 + 0.3 * n as f64;
            }
        }
    }

    fn step(&mut self, here: &mut Here) {
        let you = here.at();
        let far = |p: Place| (p[0] - you[0]).hypot(p[2] - you[2]);
        let plan = here.plan();
        let near = (plan.villages.iter().enumerate())
            .map(|(k, v)| (k, far(v.at)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((k, away)) = near.filter(|n| n.1 < 190.0) else {
            self.town = None;
            return;
        };
        if self.town.as_ref().is_none_or(|t| t.k != k) {
            self.draw_up(here, k);
        }
        let Some(town) = self.town.take() else { return };
        if away < 150.0 && here.dt > 0.0 {
            self.go_about(here, &town);
            self.meet(here, &town);
        }
        self.town = Some(town);
    }

    fn draw(&mut self, here: &mut Here, set: &mut Set) {
        let Some(town) = &self.town else { return };
        let out = Self::out(here.lit().iter().filter(|l| **l).count());
        for (n, s) in self.souls.iter().take(out).enumerate() {
            if s.inside {
                continue;
            }
            let at = town.world(s.at);
            let at = [at[0], here.ground(at[0], at[1]).unwrap_or(town.high), at[1]];
            if set.away(at) < 130.0 {
                paint(s, at, set, n);
            }
        }
    }
}

impl Villagers {
    /// Each a little further into their day.
    fn go_about(&mut self, here: &mut Here, town: &Town) {
        let dt = here.dt;
        let land = here.land();
        let lit = here.lit().iter().filter(|l| **l).count();
        let out = Self::out(lit);
        let you = here.at();
        let me = town.local([you[0], you[2]]);
        let v = here.velocity();
        let (s, c) = town.heading.sin_cos();
        let rush = [v[0] * s + v[2] * c, v[0] * c - v[2] * s];
        let fast = rush[0].hypot(rush[1]);
        let low = you[1] - town.high < 4.0;
        for n in 0..self.souls.len().min(out) {
            let taken = self.taken();
            let others: Vec<[f64; 2]> = (self.souls.iter().enumerate())
                .filter(|(k, s)| *k != n && *k < out && !s.inside)
                .map(|(_, s)| s.at)
                .collect();
            let mut seed = self.seed;
            let mut chance = || {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                f64::from(seed >> 8) / f64::from(1u32 << 24)
            };
            let s = &mut self.souls[n];
            for t in [&mut s.wave, &mut s.cheer, &mut s.talk, &mut s.again] {
                *t = (*t - dt).max(0.0);
            }
            let to = [me[0] - s.at[0], me[1] - s.at[1]];
            let away = to[0].hypot(to[1]);

            // A horse at a gallop: out of its way.
            let toward = -(rush[0] * to[0] + rush[1] * to[1]) / away.max(0.1);
            if low && !s.inside && fast > 5.0 && s.leap.1 <= 0.0 && away < 0.95 * fast {
                let d = rush.map(|r| r / fast);
                let side = -to[0] * d[1] + to[1] * d[0];
                if toward > 0.7 * fast && side.abs() < 1.9 {
                    let k = if side > 0.0 { 1.0 } else { -1.0 };
                    s.leap = ([d[1] * k, -d[0] * k], 0.75);
                    if s.errand.what == What::Sit {
                        s.leap.1 = 0.0;
                    } else if self.hush <= 0.0 {
                        self.hush = 9.0;
                        here.say(Some(s.name), lines::pick(lines::WHOA, s.said));
                        s.said += 1;
                    }
                }
            }
            if s.leap.1 > 0.0 {
                s.leap.1 -= dt;
                let by = 2.7 * dt;
                let next = [s.at[0] + s.leap.0[0] * by, s.at[1] + s.leap.0[1] * by];
                if !here.blocked(town.place(next)) {
                    s.at = next;
                }
                s.speed += (2.7 - s.speed) * (1.0 - (-9.0 * dt).exp());
                s.gait += s.speed * dt / 1.5;
                let a = town.heading + s.leap.0[1].atan2(s.leap.0[0]);
                s.heading += wrap(a - s.heading) * (1.0 - (-9.0 * dt).exp());
                if s.leap.1 <= 0.0 && s.way.is_empty() {
                    s.way = vec![s.errand.at];
                }
                continue;
            }

            let held_up = s.talk > 0.0 || s.wave > 0.0 && s.way.is_empty() || s.cheer > 0.0;
            let mut going = 0.0;
            if held_up {
                // Facing whom they talk to.
                if s.talk > 0.0 && s.errand.what != What::Sit {
                    let a = town.heading + to[1].atan2(to[0]);
                    s.heading += wrap(a - s.heading) * (1.0 - (-4.0 * dt).exp());
                }
            } else if let Some(&next) = s.way.first() {
                let d = [next[0] - s.at[0], next[1] - s.at[1]];
                let left = d[0].hypot(d[1]);
                let close = if s.way.len() > 1 { 0.7 } else { 0.12 };
                if left < close {
                    s.way.remove(0);
                    if s.way.is_empty() {
                        s.left = s.errand.takes;
                        s.inside = s.errand.what == What::Home;
                        s.hands = s.errand.what.with(land);
                    }
                } else {
                    // Straight there, or round what is in the way.
                    let a = d[1].atan2(d[0]);
                    let clear = |a: f64| {
                        let p = [s.at[0] + 0.8 * a.cos(), s.at[1] + 0.8 * a.sin()];
                        let met = |q: &[f64; 2]| (q[0] - p[0]).hypot(q[1] - p[1]) < 0.6;
                        left < 0.8
                            || !(here.blocked(town.place(p)) || met(&me) || others.iter().any(met))
                    };
                    let turn = [0.0, 0.6, -0.6, 1.2, -1.2, 1.8, -1.8];
                    let to = turn.into_iter().map(|t| a + t).find(|a| clear(*a));
                    // (Held up too long, they squeeze through.)
                    s.stuck = if to == Some(a) { 0.0 } else { s.stuck + dt };
                    let to = if s.stuck > 6.0 { Some(a) } else { to };
                    if let Some(a) = to {
                        going = s.pace * (left / 0.5).clamp(0.35, 1.0);
                        let turn = wrap(town.heading + a - s.heading);
                        s.heading += turn * (1.0 - (-5.0 * dt).exp());
                        let on = going * (1.0 - turn.abs() / PI);
                        s.at[0] += a.cos() * on * dt;
                        s.at[1] += a.sin() * on * dt;
                    }
                }
            } else {
                s.left -= dt;
                let still = s.errand.what == What::Sweep;
                let sway = if still {
                    0.35 * (0.23 * here.clock()).sin()
                } else {
                    0.0
                };
                let a = wrap(s.errand.heading + sway - s.heading);
                s.heading += a * (1.0 - (-4.0 * dt).exp());
                if s.left <= 0.0 {
                    let was = s.errand.what;
                    let old = [GRANDFATHER, GRANDMOTHER].contains(&s.own.face);
                    s.errand = town.errand(n, old, &taken, &mut chance);
                    // (What was fetched is taken home.)
                    if matches!(was, What::Water | What::Fetch) {
                        s.errand = town.home(n);
                        s.hands = was.carries(land);
                    } else {
                        s.hands = Held::Nothing;
                    }
                    s.inside = false;
                    s.way = day::way(s.at, s.errand.at);
                }
            }
            s.speed += (going - s.speed) * (1.0 - (-7.0 * dt).exp());
            s.gait += s.speed * dt / (1.25 + 0.27 * s.speed);
            // Not through the lamplighter.
            if away < 0.55 && !s.inside && s.errand.what != What::Sit {
                let k = (0.55 - away) / away.max(0.05);
                s.at = [s.at[0] - to[0] * k, s.at[1] - to[1] * k];
            }

            // What their hands do.
            let dark = lit < 3 || here.hour() == TimeOfDay::Night;
            let walks = !s.way.is_empty();
            if s.hands == Held::Nothing && walks && dark && n % 2 == 0 {
                s.hands = Held::Lantern;
            }
            let doing = if s.cheer > 0.0 && s.hands == Held::Nothing {
                Doing::Cheer
            } else if s.wave > 0.0 {
                Doing::Wave
            } else {
                match s.hands {
                    Held::Pail => Doing::Pail,
                    Held::Basket(_) => Doing::Basket,
                    Held::Lantern => Doing::Lantern,
                    _ if s.talk > 0.0 => Doing::Talk,
                    Held::Broom if !walks => Doing::Sweep,
                    _ if walks => Doing::Nothing,
                    _ => s.errand.what.doing(here.clock(), n),
                }
            };
            // From one thing to the next by way of neither.
            if doing == s.doing {
                s.much = (s.much + 3.5 * dt).min(1.0);
            } else {
                s.much -= 5.0 * dt;
                if s.much <= 0.0 {
                    (s.doing, s.much) = (doing, 0.0);
                }
            }
            // They look at whoever comes by.
            let look = if away < 9.0 && low {
                let a = wrap(town.heading + to[1].atan2(to[0]) - s.heading);
                if a.abs() < 2.0 {
                    a.clamp(-1.05, 1.05)
                } else {
                    0.0
                }
            } else {
                0.0
            };
            s.turned += (look - s.turned) * (1.0 - (-3.5 * dt).exp());
            self.seed = seed;
        }
        self.hush = (self.hush - dt).max(0.0);
    }

    /// Someone near enough waves, calls out, or is spoken to.
    fn meet(&mut self, here: &mut Here, town: &Town) {
        if !matches!(here.way(), Way::Foot | Way::Horse) {
            return;
        }
        let you = here.at();
        let me = town.local([you[0], you[2]]);
        let land = here.land();
        let lit = here.lit().iter().filter(|l| **l).count();
        let out = Self::out(lit);
        let far = |s: &Soul| (s.at[0] - me[0]).hypot(s.at[1] - me[1]);
        let near = (self.souls.iter().take(out).enumerate())
            .filter(|(_, s)| !s.inside && s.leap.1 <= 0.0)
            .map(|(n, s)| (n, far(s)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((n, away)) = near else { return };

        // News of the beacons goes before them.
        if lit > usize::from(self.told[land]) && away < 13.0 && self.hush <= 0.0 && !here.held() {
            self.told[land] = lit as u8;
            self.hush = 12.0;
            let s = &mut self.souls[n];
            s.cheer = 3.0;
            here.say(Some(s.name), lines::news(lit));
            here.save();
            return;
        }
        let s = &mut self.souls[n];
        if away < 8.0 && s.again <= 0.0 && s.talk <= 0.0 {
            s.again = 70.0;
            s.wave = if s.hands == Held::Nothing { 1.7 } else { 0.0 };
        }
        if away > NEAR || here.speed() > 3.0 || s.talk > 1.2 {
            return;
        }
        if !here.offer(format!("[E] Talk to {}", s.name)) {
            return;
        }
        s.wave = 0.0;
        let rides = here.way() == Way::Horse;
        let id = format!("{land}:{}", s.name);
        let text = if n % 3 == 1 && lit > 0 && !self.gave.contains(&id) {
            // An apple for the horse, once.
            self.gave.push(id);
            here.gather("apple", 1);
            lines::pick(lines::GIFT, n + land)
        } else {
            let t = lines::talk(land, lit, rides, s.said);
            s.said += 1;
            t
        };
        s.talk = 2.0 + 0.045 * text.len() as f64;
        here.say(Some(s.name), text);
    }
}

fn paint(s: &Soul, at: Place, set: &mut Set, n: usize) {
    let away = set.away(at);
    let time = set.t + n as f32 * 11.3;
    let sits = s.errand.what == What::Sit && s.way.is_empty();
    let j = {
        let mut j = joints(&Moves {
            heading: wrap(s.heading) as f32,
            speed: s.speed as f32,
            stride: s.gait.rem_euclid(1.0) as f32,
            sit: if sits { 1.0 } else { 0.0 },
            doing: s.doing,
            much: s.much as f32,
            lean: 0.01 * (time * 0.5).sin(),
            time,
            ..Moves::default()
        });
        let nod = if s.talk > 0.0 {
            0.07 * (time * 2.6).sin()
        } else {
            0.02 * (time * 0.7).sin()
        };
        let turn = s.turned as f32 + 0.06 * (time * 0.31).sin();
        let [f, u, r] = j.head_axes;
        let (sn, cs) = turn.sin_cos();
        let f: V3 = norm(add(add(scale(f, cs), scale(r, sn)), scale(u, -nod)));
        let r = norm(cross(f, u));
        j.head_axes = [f, cross(r, f), r];
        j
    };
    let mut worn = Mesh::default();
    people::dress(&mut worn, &j, &s.dress, &s.own, s.hands, time, away > 18.0);
    set.model(&worn, at, 0.0, 1.0);
    set.someone(people::figure(at, j, &s.dress, &s.own));
}
