//! What lives in the water: the coast's dolphins, Midwinter's whale, and the
//! fish that leap in every lake.

use super::{ease, far, toward, wrap, Asks, Seen};
use crate::game::{Here, Way};
use crate::gfx::roam::math::V3;
use crate::gfx::roam::survey::Place;
use crate::gfx::roam::wild::{self as shapes, Kind};
use crate::parts::Set;
use std::f64::consts::TAU;

/// Seconds between a whale's breaths, a round of them, and how many.
const BREATH: f64 = 9.0;
const ROUND: f64 = 52.0;
const BREATHS: u32 = 3;

/// Dolphins together, or one whale.
pub struct Pod {
    pub kind: Kind,
    pub home: Place,
    /// The middle of them, at the water's level.
    pub at: Place,
    heading: f64,
    speed: f64,
    /// Metres swum, which their leaps go by; and seconds.
    swum: f64,
    t: f64,
    with: f64,
    splashes: Vec<(Place, f32, f64)>,
    spouts: Vec<(Place, f64)>,
}

impl Pod {
    pub fn of(here: &Here, kind: Kind) -> Option<Pod> {
        if !matches!(kind, Kind::Dolphin | Kind::Whale) {
            return None;
        }
        let plan = here.plan();
        let start = plan.start;
        // The nearest wide water: with more of it all round.
        let deep = &plan.places.deep;
        let open = |p: &Place| deep.iter().filter(|q| far(**q, *p) < 130.0).count();
        let home = (deep.iter()).min_by(|a, b| {
            let score = |p: &Place| far(*p, start) - 45.0 * open(p).min(9) as f64;
            score(a).total_cmp(&score(b))
        })?;
        Some(Pod {
            kind,
            home: *home,
            at: *home,
            heading: 0.0,
            speed: 4.0,
            swum: 0.0,
            t: 0.0,
            with: 0.0,
            splashes: Vec::new(),
            spouts: Vec::new(),
        })
    }

    /// Metres under them, or none where it is not known.
    fn depth(here: &Here, x: f64, z: f64) -> Option<f64> {
        Some(here.water()? - here.ground(x, z)?)
    }

    pub fn step(&mut self, here: &mut Here, you: &Seen, knows: bool, asks: &mut Asks) {
        let dt = here.dt;
        self.t += dt;
        self.splashes.retain(|s| self.t - s.2 < 1.3);
        self.spouts.retain(|s| self.t - s.1 < 3.2);
        if let Some(w) = here.water() {
            self.at[1] = w;
        }
        let whale = self.kind == Kind::Whale;
        let off = far(self.at, you.at);
        let sailing = you.way == Way::Boat;
        let speed = here.speed();
        // Dolphins come to a boat that is going somewhere; a whale goes round.
        let keen = !whale && sailing && speed > 3.0 && off < 150.0;
        let (goal, want) = if keen {
            let (s, c) = here.facing().sin_cos();
            // (Off to one side of the bow, not over it.)
            let ahead = [
                you.at[0] + 9.0 * s + 6.5 * c,
                0.0,
                you.at[2] + 9.0 * c - 6.5 * s,
            ];
            let left = far(self.at, ahead);
            (ahead, (speed + 0.7 * (left - 3.0)).clamp(3.0, 24.0))
        } else {
            let r = if whale { 38.0 } else { 26.0 };
            let w = self.t * if whale { 0.05 } else { 0.13 };
            let to = [self.home[0] + r * w.sin(), 0.0, self.home[2] + r * w.cos()];
            let quick = if whale { 2.2 } else { 4.2 };
            (
                to,
                (0.25 * far(self.at, to)).clamp(quick, if whale { 3.0 } else { 9.0 }),
            )
        };
        let mut heading = toward(self.at, goal);
        let need = if whale { 1.6 } else { 0.9 };
        let deep = |a: f64, r: f64| {
            let (s, c) = a.sin_cos();
            Pod::depth(here, self.at[0] + r * s, self.at[2] + r * c).is_none_or(|d| d > need)
        };
        let reach = if whale { 16.0 } else { 8.0 };
        if let Some(t) = [0.0, 0.5, -0.5, 1.0, -1.0, 1.8, -1.8, 2.8]
            .into_iter()
            .find(|t| deep(heading + t, reach))
        {
            heading += t;
        }
        let by = wrap(heading - self.heading);
        let nimble = if whale { 0.22 } else { 1.9 };
        self.heading = wrap(self.heading + (by * 1.4).clamp(-nimble, nimble) * dt);
        self.speed = ease(self.speed, want, 1.2, dt);
        let (s, c) = self.heading.sin_cos();
        self.at[0] += self.speed * dt * s;
        self.at[2] += self.speed * dt * c;
        let before = self.swum;
        self.swum += self.speed * dt;
        if whale {
            self.breathe(you, off, dt, asks);
            return;
        }
        for k in 0..self.many() {
            let (long, start) = Pod::leaping(k);
            let was = ((before + start) / long).rem_euclid(1.0);
            let now = ((self.swum + start) / long).rem_euclid(1.0);
            for edge in [0.0f64, 0.42] {
                if (was < edge || was > now) && now >= edge && (now - edge) < 0.2 {
                    let p = self.place(k, 0.0);
                    self.splashes.push((p, 1.5, self.t));
                    if k == 0 && off < 60.0 {
                        asks.sounds.push(("splash", p));
                    }
                }
            }
        }
        // Alongside a while, and they know the boat; and once they do, it
        // goes the better for their company.
        self.with = if keen && off < 24.0 {
            self.with + dt
        } else {
            0.0
        };
        if self.with > 3.0 {
            if !knows {
                asks.known = true;
                asks.sounds.push(("dolphin", self.at));
            } else if here.pressing().is_none() {
                here.spur(2.6 * dt);
            }
        }
        if self.with > 0.0 && (self.with / 7.0).fract() < dt / 7.0 {
            asks.sounds.push(("dolphin", self.at));
        }
    }

    fn many(&self) -> usize {
        if self.kind == Kind::Whale {
            1
        } else {
            4
        }
    }

    /// How far one goes between leaps, and where in that it starts.
    fn leaping(k: usize) -> (f64, f64) {
        (17.0 + 2.6 * k as f64, 6.1 * k as f64)
    }

    /// Where dolphin `k` is, `x` metres ahead of its middle.
    fn place(&self, k: usize, x: f64) -> Place {
        let (s, c) = self.heading.sin_cos();
        let (fore, side) = [(0.0, 0.0), (-3.4, 2.4), (-2.2, -2.6), (-6.4, 0.4)][k % 4];
        let (long, start) = Pod::leaping(k);
        let f = ((self.swum + start + x) / long).rem_euclid(1.0);
        // Out of the water for two fifths of it, under for the rest.
        let y = if f < 0.42 {
            1.35 * (f / 0.42 * TAU * 0.5).sin()
        } else {
            -((f - 0.42) / 0.58 * TAU * 0.5).sin()
        };
        let a = fore + x;
        [
            self.at[0] + a * s + side * c,
            self.at[1] - 0.22 + y,
            self.at[2] + a * c - side * s,
        ]
    }

    /// Up for a few breaths, then down with its tail in the air.
    fn breathe(&mut self, you: &Seen, off: f64, dt: f64, asks: &mut Asks) {
        let t = self.t.rem_euclid(ROUND);
        for k in 0..BREATHS {
            let at = 2.0 + BREATH * f64::from(k);
            if t >= at && t - dt < at {
                let (s, c) = self.heading.sin_cos();
                let p = [self.at[0] + 4.2 * s, self.at[1] + 0.5, self.at[2] + 4.2 * c];
                self.spouts.push((p, self.t));
                asks.sounds.push(("whale", p));
            }
        }
        self.with = if off < 75.0 && self.up() > 0.5 && you.way != Way::Glide {
            self.with + dt
        } else {
            0.0
        };
        if self.with > 4.0 {
            asks.known = true;
        }
    }

    /// How far up a whale is: 1 at the top of a breath.
    fn up(&self) -> f64 {
        let t = self.t.rem_euclid(ROUND);
        let last = 2.0 + BREATH * f64::from(BREATHS - 1);
        if t > last + 7.0 {
            0.0
        } else {
            1.0
        }
    }

    /// The whale's middle line, `x` metres ahead of its middle.
    fn whale(&self, x: f64) -> Place {
        let (s, c) = self.heading.sin_cos();
        let t = self.t.rem_euclid(ROUND);
        let last = 2.0 + BREATH * f64::from(BREATHS - 1);
        // (Each piece of it goes where the piece ahead has been.)
        let line = |t: f64| -> f64 {
            if t < last + 4.0 {
                // Rolling at the top.
                -0.62 + 0.50 * ((t - 2.0) / BREATH * TAU).cos()
            } else if t < last + 12.0 {
                let k = (t - last - 4.0) / 8.0;
                -1.12 + 1.5 * (k * TAU * 0.5).sin() * (1.0 - k) - 9.0 * k * k
            } else {
                let k = ((t - last - 12.0) / (ROUND - last - 12.0)).clamp(0.0, 1.0);
                -10.1 + 9.98 * k * k * (3.0 - 2.0 * k)
            }
        };
        let piece = (t + x / 3.0).rem_euclid(ROUND);
        [
            self.at[0] + x * s,
            self.at[1] + line(piece),
            self.at[2] + x * c,
        ]
    }

    pub fn draw(&self, set: &mut Set, seen: &dyn Fn(Place) -> Option<f64>, _: f64) {
        for (p, size, since) in &self.splashes {
            let at = set.rel([p[0], self.at[1], p[2]]);
            let age = ((self.t - since) / 1.2) as f32;
            shapes::splash(&mut set.mesh, at, *size, age, *since as f32);
        }
        for (p, since) in &self.spouts {
            let at = set.rel(*p);
            shapes::spout(&mut set.mesh, at, ((self.t - since) / 3.0) as f32);
        }
        let Some(off) = seen(self.at) else { return };
        let right: V3 = {
            let (s, c) = (self.heading as f32).sin_cos();
            [c, 0.0, s]
        };
        for k in 0..self.many() {
            let whale = self.kind == Kind::Whale;
            let rel: Vec<V3> = (-40..=40)
                .map(|i| {
                    let x = f64::from(i) * if whale { 0.18 } else { 0.036 };
                    set.rel(if whale {
                        self.whale(x)
                    } else {
                        self.place(k, x)
                    })
                })
                .collect();
            let step = if whale { 0.18f32 } else { 0.036 };
            let along = |x: f32| {
                let f = (x / step + 40.0).clamp(0.0, 79.999);
                let i = f as usize;
                crate::gfx::roam::math::lerp(rel[i], rel[i + 1], f - i as f32)
            };
            let beat = (self.t * if whale { 0.28 } else { 1.7 } + k as f64 * 0.3).fract();
            shapes::swimmer(
                &mut set.mesh,
                self.kind,
                &along,
                right,
                beat as f32,
                off as f32,
            );
        }
    }
}

/// Fish that leap now and then, wherever there is water by the player.
#[derive(Default)]
pub struct Leaps {
    next: f64,
    /// Where from, which way, since when, and how big.
    now: Option<(Place, f64, f64, f64)>,
    fell: Option<(Place, f64)>,
    t: f64,
    n: i32,
}

const LEAP: f64 = 0.95;

impl Leaps {
    pub fn step(&mut self, here: &Here, heard: &mut Vec<Place>) {
        self.t += here.dt;
        if let Some((p, a, since, size)) = self.now {
            if self.t - since > LEAP {
                let far = 1.9 * size;
                let down = [p[0] + far * a.sin(), p[1], p[2] + far * a.cos()];
                self.fell = Some((down, self.t));
                heard.push(down);
                self.now = None;
            }
        }
        if self.fell.is_some_and(|f| self.t - f.1 > 1.2) {
            self.fell = None;
        }
        // (No fish leaps through the ice.)
        if self.t < self.next || here.land() == 5 {
            return;
        }
        self.n += 1;
        let r = |k: u32| super::chance(self.n, here.land() as i32, 60 + k);
        self.next = self.t + 2.5 + 6.0 * r(0);
        let Some(w) = here.water() else { return };
        for k in 0..6 {
            let a = here.looking() + 1.6 * (r(1 + 2 * k) - 0.5);
            let off = 9.0 + 34.0 * r(2 + 2 * k);
            let (x, z) = (here.at()[0] + off * a.sin(), here.at()[2] + off * a.cos());
            let deep = |x: f64, z: f64| here.ground(x, z).is_some_and(|h| w - h > 0.9);
            let way = r(20 + k) * TAU;
            if deep(x, z) && deep(x + 2.5 * way.sin(), z + 2.5 * way.cos()) {
                let size = 0.8 + 0.7 * r(30);
                self.now = Some(([x, w, z], way, self.t, size));
                return;
            }
        }
    }

    pub fn draw(&self, set: &mut Set) {
        if let Some((p, a, since, size)) = self.now {
            let t = (self.t - since) / LEAP;
            let (s, c) = a.sin_cos();
            let place = |k: f64| {
                let f = 1.9 * size * k;
                let y = 3.4 * size * 0.75 * k * (1.0 - k) - 0.10;
                [p[0] + f * s, p[1] + y, p[2] + f * c]
            };
            let line: Vec<V3> = (0..5)
                .map(|i| set.rel(place(t + 0.13 - 0.065 * f64::from(i))))
                .collect();
            shapes::fish(&mut set.mesh, &line, (0.055 * size) as f32, set.t);
            let at = set.rel(p);
            shapes::splash(&mut set.mesh, at, 0.7, t as f32, since as f32);
        }
        if let Some((p, since)) = self.fell {
            let at = set.rel(p);
            shapes::splash(
                &mut set.mesh,
                at,
                0.8,
                ((self.t - since) / 1.1) as f32,
                since as f32,
            );
        }
    }
}
