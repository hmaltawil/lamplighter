//! What the game sets in the land: beacons, wisps, rings of light, and the
//! paper lanterns let go when a land is lit.

use super::super::mesh::{Mesh, MAT_GLOSS, MAT_LAMP, MAT_MATT};
use super::math::*;
use std::f32::consts::{PI, TAU};

const STONE: V3 = [0.30, 0.285, 0.26];
const DARK: V3 = [0.16, 0.15, 0.14];
const BRASS: V3 = [0.46, 0.27, 0.07];
const FIRE: V3 = [1.0, 0.36, 0.05];
const HEART: V3 = [1.0, 0.75, 0.30];
const COLD: V3 = [0.10, 0.42, 0.62];
const UPRIGHT: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn up(p: V3, y: f32) -> V3 {
    [p[0], p[1] + y, p[2]]
}

/// How high a beacon's flame starts over its foot.
pub const BOWL: f32 = 3.1;

thread_local! {
    /// The stone of a beacon, on its steps and afloat, made once.
    pub static BEACONS: [std::sync::Arc<Mesh>; 2] = [false, true].map(|afloat| {
        let mut m = Mesh::default();
        beacon(&mut m, [0.0; 3], afloat);
        std::sync::Arc::new(m)
    });
}

/// A stone beacon standing at `p`, but for what is in its bowl. Afloat, it
/// stands on a raft instead of steps.
pub fn beacon(m: &mut Mesh, p: V3, afloat: bool) {
    m.mat = MAT_MATT;
    if afloat {
        let wood = [0.23, 0.13, 0.06];
        for k in -4..=4 {
            let z = k as f32 * 0.52;
            let half = (2.6f32 * 2.6 - z * z).max(0.4).sqrt();
            m.tube(
                add(p, [-half, 0.12, z]),
                add(p, [half, 0.12, z]),
                0.26,
                0.26,
                7,
                scale(wood, 0.85 + 0.1 * (k & 1) as f32),
            );
        }
    } else {
        // Well into the ground, whichever way it slopes.
        for (r, top, c) in [(2.3, 0.22, 0.85), (1.75, 0.46, 0.95), (1.2, 0.7, 1.05)] {
            let c = scale(STONE, c);
            m.tube(up(p, -2.5), up(p, top), r, r * 0.985, 14, c);
            m.disc(up(p, top), r * 0.985, [0.0, 1.0, 0.0], 14, scale(c, 1.12));
        }
    }
    let foot = if afloat { 0.3 } else { 0.7 };
    m.tube(up(p, foot), up(p, foot + 0.22), 0.72, 0.6, 10, DARK);
    m.tube(up(p, foot + 0.22), up(p, 2.35), 0.42, 0.34, 10, STONE);
    for y in [1.2, 1.75] {
        m.torus(
            up(p, y),
            [0.0, 1.0, 0.0],
            0.38,
            0.045,
            14,
            6,
            scale(STONE, 1.2),
        );
    }
    m.tube(up(p, 2.35), up(p, 2.6), 0.34, 0.6, 12, scale(STONE, 1.1));
    m.mat = MAT_GLOSS;
    m.tube(up(p, 2.6), up(p, 3.05), 0.55, 1.02, 14, BRASS);
    m.torus(
        up(p, 3.05),
        [0.0, 1.0, 0.0],
        1.02,
        0.055,
        18,
        6,
        scale(BRASS, 1.3),
    );
    for k in 0..6 {
        let a = (k as f32 + 0.5) / 6.0 * TAU;
        let d = [a.cos(), 0.0, a.sin()];
        let from = add(up(p, 3.0), d);
        let mid = add(up(p, 3.4), scale(d, 1.16));
        m.tube(from, mid, 0.045, 0.035, 5, BRASS);
        m.tube(
            mid,
            add(up(p, 3.85), scale(d, 1.02)),
            0.035,
            0.005,
            5,
            BRASS,
        );
    }
    m.mat = MAT_MATT;
    m.disc(up(p, 2.92), 0.86, [0.0, 1.0, 0.0], 12, [0.03, 0.028, 0.026]);
}

/// What is in the bowl of a beacon at `p`: `lit` from 0 (cold) to 1
/// (burning).
pub fn bowl(m: &mut Mesh, p: V3, lit: f32, t: f32) {
    if lit > 0.01 {
        flame(m, up(p, BOWL - 0.15), 0.85 * lit, t);
    } else {
        // A cold ember that waits.
        m.mat = MAT_LAMP;
        let k = 0.5 + 0.3 * (t * 1.7).sin();
        m.ellipsoid_in(up(p, 3.05), UPRIGHT, [0.16; 3], 5, 7, scale(COLD, k));
        m.mat = MAT_MATT;
    }
}

/// Tongues of fire `size` across, licking up from `p`.
pub fn flame(m: &mut Mesh, p: V3, size: f32, t: f32) {
    m.mat = MAT_LAMP;
    let tongue = |m: &mut Mesh, at: V3, r: f32, h: f32, seed: f32, c0: V3, c1: V3| {
        const N: usize = 7;
        const K: usize = 6;
        let ring = |k: usize, i: usize| {
            let v = k as f32 / K as f32;
            let a = i as f32 / N as f32 * TAU;
            // Fat low down, drawn out to a point that wanders.
            let w = r * (PI * (v * 0.86 + 0.14).powf(0.62)).sin().max(0.0);
            let s = v * v * r * 0.9;
            [
                at[0] + w * a.cos() + s * (t * 7.3 + seed + v * 3.0).sin(),
                at[1] + h * v * (0.88 + 0.16 * (t * 9.1 + seed * 2.0).sin()),
                at[2] + w * a.sin() + s * (t * 6.1 + seed * 1.7 + v * 3.4).cos(),
            ]
        };
        for k in 0..K {
            let c = |k: usize| lerp(c0, c1, k as f32 / K as f32);
            for i in 0..N {
                let q = [
                    ring(k, i),
                    ring(k, i + 1),
                    ring(k + 1, i + 1),
                    ring(k + 1, i),
                ];
                let n = norm(cross(sub(q[3], q[0]), sub(q[1], q[0])));
                for (j, l) in [(0, k), (1, k), (2, k + 1), (0, k), (2, k + 1), (3, k + 1)] {
                    m.push(q[j], n, c(l));
                }
            }
        }
    };
    let s = size;
    tongue(m, p, 0.62 * s, 2.3 * s, 0.0, HEART, scale(FIRE, 0.8));
    for k in 0..5 {
        let a = k as f32 * TAU / 5.0 + 0.3 * (t * 1.1).sin();
        let at = add(p, [a.cos() * 0.5 * s, 0.0, a.sin() * 0.5 * s]);
        let h = 1.35 + 0.35 * (t * 3.1 + k as f32 * 2.1).sin();
        tongue(
            m,
            at,
            0.34 * s,
            h * s,
            k as f32 * 1.9,
            FIRE,
            scale(FIRE, 0.45),
        );
    }
    // Sparks that fly up from it.
    for k in 0..14 {
        let f = (t * (0.34 + 0.02 * (k % 5) as f32) + k as f32 * 0.071 * 7.0).fract();
        let a = k as f32 * 2.4 + t * 0.7;
        let r = (0.25 + 1.3 * f) * s;
        let at = add(p, [a.cos() * r, (0.6 + 6.5 * f) * s, a.sin() * r]);
        let w = 0.045 * (1.0 - f) * s.max(0.4);
        speck(m, at, w, FIRE);
    }
    m.mat = MAT_MATT;
}

/// An eight-sided speck.
pub fn speck(m: &mut Mesh, p: V3, r: f32, c: V3) {
    let v = [[r, 0.0, 0.0], [0.0, 0.0, r], [-r, 0.0, 0.0], [0.0, 0.0, -r]];
    for k in 0..4 {
        let (a, b) = (add(p, v[k]), add(p, v[(k + 1) % 4]));
        m.tri(a, up(p, r * 1.3), b, c);
        m.tri(b, up(p, -r * 1.3), a, c);
    }
}

/// A light that shows from far off where a beacon still waits.
pub fn shaft(m: &mut Mesh, p: V3, t: f32, strength: f32) {
    m.mat = MAT_LAMP;
    let c = scale(COLD, strength * (0.5 + 0.12 * (t * 2.0).sin()));
    m.tube(up(p, 6.0), up(p, 190.0), 0.16, 0.05, 5, c);
    m.mat = MAT_MATT;
}

/// A wisp, drifting where it hangs: where it is now.
pub fn wisp_at(p: V3, seed: f32, t: f32) -> V3 {
    add(
        p,
        [
            0.35 * (t * 0.9 + seed).sin(),
            0.22 * (t * 1.6 + seed * 2.3).sin(),
            0.35 * (t * 0.8 + seed * 1.4).cos(),
        ],
    )
}

pub fn wisp(m: &mut Mesh, p: V3, seed: f32, t: f32, c: V3) {
    m.mat = MAT_LAMP;
    let r = 0.17 + 0.02 * (t * 5.0 + seed).sin();
    m.ellipsoid_in(p, UPRIGHT, [r; 3], 5, 8, c);
    for k in 0..4 {
        let a = t * 2.6 + seed + k as f32 * TAU / 4.0;
        let at = add(
            p,
            [
                a.cos() * 0.38,
                0.2 * (a * 1.3 + k as f32).sin(),
                a.sin() * 0.38,
            ],
        );
        speck(m, at, 0.045, scale(c, 0.8));
    }
    m.mat = MAT_MATT;
}

pub const WISP: V3 = [0.95, 0.66, 0.22];
pub const EMBER: V3 = [1.0, 0.40, 0.08];

/// How wide the rings in the sky are (radius, m).
pub const RING: f32 = 5.5;

/// A ring of light, facing along `heading` and `climb` (radians).
pub fn ring(m: &mut Mesh, p: V3, heading: f32, climb: f32, done: bool, t: f32) {
    let (s, c) = heading.sin_cos();
    let (cs, cc) = climb.sin_cos();
    let axis = [s * cc, cs, -c * cc];
    m.mat = MAT_LAMP;
    let col = if done { scale(EMBER, 0.55) } else { COLD };
    let r = RING * if done { 0.8 } else { 1.0 };
    m.torus(p, axis, r, if done { 0.05 } else { 0.12 }, 30, 5, col);
    if !done {
        let side = norm(cross(axis, [0.0, 1.0, 0.0]));
        let top = cross(side, axis);
        for k in 0..6 {
            let a = t * 0.8 + k as f32 * TAU / 6.0;
            let d = add(scale(side, a.cos()), scale(top, a.sin()));
            speck(m, add(p, scale(d, r * 0.93)), 0.17, WISP);
        }
    }
    m.mat = MAT_MATT;
}

/// A paper lantern let go into the sky.
pub fn sky_lantern(m: &mut Mesh, p: V3, turn: f32, c: V3) {
    m.mat = MAT_LAMP;
    let f = |a: f32| [(a + turn).cos(), 0.0, (a + turn).sin()];
    const N: usize = 6;
    for k in 0..N {
        let (a, b) = (
            f(k as f32 / N as f32 * TAU),
            f((k + 1) as f32 / N as f32 * TAU),
        );
        let q = [
            add(p, scale(a, 0.28)),
            add(p, scale(b, 0.28)),
            add(up(p, 0.75), scale(b, 0.42)),
            add(up(p, 0.75), scale(a, 0.42)),
        ];
        m.quad(q[0], q[3], q[2], q[1], c);
        m.tri(q[3], up(p, 1.0), q[2], scale(c, 0.6));
        m.tri(q[1], p, q[0], HEART);
    }
    m.mat = MAT_MATT;
}
