//! What the game sets in the land: beacons, wisps, rings of light, and the
//! paper lanterns let go when a land is lit.

use super::super::mesh::{Mesh, MAT_GLOSS, MAT_LAMP, MAT_MATT};
use super::math::*;
use super::sparks;
use std::f32::consts::TAU;

const STONE: V3 = [0.30, 0.285, 0.26];
const DARK: V3 = [0.16, 0.15, 0.14];
const BRASS: V3 = [0.46, 0.27, 0.07];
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
}

/// What is in the bowl of a beacon at `p`: `lit` from 0 (cold) to 1
/// (burning).
pub fn bowl(m: &mut Mesh, p: V3, lit: f32, t: f32) {
    // The coals: black, or alight.
    m.mat = if lit > 0.01 { MAT_LAMP } else { MAT_MATT };
    let k = lit * (0.8 + 0.2 * (t * 2.3).sin());
    let coals = lerp([0.03, 0.028, 0.026], [0.75, 0.13, 0.02], k);
    m.disc(up(p, 2.92), 0.86, [0.0, 1.0, 0.0], 12, coals);
    m.mat = MAT_MATT;
    if lit > 0.01 {
        flame(m, up(p, BOWL - 0.15), 0.85 * lit, t);
    } else {
        // A cold ember that waits.
        m.mat = MAT_LAMP;
        let k = 0.5 + 0.3 * (t * 1.7).sin();
        m.ellipsoid_in(up(p, 3.05), UPRIGHT, [0.16; 3], 5, 7, scale(COLD, k));
        sparks::halo(m, up(p, 3.15), 1.5, scale(COLD, 0.45 * k), 0.0);
        m.mat = MAT_MATT;
    }
}

/// A fire `size` across standing on `p`, with the light about it and the
/// sparks that fly up from it.
pub fn flame(m: &mut Mesh, p: V3, size: f32, t: f32) {
    let s = size;
    let seed = (p[0] * 0.37 + p[2] * 0.73).rem_euclid(9.0);
    let flicker = 0.92 + 0.08 * (t * 8.3 + seed).sin() * (t * 5.1).sin();
    let c = scale(sparks::FIRE, 0.95);
    // (From across the land, a warm star.)
    let least = if s > 0.5 { 0.0075 } else { 0.0 };
    let mid = up(p, 1.1 * s);
    sparks::halo(
        m,
        mid,
        6.5 * s,
        scale([1.0, 0.34, 0.06], 0.4 * flicker),
        least,
    );
    for (x, z, r, h, k) in [
        (-0.42, 0.2, 0.62, 1.9, 1.0),
        (0.44, 0.12, 0.60, 2.1, 2.0),
        (0.0, -0.06, 0.92, 3.1, 3.0),
    ] {
        let at = add(p, [x * s, -0.05 * s, z * s]);
        sparks::fire(m, at, r * s, h * s * flicker, c, seed + k * 2.7);
    }
    let n = if s > 0.5 { 26 } else { 9 };
    sparks::embers(m, p, s, n, t);
}

/// A speck of light.
pub fn speck(m: &mut Mesh, p: V3, r: f32, c: V3) {
    sparks::spark(m, p, r, scale(c, 1.3), [0.0; 3]);
}

/// A light that shows from far off where a beacon still waits.
pub fn shaft(m: &mut Mesh, p: V3, t: f32, strength: f32) {
    let c = scale(COLD, strength * (0.5 + 0.12 * (t * 2.0).sin()));
    let mid = up(p, 80.0);
    sparks::spark(m, mid, 1.1, scale(c, 0.35), [0.0, 74.0, 0.0]);
    sparks::spark(m, up(p, 52.0), 0.16, c, [0.0, 46.0, 0.0]);
    sparks::halo(m, up(p, BOWL), 1.8, scale(c, 0.6), 0.006);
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
    sparks::halo(m, p, 1.3, scale(c, 0.35), 0.003);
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
