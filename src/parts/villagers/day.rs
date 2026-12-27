//! A village as its people know it, about its street: where there is
//! something to do, and the way there. (What stands where is laid out in
//! `gfx/roam/ways.rs`, `village`.)

use crate::gfx::roam::character::Doing;
use crate::gfx::roam::people::Held;
use crate::gfx::roam::survey::Place;
use crate::gfx::roam::ways::Village;
use std::f64::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum What {
    #[default]
    Look,
    Home,
    Sweep,
    Water,
    Fetch,
    Sit,
    Read,
    Trade,
    Chat,
}

impl What {
    /// What is in their hands at it.
    pub fn with(self, _: usize) -> Held {
        match self {
            What::Sweep => Held::Broom,
            _ => Held::Nothing,
        }
    }

    /// What they come away from it with.
    pub fn carries(self, land: usize) -> Held {
        match self {
            What::Water => Held::Pail,
            // Apples, pears, turnips, oranges, plums and rye loaves.
            _ => Held::Basket(
                [
                    [0.42, 0.05, 0.03],
                    [0.36, 0.36, 0.06],
                    [0.50, 0.34, 0.36],
                    [0.72, 0.24, 0.02],
                    [0.20, 0.05, 0.16],
                    [0.28, 0.14, 0.05],
                ][land % 6],
            ),
        }
    }

    pub fn doing(self, clock: f64, n: usize) -> Doing {
        match self {
            What::Water => Doing::Haul,
            // Turn and turn about.
            What::Chat if ((clock / 5.0) as usize + n).is_multiple_of(2) => Doing::Talk,
            What::Chat | What::Read | What::Look => Doing::Listen,
            _ => Doing::Nothing,
        }
    }
}

/// Something to do: what, where (along the street and right of it), which
/// way to face there and how long for (s).
#[derive(Clone, Copy, Default)]
pub struct Errand {
    pub what: What,
    pub at: [f64; 2],
    pub heading: f64,
    pub takes: f64,
}

pub struct Town {
    pub k: usize,
    pub heading: f64,
    pub high: f64,
    middle: [f64; 2],
    /// Before each door, and the way to face it.
    doors: Vec<([f64; 2], f64)>,
}

/// Where two stop to talk: clear of the lamps, the well, the garden fences
/// and those who
/// always stand about the square.
const CORNERS: [[f64; 2]; 4] = [[3.0, 4.4], [-21.0, -3.3], [22.5, -3.3], [-24.0, 3.3]];

impl Town {
    pub fn new(k: usize, v: &Village) -> Town {
        let mut town = Town {
            k,
            heading: v.heading,
            high: v.at[1],
            middle: [v.at[0], v.at[2]],
            doors: Vec::new(),
        };
        town.doors = (v.doors.iter())
            .map(|d| (town.local([d.at[0], d.at[2]]), d.heading))
            .collect();
        town
    }

    /// Along the street and right of it, and back again.
    pub fn local(&self, p: [f64; 2]) -> [f64; 2] {
        let (dx, dz) = (p[0] - self.middle[0], p[1] - self.middle[1]);
        let (s, c) = self.heading.sin_cos();
        [dx * s + dz * c, dx * c - dz * s]
    }
    pub fn world(&self, [a, b]: [f64; 2]) -> [f64; 2] {
        let (s, c) = self.heading.sin_cos();
        [
            self.middle[0] + a * s + b * c,
            self.middle[1] + a * c - b * s,
        ]
    }
    pub fn place(&self, p: [f64; 2]) -> Place {
        let [x, z] = self.world(p);
        [x, self.high, z]
    }

    /// In through their own door.
    pub fn home(&self, n: usize) -> Errand {
        let Some(&(at, heading)) = self.doors.get(n % self.doors.len().max(1)) else {
            return Errand::default();
        };
        let a = heading - self.heading;
        Errand {
            what: What::Home,
            at: [at[0] + 1.75 * a.cos(), at[1] + 1.75 * a.sin()],
            heading,
            takes: 9.0,
        }
    }

    /// The next thing for number `n` to do, where nobody is yet (`taken`).
    pub fn errand(
        &self,
        n: usize,
        old: bool,
        taken: &[[f64; 2]],
        mut chance: impl FnMut() -> f64,
    ) -> Errand {
        let h = self.heading;
        let door = self.doors.get(n % self.doors.len().max(1));
        // Facing out from the street on its right, and on its left.
        let (right, left) = (h + FRAC_PI_2, h - FRAC_PI_2);
        let meets = |what: What, at: [f64; 2]| {
            (taken.iter()).any(|t| (t[0] - at[0]).hypot(t[1] - at[1]) < 0.7) && what != What::Chat
        };
        // Someone alone at a corner wants company more than anything.
        for c in CORNERS {
            let side = |s: f64| [c[0] + 0.62 * s, c[1]];
            let there = |s: f64| (taken.iter()).any(|t| *t == side(s));
            for s in [-1.0, 1.0] {
                if there(s) && !there(-s) {
                    return Errand {
                        what: What::Chat,
                        at: side(-s),
                        heading: if s > 0.0 { h } else { h + PI },
                        takes: 26.0 + 16.0 * chance(),
                    };
                }
            }
        }
        for _ in 0..12 {
            let (pick, more, again) = (chance(), chance(), chance());
            let (what, at, heading, takes) = if old && pick < 0.34 {
                let side = if more < 0.5 { -0.46 } else { 0.46 };
                (What::Sit, [5.0 + side, 11.16], left, 50.0 + 40.0 * again)
            } else if pick < 0.42 && !old {
                (What::Water, [0.6, 8.75], right, 11.0)
            } else if pick < 0.54 {
                let Some(&(at, heading)) = door else { continue };
                // (Out in front of it, looking along the wall.)
                let a = heading - h;
                let at = [at[0] - 0.7 * a.cos(), at[1] - 0.7 * a.sin()];
                let along = if more < 0.5 { 0.9 } else { -0.9 };
                (What::Sweep, at, heading + along, 26.0 + 14.0 * again)
            } else if pick < 0.62 {
                (What::Read, [12.5, -7.0], left + 0.45, 12.0)
            } else if pick < 0.70 {
                let at = [-5.6 - 1.2 * more.round(), -5.9];
                (What::Trade, at, left, 14.0 + 8.0 * again)
            } else if pick < 0.78 && !old {
                (What::Fetch, [-12.2, -6.3], left, 4.0)
            } else if pick < 0.90 {
                let c = CORNERS[(more * 3.99) as usize];
                let s = if again < 0.5 { -1.0 } else { 1.0 };
                let faces = if s > 0.0 { h + PI } else { h };
                (What::Chat, [c[0] + 0.62 * s, c[1]], faces, 40.0)
            } else {
                // To the end of the street, to see how the night does.
                let end = if more < 0.5 { -1.0 } else { 1.0 };
                let out = if end > 0.0 { h } else { h + PI };
                (What::Look, [end * (38.0 + 8.0 * again), 2.6], out, 12.0)
            };
            if !meets(what, at) {
                return Errand {
                    what,
                    at,
                    heading,
                    takes,
                };
            }
        }
        self.home(n)
    }
}

/// The way from `a` to `b`: out to the street, along the right-hand side of
/// it, and off it again.
pub fn way(a: [f64; 2], b: [f64; 2]) -> Vec<[f64; 2]> {
    let along = b[0] - a[0];
    let same = a[1] * b[1] > 0.0;
    if along.abs() < 4.5 && (same || along.abs() < 1.5) {
        return vec![b];
    }
    let on = along.signum();
    let side = 1.9 * on;
    // (Straight out from a door, then slanting on to the street.)
    let mut way = Vec::new();
    let straight = |p: [f64; 2]| (p[1].abs() > 7.6).then_some([p[0], 7.0 * p[1].signum()]);
    way.extend(straight(a));
    way.push([a[0] + 1.8 * on, side]);
    way.push([b[0] - 1.8 * on, side]);
    way.extend(straight(b));
    way.push(b);
    way
}
