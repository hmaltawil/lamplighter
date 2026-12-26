//! The old lamps: slung beneath moored balloons, higher than a plain sail
//! will take you, and out in the water where a current runs. Not one is
//! asked for; they hang there until your things are good enough, or you are.

use crate::game::{Here, Way};
use crate::gfx::roam::survey::{Place, Plan};
use crate::gfx::roam::wares;
use crate::parts::{Set, Sign};
use lamplighter_rules::Reward;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// So high over the ground (m).
    Moored(f64),
    Current,
}

struct Lamp {
    kind: Kind,
    /// On the ground under it, or on the water.
    at: Place,
    key: String,
    lit: bool,
    burning: f32,
    /// Where foam can be drawn round it: known once the land is there.
    foam: Option<Vec<bool>>,
}

#[derive(Default)]
pub struct Lamps {
    all: Vec<Lamp>,
}

const LOW: f64 = 28.5;
const HIGH: f64 = 52.0;
const PAYS: [Reward; 3] = [
    Reward {
        glims: 35,
        renown: 8,
        items: &[],
    },
    Reward {
        glims: 70,
        renown: 14,
        items: &[("oil", 1)],
    },
    Reward {
        glims: 55,
        renown: 12,
        items: &[("gust", 1)],
    },
];

/// How far out the current runs, where it is strongest, and how strong
/// (m/s): a little more than the boat as it comes can row.
const RUNS: f64 = 54.0;
const WORST: f64 = 32.0;
const CURRENT: f64 = 16.8;
const ARMS: usize = 22;
const ALONG: usize = 5;

fn current(r: f64) -> f64 {
    let off = (r - WORST) / (RUNS - WORST);
    CURRENT * (1.0 - off * off).max(0.0)
}

fn from(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// Where a lamp would be in the way of something else.
fn taken(plan: &Plan) -> Vec<Place> {
    (plan.beacons.iter())
        .chain(&plan.rings)
        .chain([&plan.start, &plan.ember])
        .copied()
        .chain(plan.places.market.iter().map(|s| s.at))
        .collect()
}

/// The middle of the water where the current runs, if this land has one.
fn swept(here: &Here) -> Option<Place> {
    let plan = here.plan();
    let taken = taken(&plan);
    (plan.places.deep.iter().copied())
        .filter(|q| taken.iter().all(|t| from(*t, *q) > 95.0))
        .min_by(|a, b| from(*a, plan.start).total_cmp(&from(*b, plan.start)))
}

/// `at`, or the nearest place to it out of the current: for what must be
/// reached in any boat.
pub fn out_of_current(here: &Here, at: Place) -> Place {
    const STILL: f64 = RUNS + 8.0;
    let Some(mid) = swept(here).filter(|m| from(*m, at) < STILL) else {
        return at;
    };
    let a = (at[0] - mid[0]).atan2(at[2] - mid[2]);
    [mid[0] + STILL * a.sin(), at[1], mid[2] + STILL * a.cos()]
}

impl Lamps {
    /// Choose where this land's stand: the same each time it is come to.
    pub fn find(here: &Here) -> Lamps {
        let plan = here.plan();
        let p = &plan.places;
        let taken = taken(&plan);
        let clear = |q: Place, r: f64| taken.iter().all(|t| from(*t, q) > r);
        let mut all = Vec::new();
        let mut add = |k: usize, kind: Kind, at: Place| {
            let key = format!("shops:lamp:{}:{k}", here.land());
            let lit = here.pack().once.contains(&key);
            all.push(Lamp {
                kind,
                at,
                key,
                lit,
                burning: if lit { 1.0 } else { 0.0 },
                foam: None,
            });
        };
        let best = |far: f64, not: Option<Place>| {
            let mut spots: Vec<Place> =
                p.wild.iter().copied().filter(|q| clear(*q, 75.0)).collect();
            spots.retain(|q| not.is_none_or(|n| from(n, *q) > 220.0));
            spots.sort_by(|a, b| {
                let off = |q: &Place| (from(*q, plan.start) - far).abs();
                off(a).total_cmp(&off(b))
            });
            spots.first().copied()
        };
        let low = best(260.0, None);
        if let Some(at) = low {
            add(0, Kind::Moored(LOW), at);
        }
        if let Some(at) = best(520.0, low) {
            add(1, Kind::Moored(HIGH), at);
        }
        if let Some(at) = swept(here) {
            add(2, Kind::Current, at);
        }
        Lamps { all }
    }

    pub fn step(&mut self, here: &mut Here) {
        let you = here.at();
        for (k, l) in self.all.iter_mut().enumerate() {
            let to = if l.lit { 1.0 } else { 0.0 };
            l.burning += (to - l.burning) * (here.dt as f32 * 1.4).min(1.0);
            let away = here.away(l.at);
            let touched = match l.kind {
                Kind::Moored(up) => {
                    let foot = here.grounded(l.at)[1] + up;
                    away < 6.0 && (foot - 3.5..foot + 4.5).contains(&(you[1] + 0.8))
                }
                Kind::Current => {
                    if here.way() == Way::Boat && away < RUNS && !l.lit {
                        let v = current(away);
                        let out = [(you[0] - l.at[0]) / away, (you[2] - l.at[2]) / away];
                        here.shove([v * out[0], v * out[1]]);
                        if away < WORST + 14.0 && here.stat(lamplighter_rules::Stat::Sail) < 16.0 {
                            here.offer(
                                "The current is stronger than your oars. A better boat would hold",
                            );
                        }
                    }
                    away < 7.0 && (you[1] - l.at[1]).abs() < 8.0
                }
            };
            if touched && !l.lit {
                l.lit = true;
                here.give_once(&l.key, &PAYS[k.min(2)], "An old lamp lit");
                here.sound("light");
                here.event(format!("shops:lamp:{k}"));
                if l.kind != Kind::Current {
                    here.lift(9.0);
                }
            }
        }
    }

    pub fn draw(&mut self, here: &Here, set: &mut Set) {
        let t = set.t;
        for (k, l) in self.all.iter_mut().enumerate() {
            let away = set.away(l.at);
            if away > 900.0 {
                continue;
            }
            match l.kind {
                Kind::Moored(up) => {
                    let g = here.grounded(l.at);
                    let at = set.rel([g[0], g[1] + up, g[2]]);
                    let colours = here.land() + 3 * k;
                    wares::moored(&mut set.mesh, at, up as f32, l.burning, t, colours);
                }
                Kind::Current => {
                    let at = set.rel(l.at);
                    wares::sea_lamp(&mut set.mesh, at, l.burning, t);
                    if !l.lit && away < 220.0 {
                        l.draw_current(here, set);
                    }
                }
            }
        }
    }

    pub fn signs(&self, here: &Here) -> Vec<Sign> {
        // (Seen on the compass only from fairly near: they are for finding.)
        let near = self
            .all
            .iter()
            .filter(|l| !l.lit && here.away(l.at) < 320.0);
        near.map(|l| {
            let up = match l.kind {
                Kind::Moored(up) => up,
                Kind::Current => 3.0,
            };
            Sign {
                kind: "old-lamp",
                at: [l.at[0], l.at[1] + up, l.at[2]],
                name: Some("An old lamp, unlit".into()),
            }
        })
        .collect()
    }
}

impl Lamp {
    /// Foam going round and out with the water.
    fn draw_current(&mut self, here: &Here, set: &mut Set) {
        let at = self.at;
        let point = |a: f64, r: f64| [at[0] + r * a.sin(), at[1], at[2] + r * a.cos()];
        let arm = |k: usize| k as f64 / ARMS as f64 * std::f64::consts::TAU;
        let ring = |j: f64| 12.0 + (RUNS - 12.0) * j / ALONG as f64;
        if self.foam.is_none() && here.ground(at[0], at[2]).is_some() {
            let mut wet = Vec::new();
            for k in 0..ARMS {
                for j in 0..=ALONG {
                    let p = point(arm(k), ring(j as f64));
                    wet.push(here.ground(p[0], p[2]).is_some_and(|g| g < at[1] - 0.4));
                }
            }
            self.foam = Some(wet);
        }
        let Some(wet) = &self.foam else {
            return;
        };
        let t = f64::from(set.t);
        for k in 0..ARMS {
            for j in 0..ALONG {
                let go = (t * 0.42 + (k * 5 % 7) as f64 / 7.0).fract();
                let r = ring(j as f64 + go);
                let long = 1.2 + 0.32 * current(r);
                let a = arm(k) + 0.012 * r;
                let near = (((a / std::f64::consts::TAU).fract() * ARMS as f64) as usize) % ARMS;
                if !wet[near * (ALONG + 1) + j] || !wet[near * (ALONG + 1) + j + 1] {
                    continue;
                }
                let lift = |p: Place| [p[0], p[1] + 0.07, p[2]];
                let (p, q) = (point(a, r), point(a + 0.012 * long, r + long));
                let fade = ((RUNS - r) / 14.0).clamp(0.0, 1.0) * (go * 5.0).min(1.0);
                let (p, q) = (set.rel(lift(p)), set.rel(lift(q)));
                wares::foam(
                    &mut set.mesh,
                    p,
                    q,
                    0.34 * fade as f32 + 0.05,
                    0.6 + 0.4 * fade as f32,
                );
            }
        }
    }
}
