//! What keeps some of the hidden chests shut, each a small thing to do: a
//! lock that wants its candles lit together, one that opens to someone who
//! stands still, and one whose spark has run off. And the stray sparks that
//! come by now and then, for whoever can catch them.

use super::{far, lying::chance};
use crate::game::{Here, Way};
use crate::gfx::roam::finds::{self, Find};
use crate::gfx::roam::math::{add, scale, V3};
use crate::gfx::roam::survey::Place;
use crate::gfx::roam::{props, Mesh, MAT_LAMP, MAT_MATT};
use crate::rules::Stat;
use std::collections::VecDeque;
use std::f64::consts::TAU;

/// What a chest asks before it opens.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Keeper {
    Candles,
    Still,
    Spark,
}

/// By a chest's number in its land.
pub fn keeper(chest: usize) -> Option<Keeper> {
    match chest {
        4 | 6 => Some(Keeper::Candles),
        5 => Some(Keeper::Still),
        8 => Some(Keeper::Spark),
        _ => None,
    }
}

/// Seconds a candle burns before the dark has it back, unless all do.
const BURNS: f64 = 13.0;
/// Seconds of standing still.
const STILL: f64 = 5.0;

pub struct Candle {
    pub at: Place,
    /// Seconds it burns yet.
    pub left: f64,
}

/// The chest being seen to.
pub struct Lock {
    pub chest: usize,
    pub candles: Vec<Candle>,
    pub still: f64,
    pub open: bool,
}

impl Lock {
    /// The lock of `chest` at `c`; `None` until the ground is there.
    pub fn new(here: &Here, chest: usize, c: Place) -> Option<Lock> {
        let candles = if keeper(chest) == Some(Keeper::Candles) {
            stand_candles(here, c)?
        } else {
            Vec::new()
        };
        // (With nowhere to stand three, it is not locked.)
        let open = keeper(chest) == Some(Keeper::Candles) && candles.len() < 3;
        Some(Lock {
            chest,
            candles,
            still: 0.0,
            open,
        })
    }

    /// A frame of it, for someone near; whether it opened now.
    pub fn step(&mut self, here: &mut Here, c: Place) -> bool {
        if self.open {
            return false;
        }
        match keeper(self.chest) {
            Some(Keeper::Candles) => {
                let reach = here.stat(Stat::Reach).max(1.5) + 0.7;
                let on = here.on_ground();
                for i in 0..self.candles.len() {
                    let q = &mut self.candles[i];
                    let was = q.left;
                    q.left = (q.left - here.dt).max(0.0);
                    if on && here.away(q.at) < reach && was < BURNS - 1.0 {
                        q.left = BURNS;
                        if was <= 0.0 {
                            let n = self.candles.iter().filter(|q| q.left > 0.0).count();
                            here.sound(&format!("wisp{}", 2 * n));
                        }
                    } else if was > 0.0 && q.left <= 0.0 {
                        here.sound("out");
                    }
                }
                let burning = self.candles.iter().filter(|q| q.left > 0.0);
                let first = burning.clone().map(|q| q.left).reduce(f64::min);
                self.open = burning.count() == self.candles.len();
                if let Some(first) = first.filter(|_| !self.open) {
                    here.show_time(first);
                }
            }
            Some(Keeper::Still) => {
                let close = here.near(c, 4.0) && here.way() == Way::Foot;
                if close && here.speed() < 0.2 {
                    let was = self.still;
                    self.still += here.dt;
                    if was as u32 != self.still as u32 {
                        here.sound(&format!("wisp{}", self.still as u32));
                    }
                } else {
                    self.still = 0.0;
                }
                self.open = self.still >= STILL;
            }
            _ => {}
        }
        self.open
    }

    pub fn says(&self) -> &'static str {
        match keeper(self.chest) {
            Some(Keeper::Candles) => "Shut fast. Three candles stand about it: light all at once",
            Some(Keeper::Still) if self.still > 0.0 => "Quite still. It is coming round to you",
            Some(Keeper::Still) => "It is shy of strangers. Stand still by it",
            _ => "The spark that keeps the lock has run off. Catch it",
        }
    }

    pub fn draw(&self, m: &mut Mesh, t: f32, stand: &dyn Fn(Place) -> V3, chest: V3) {
        for (k, q) in self.candles.iter().enumerate() {
            let p = stand(q.at);
            finds::model(Find::Candle).set(m, p, k as f32 * 2.1, 1.0);
            let top = add(p, [0.0, 1.02, 0.0]);
            if self.open || q.left > 0.0 {
                // (Lower as it burns down.)
                let left = if self.open {
                    1.0
                } else {
                    (q.left / BURNS) as f32
                };
                props::flame(m, top, 0.10 + 0.10 * left, t + k as f32 * 3.0);
            } else {
                // Cold, to be seen from the next.
                m.mat = MAT_LAMP;
                let up = add(top, [0.0, 0.16 + 0.05 * (t * 1.7 + k as f32).sin(), 0.0]);
                props::speck(m, up, 0.09, [0.20, 0.62, 0.90]);
                m.tube(
                    add(top, [0.0, 0.4, 0.0]),
                    add(top, [0.0, 2.6, 0.0]),
                    0.02,
                    0.004,
                    4,
                    [0.08, 0.28, 0.42],
                );
            }
        }
        if self.still > 0.0 && !self.open {
            // Light gathers round it the longer they wait.
            m.mat = MAT_LAMP;
            let u = (self.still / STILL) as f32;
            for k in 0..(16.0 * u) as usize {
                let a = k as f32 * 2.4 + t * 0.8;
                let r = 2.4 - 1.5 * u;
                let y = 0.35 + 0.9 * ((k as f32 * 0.37 + t * 0.12).fract());
                let p = add(chest, [r * a.cos(), y, r * a.sin()]);
                props::speck(m, p, 0.045, [1.0, 0.62, 0.20]);
            }
        }
        m.mat = MAT_MATT;
    }
}

/// Room for a small thing at (x, z): dry, clear, near enough level with `c`.
fn room(here: &Here, x: f64, z: f64, c: Place, rise: f64) -> Option<Place> {
    let h = here.ground(x, z)?;
    let p = [x, h, z];
    let wet = here.water().is_some_and(|w| h < w + 0.2);
    (!wet && (h - c[1]).abs() < rise && !here.blocked(p)).then_some(p)
}

/// Three places round a chest, well apart; `None` until the ground is known.
fn stand_candles(here: &Here, c: Place) -> Option<Vec<Candle>> {
    here.ground(c[0], c[2])?;
    let turn = chance(c[0] as i32, c[2] as i32, 5) * TAU;
    let mut out: Vec<Candle> = Vec::new();
    for third in 0..3 {
        let mut spots = [0.0, 0.35, -0.35, 0.7, -0.7].into_iter().flat_map(|off| {
            [12.0, 9.5, 14.0, 7.0].map(|r| (turn + (third as f64) * TAU / 3.0 + off, r))
        });
        let found = spots.find_map(|(a, r)| {
            let (s, k) = a.sin_cos();
            room(here, c[0] + r * s, c[2] + r * k, c, 5.0)
        });
        out.extend(found.map(|at| Candle { at, left: 0.0 }));
    }
    Some(out)
}

/// A spark on the loose.
pub struct Spark {
    pub at: Place,
    heading: f64,
    /// Seconds of the run or rest it is in, and which.
    left: f64,
    running: bool,
    woken: bool,
    dashes: u32,
    pub age: f64,
    turn: f64,
    behind: VecDeque<Place>,
    /// Of the chest it keeps, and where that is; strays keep none.
    pub of: Option<(usize, Place)>,
}

/// How a frame of it ended.
#[derive(PartialEq)]
pub enum Ran {
    On,
    Caught,
    Gone,
}

/// How long a stray is chased before it goes up to join the stars.
const TIRES: f64 = 50.0;

impl Spark {
    pub fn new(at: Place, of: Option<(usize, Place)>) -> Spark {
        Spark {
            at,
            heading: 0.0,
            // (One that leaves its lock is off at once.)
            left: if of.is_some() { 2.3 } else { 0.0 },
            running: of.is_some(),
            woken: of.is_some(),
            dashes: 0,
            age: 0.0,
            turn: 0.0,
            behind: VecDeque::new(),
            of,
        }
    }

    /// Somewhere ahead of them for a stray to be, if there is room.
    pub fn stray(here: &Here, seed: u32) -> Option<Spark> {
        let you = here.at();
        (0..10).find_map(|k| {
            let c = |s: u32| chance(seed as i32, k, s);
            let a = here.looking() + 2.0 * (c(1) - 0.5);
            let r = 32.0 + 16.0 * c(2);
            let (x, z) = (you[0] + r * a.sin(), you[2] + r * a.cos());
            let p = room(here, x, z, you, 12.0)?;
            (!here.ways().clears(x, z, 3.0)).then(|| Spark::new(p, None))
        })
    }

    pub fn step(&mut self, here: &mut Here) -> Ran {
        let dt = here.dt;
        self.age += dt;
        let riding = here.way() == Way::Horse;
        let away = here.away(self.at);
        let catch = if riding { 2.9 } else { 2.0 };
        let ready = self.of.is_none() || self.age > 1.2;
        if ready
            && away < catch
            && (here.at()[1] - self.at[1]).abs() < 3.0
            && here.way() != Way::Glide
        {
            return Ran::Caught;
        }
        if self.of.is_none() {
            let long = if self.woken { TIRES } else { 110.0 };
            if away > 130.0 || self.age > long {
                return Ran::Gone;
            }
        }
        self.behind.push_front(self.at);
        self.behind.truncate(9);
        self.left -= dt;
        if !self.running {
            if away < if riding { 19.0 } else { 13.0 } && self.left <= 0.0 {
                if !self.woken {
                    (self.woken, self.age) = (true, 0.0);
                }
                (self.running, self.left, self.turn) = (true, 2.3, 0.0);
                here.sound("dart");
            }
            return Ran::On;
        }
        if self.left <= 0.0 {
            // Out of breath, for longer each time: this is when to catch it.
            self.dashes += 1;
            let rest = (0.35 + 0.3 * f64::from(self.dashes)).min(1.4);
            (self.running, self.left) = (false, rest * if riding { 0.7 } else { 1.0 });
            return Ran::On;
        }
        self.turn -= dt;
        if self.turn <= 0.0 {
            self.turn = 0.22;
            self.heading = self.way_out(here);
        }
        let pace = if riding {
            here.stat(Stat::Rough) * 0.78
        } else {
            here.stat(Stat::Run) * 0.86
        };
        // (Fresh, it is the quicker.)
        let pace = pace * if self.dashes == 0 { 1.2 } else { 1.0 };
        let (s, c) = self.heading.sin_cos();
        let (x, z) = (self.at[0] + s * pace * dt, self.at[2] + c * pace * dt);
        if let Some(p) = room(here, x, z, self.at, 3.0) {
            self.at = p;
        } else {
            self.turn = 0.0;
        }
        Ran::On
    }

    /// Away from them, round what is in the way, and never the same twice.
    fn way_out(&self, here: &Here) -> f64 {
        let you = here.at();
        let from = (self.at[0] - you[0]).atan2(self.at[2] - you[2]);
        let whim = chance((here.clock() * 7.0) as i32, 3, 9) - 0.5;
        let worth = |a: f64| {
            let (s, c) = a.sin_cos();
            let clear = [2.0, 5.0, 9.0]
                .iter()
                .filter(|r| {
                    room(here, self.at[0] + *r * s, self.at[2] + *r * c, self.at, 6.0).is_some()
                })
                .count() as f64;
            // (One that keeps a chest does not go far from it.)
            let home = self.of.map_or(0.0, |(_, home)| {
                let next = [self.at[0] + 6.0 * s, 0.0, self.at[2] + 6.0 * c];
                (far(next, home) - 20.0).max(0.0) * 0.35
            });
            1.3 * (a - from - 1.6 * whim).cos() + 0.5 * (a - self.heading).cos() + 0.9 * clear
                - home
        };
        (0..16)
            .map(|k| k as f64 * TAU / 16.0)
            .max_by(|a, b| worth(*a).total_cmp(&worth(*b)))
            .unwrap_or(from)
    }

    pub fn draw(&self, m: &mut Mesh, t: f32, stand: &dyn Fn(Place) -> V3) {
        // It skips as it runs, and pants where it stops.
        let hop = |back: f32| {
            let t = t - back;
            if self.running {
                0.55 + 0.75 * (t * 7.5).sin().abs()
            } else {
                0.75 + 0.07 * (t * 5.0).sin()
            }
        };
        m.mat = MAT_LAMP;
        for (k, q) in self.behind.iter().enumerate().skip(1) {
            let u = 1.0 - k as f32 / 9.0;
            let p = add(stand(*q), [0.0, hop(k as f32 * 0.03), 0.0]);
            props::speck(m, p, 0.13 * u, scale([1.0, 0.42, 0.08], u));
        }
        let p = add(stand(self.at), [0.0, hop(0.0), 0.0]);
        props::wisp(
            m,
            p,
            1.0,
            t * if self.running { 2.5 } else { 1.0 },
            props::EMBER,
        );
    }
}
