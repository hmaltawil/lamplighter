//! The horse: how it looks, and what is known of it from one moment to the
//! next. How it is ridden is `game/ride.rs`; how it moves, bone by bone,
//! `gfx/roam/horse.rs`.

use crate::gfx::roam::colour;
use crate::gfx::roam::horse::{self as body, Moves};
use crate::gfx::roam::math::V3;

/// A coat's colours: its body, its points (legs, muzzle), the paler hair of
/// its belly and dapples, the blaze down its face, and its mane.
#[derive(Debug, Clone, Copy)]
pub struct Coat {
    /// (For whoever sells or gives them.)
    #[allow(dead_code)]
    pub name: &'static str,
    pub body: [u8; 3],
    pub points: [u8; 3],
    pub pale: [u8; 3],
    pub blaze: [u8; 3],
    pub mane: [u8; 3],
}

const WHITE: [u8; 3] = [236, 228, 214];

pub const COATS: &[Coat] = &[
    Coat {
        name: "Bay",
        body: [122, 63, 30],
        points: [24, 18, 15],
        pale: [142, 80, 42],
        blaze: WHITE,
        mane: [22, 17, 15],
    },
    Coat {
        name: "Chestnut",
        body: [146, 72, 32],
        points: [122, 58, 27],
        pale: [170, 95, 50],
        blaze: WHITE,
        mane: [178, 104, 54],
    },
    Coat {
        name: "Dapple grey",
        body: [108, 111, 118],
        points: [52, 53, 58],
        pale: [172, 174, 178],
        blaze: [214, 212, 208],
        mane: [206, 203, 198],
    },
    Coat {
        name: "Black",
        body: [38, 34, 35],
        points: [20, 18, 19],
        pale: [48, 43, 44],
        blaze: WHITE,
        mane: [18, 16, 18],
    },
    Coat {
        name: "Palomino",
        body: [190, 140, 74],
        points: [206, 168, 112],
        pale: [212, 172, 112],
        blaze: WHITE,
        mane: [234, 220, 192],
    },
    Coat {
        name: "White",
        body: [208, 203, 196],
        points: [168, 160, 154],
        pale: [226, 222, 216],
        blaze: [232, 228, 222],
        mane: [232, 228, 220],
    },
];

/// What is only for show: which coat, and the colours of its saddle cloth,
/// the cloth's edge, and the leather.
#[derive(Debug, Clone, Copy)]
pub struct HorseLook {
    pub coat: usize,
    pub cloth: [u8; 3],
    pub trim: [u8; 3],
    pub tack: [u8; 3],
}

impl Default for HorseLook {
    fn default() -> Self {
        HorseLook {
            coat: 0,
            cloth: [24, 66, 72],
            trim: [214, 140, 48],
            tack: [104, 57, 29],
        }
    }
}

impl HorseLook {
    /// The twelve colours it is painted with (`tools/figures/horse.py` has
    /// the same slots).
    pub fn slots(&self) -> [V3; 12] {
        let c = &COATS[self.coat % COATS.len()];
        [
            colour(c.body),
            colour(c.points),
            colour(c.pale),
            colour(c.blaze),
            colour(self.cloth),
            colour(self.trim),
            colour(self.tack),
            colour([178, 134, 72]),
            colour(c.mane),
            colour([62, 52, 44]),
            [0.0; 3],
            [0.0; 3],
        ]
    }
}

/// Where someone sits: the horse and what it is doing. Places and headings
/// are the game's (east, up, north).
#[derive(Clone, Default)]
pub struct Steed {
    pub at: [f64; 3],
    pub heading: f64,
    pub speed: f64,
    pub turning: f64,
    /// Upwards (m/s), and whether its feet are on the ground.
    pub rise: f64,
    pub grounded: bool,
    pub aloft: f64,
    pub stride: f64,
    /// The breath it has left to gallop with, 0 to 1, and whether it has
    /// run itself out and must get some back first.
    pub wind: f64,
    pub blown: bool,
    /// Galloping over water, on top of it.
    pub splashes: bool,
    /// Whistled for, and for how long it has made no way.
    pub called: bool,
    pub stuck: f64,
    /// Seconds it has been left to itself.
    pub left: f64,
    /// Seconds more of a fright, and where from.
    pub fright: f64,
    pub from: [f64; 2],
    /// The last dry ground it stood on.
    pub dry: [f64; 3],
    /// Seconds to its next snort.
    pub snort: f64,
    /// Left to itself: what it is about and for how long yet, where it was
    /// left, and whether it keeps near whoever whistled for it.
    pub does: Does,
    pub until: f64,
    pub post: [f64; 3],
    pub with_you: bool,
    /// Whether it is on its way after them.
    pub follow: bool,
    /// How far it trusts the lamplighter, 0 to 4: a steadier horse, with
    /// more to give.
    pub trust: u8,
    /// Whether they have been away long enough to be greeted.
    pub missed: bool,
    /// Seconds more of standing up on its hind legs, and how hard it is
    /// being pulled up, 0 to 1.
    pub rearing: f64,
    pub reined: f32,
    pub dice: u32,
    // Eased for its pose.
    pub air: f32,
    pub climb: f32,
    pub crouch: f32,
    pub pitch: f32,
    pub lean: f32,
    pub graze: f32,
    pub alarm: f32,
    pub gaze: f32,
    pub dip: f32,
    pub shake: f32,
    pub paw: f32,
    pub rest: f32,
    pub rear: f32,
    pub brace: f32,
}

/// What a horse does with nobody on it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Does {
    #[default]
    Stand,
    Graze,
    /// A few steps to somewhere better.
    Amble([f64; 2]),
    /// Something over there (radians, right positive).
    Look(f32),
    Shake,
    Paw,
    Rest,
}

impl Steed {
    /// The share of frights it lets go by.
    pub fn bold(&self) -> f64 {
        [0.0, 0.2, 0.5, 0.75, 1.0][usize::from(self.trust.min(4))]
    }

    /// How much longer its breath lasts, and how much faster it gallops.
    pub fn gives(&self) -> (f64, f64) {
        let k = f64::from(self.trust.min(4));
        (1.0 + 0.12 * k, if k > 3.0 { 1.07 } else { 1.0 })
    }

    /// Whether it keeps near when they get down.
    pub fn stays(&self) -> bool {
        self.trust > 0
    }

    /// A share from 0 to 1, another each time.
    pub fn roll(&mut self) -> f64 {
        self.dice = self
            .dice
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        f64::from(self.dice >> 8) / f64::from(1u32 << 24)
    }

    pub fn new(at: [f64; 3], heading: f64) -> Steed {
        Steed {
            at,
            heading,
            dry: at,
            post: at,
            dice: (at[0] * 31.0 + at[2] * 17.0) as i64 as u32,
            grounded: true,
            wind: 1.0,
            snort: 6.0,
            ..Default::default()
        }
    }

    pub fn moves(&self, time: f32) -> Moves {
        Moves {
            // (It steps round when it turns on the spot.)
            speed: self.speed.abs().max(0.5 * self.turning.abs()) as f32,
            stride: self.stride.rem_euclid(1.0) as f32,
            turning: self.turning as f32,
            air: self.air,
            climb: self.climb,
            crouch: self.crouch,
            graze: self.graze,
            alarm: self.alarm,
            gaze: self.gaze,
            dip: self.dip,
            shake: self.shake,
            paw: self.paw,
            rest: self.rest,
            rear: self.rear,
            brace: self.brace,
            time,
        }
    }

    /// Its stride goes on by `dt`: the feet that come down in it.
    pub fn tread(&mut self, dt: f64) -> usize {
        if !self.grounded {
            return 0;
        }
        let v = self.moves(0.0).speed;
        let was = self.stride;
        let back = if self.speed < -0.05 { -1.0 } else { 1.0 };
        self.stride += back * f64::from(v) * dt / f64::from(body::stride(v));
        if v < 0.4 || back < 0.0 {
            return 0;
        }
        let part = |s: f64| s.rem_euclid(1.0) as f32;
        body::footfalls(v, part(was), part(self.stride)).count()
    }
}
