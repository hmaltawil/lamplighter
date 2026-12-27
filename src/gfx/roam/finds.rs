//! What there is to pick up and to open, as models: the materials of each
//! land, its treasures, and the chests. And a small picture of any of them
//! for the page.

use super::super::mesh::{Mesh, MAT_GLOSS, MAT_LAMP, MAT_MATT, VERTEX_STRIDE};
use super::math::*;
use super::props;
use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

const UPRIGHT: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const UP: V3 = [0.0, 1.0, 0.0];
const O: V3 = [0.0; 3];

const BRASS: V3 = [0.52, 0.31, 0.08];
const GOLD: V3 = [0.85, 0.52, 0.10];
const SILVER: V3 = [0.50, 0.53, 0.56];
const IRON: V3 = [0.10, 0.10, 0.11];
const WOOD: V3 = [0.24, 0.13, 0.06];
const PALE: V3 = [0.48, 0.32, 0.17];
const CREAM: V3 = [0.72, 0.64, 0.48];
const RED: V3 = [0.55, 0.06, 0.03];
const GREEN: V3 = [0.10, 0.22, 0.07];
const STRAW: V3 = [0.54, 0.34, 0.09];
const INK: V3 = [0.03, 0.035, 0.07];

/// How many materials and treasures a land has.
pub const MATERIALS: usize = 3;
pub const TREASURES: usize = 6;

/// One thing that can be shown.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Find {
    /// The land, and which of its materials.
    Material(usize, usize),
    /// The land, and which of its treasures.
    Treasure(usize, usize),
    /// A shut chest, and how grand.
    Chest(usize),
    /// One of [`THINGS`].
    Thing(usize),
    /// A turned patch of earth.
    Mound,
    /// One of those that keep a chest shut.
    Candle,
    /// The village's shelf, and whether its lantern burns.
    Shelf(bool),
}

/// What is made or given rather than found, by its id in the pack: only
/// ever seen in pictures.
pub const THINGS: [&str; 18] = [
    "oil",
    "flare",
    "gust",
    "needle",
    "cake",
    "pin",
    "whistle",
    "cord",
    "glasseye",
    "button",
    "hook",
    "clasp",
    "keep_vale",
    "keep_lake",
    "keep_pass",
    "keep_coast",
    "keep_sakura",
    "keep_winter",
];

impl Mesh {
    /// Turned on a lathe: rings of `outline` (radius, height) about an
    /// upright line through `c`.
    fn lathe(&mut self, c: V3, outline: &[(f32, f32)], sides: usize, col: V3) {
        let at = |k: usize, i: usize| {
            let a = i as f32 / sides as f32 * TAU;
            let (r, y) = outline[k];
            (add(c, [r * a.cos(), y, r * a.sin()]), [a.cos(), a.sin()])
        };
        for k in 0..outline.len() - 1 {
            let (dr, dy) = (
                outline[k + 1].0 - outline[k].0,
                outline[k + 1].1 - outline[k].1,
            );
            let n = |[x, z]: [f32; 2]| norm([x * dy, -dr, z * dy]);
            for i in 0..sides {
                let [a, b, c, d] = [at(k, i), at(k, i + 1), at(k + 1, i + 1), at(k + 1, i)];
                for (p, d) in [a, b, c, a, c, d] {
                    self.push(p, n(d), col);
                }
            }
        }
    }

    /// A thin sheet with two faces, its corners in order round it.
    fn sheet(&mut self, p: &[V3], col: V3) {
        let n = norm(cross(sub(p[1], p[0]), sub(p[2], p[0])));
        for side in [1.0, -1.0] {
            let n = scale(n, side);
            let q: Vec<V3> = p.iter().map(|q| add(*q, scale(n, 0.005))).collect();
            for k in 1..q.len() - 1 {
                for v in [q[0], q[k], q[k + 1]] {
                    self.push(v, n, col);
                }
            }
        }
    }

    fn ball(&mut self, c: V3, r: f32, col: V3) {
        self.ellipsoid_in(c, UPRIGHT, [r; 3], 6, 9, col);
    }

    fn egg(&mut self, c: V3, r: V3, col: V3) {
        self.ellipsoid_in(c, UPRIGHT, r, 7, 10, col);
    }

    /// A tube through every point.
    fn cord(&mut self, p: &[V3], r: f32, col: V3) {
        for w in p.windows(2) {
            self.tube(w[0], w[1], r, r, 5, col);
        }
    }

    /// A six-sided crystal growing from `a` to its point at `b`.
    fn shard(&mut self, a: V3, b: V3, r: f32, col: V3) {
        let along = sub(b, a);
        let w = norm(along);
        let u = norm(cross(
            w,
            if w[1].abs() < 0.9 {
                UP
            } else {
                [1.0, 0.0, 0.0]
            },
        ));
        let v = cross(w, u);
        let neck = add(a, scale(along, 0.72));
        let ring = |i: usize, r: f32| {
            let t = i as f32 / 6.0 * TAU;
            add(scale(u, r * t.cos()), scale(v, r * t.sin()))
        };
        for i in 0..6 {
            let c = scale(col, 0.75 + 0.5 * ((i * 5 % 6) as f32 / 5.0));
            let (p, q) = (add(a, ring(i, r * 0.8)), add(a, ring(i + 1, r * 0.8)));
            let (s, t) = (add(neck, ring(i, r)), add(neck, ring(i + 1, r)));
            self.quad(p, q, t, s, c);
            self.tri(s, t, b, scale(c, 1.15));
        }
    }

    /// `to` with `self` turned by `yaw`, scaled and set at `at`.
    pub fn set(&self, to: &mut Mesh, at: V3, yaw: f32, size: f32) {
        let (s, c) = yaw.sin_cos();
        let turn = |x: f32, z: f32| [x * c + z * s, z * c - x * s];
        to.v.reserve(self.v.len());
        for v in self.v.chunks_exact(VERTEX_STRIDE) {
            let p = turn(v[0], v[2]);
            let n = turn(v[3], v[5]);
            to.v.extend_from_slice(&[
                at[0] + size * p[0],
                at[1] + size * v[1],
                at[2] + size * p[1],
                n[0],
                v[4],
                n[1],
                v[6],
                v[7],
                v[8],
                v[9],
            ]);
        }
    }
}

fn round(k: usize, n: usize, r: f32, y: f32) -> V3 {
    let a = k as f32 / n as f32 * TAU;
    [r * a.cos(), y, r * a.sin()]
}

/// A flower: `n` petals round a heart, at the end of a stalk from the ground.
fn flower(m: &mut Mesh, at: V3, n: usize, r: f32, petal: V3, heart: V3) {
    m.tube([at[0] * 0.5, 0.0, at[2] * 0.5], at, 0.012, 0.01, 4, GREEN);
    for k in 0..n {
        let (d, e) = (round(k, n, r, 0.03), round(2 * k + 1, 2 * n, r * 0.62, 0.0));
        let e2 = round(2 * k + 2 * n - 1, 2 * n, r * 0.62, 0.0);
        m.sheet(&[at, add(at, e2), add(at, d), add(at, e)], petal);
    }
    m.ball(add(at, [0.0, 0.02, 0.0]), r * 0.22, heart);
}

/// A material as it lies in the land: its foot at nought, knee high at most.
fn material(land: usize, k: usize) -> Mesh {
    let mut m = Mesh {
        mat: MAT_MATT,
        ..Default::default()
    };
    match (land, k) {
        // Golden straw: a sheaf, tied.
        (0, 0) => {
            for i in 0..16 {
                let f = i as f32;
                let d = round(i * 7 % 16, 16, 0.08 + 0.06 * (f * 0.37).fract(), 0.0);
                let top = [d[0] * 2.3, 0.62 + 0.07 * (f * 1.7).sin(), d[2] * 2.3];
                let c = scale(STRAW, 0.8 + 0.4 * (f * 0.61).fract());
                m.tube([d[0] * 1.5, 0.0, d[2] * 1.5], scale(d, 0.6), 0.0, 0.0, 3, c);
                let waist = [d[0] * 0.6, 0.27, d[2] * 0.6];
                m.tube([d[0] * 1.4, 0.0, d[2] * 1.4], waist, 0.014, 0.014, 4, c);
                m.tube(waist, top, 0.014, 0.01, 4, c);
                m.ellipsoid_in(top, UPRIGHT, [0.026, 0.075, 0.026], 4, 5, scale(c, 1.15));
            }
            m.torus([0.0, 0.27, 0.0], UP, 0.085, 0.022, 10, 5, RED);
        }
        // Acorns on their twig.
        (0, 1) => {
            m.cord(
                &[[-0.24, 0.03, 0.05], [0.0, 0.07, 0.0], [0.24, 0.05, -0.07]],
                0.016,
                WOOD,
            );
            for (x, z, s) in [(-0.13, 0.08, 1.0), (0.05, -0.09, 1.1), (0.16, 0.07, 0.9)] {
                m.egg(
                    [x, 0.09, z],
                    [0.062 * s, 0.095 * s, 0.062 * s],
                    [0.40, 0.21, 0.05],
                );
                m.lathe(
                    [x, 0.12 * s, z],
                    &[(0.074, 0.0), (0.07, 0.04), (0.03, 0.075), (0.0, 0.08)],
                    9,
                    [0.17, 0.10, 0.045],
                );
            }
            for (a, b) in [
                ([-0.2, 0.05, -0.03], [-0.34, 0.14, -0.17]),
                ([0.2, 0.06, -0.05], [0.36, 0.13, 0.08]),
            ] {
                leaf(&mut m, a, b, 0.07, [0.34, 0.19, 0.04]);
            }
        }
        // An owl's feather, standing where it fell.
        (0, _) => feather(&mut m, 0.62, [0.50, 0.36, 0.21], [0.14, 0.085, 0.045]),
        // Lake reeds, cut and bundled.
        (1, 0) => {
            for i in 0..11 {
                let d = round(i, 11, 0.06 + 0.03 * (i % 3) as f32, 0.0);
                let top = [d[0] * 2.0, 0.55 + 0.03 * (i % 5) as f32, d[2] * 2.0];
                m.tube(d, top, 0.013, 0.009, 4, [0.20, 0.27, 0.09]);
                if i % 3 == 0 {
                    m.tube(
                        add(top, [0.0, -0.02, 0.0]),
                        add(top, [0.0, 0.14, 0.0]),
                        0.028,
                        0.026,
                        6,
                        [0.17, 0.08, 0.035],
                    );
                }
            }
            m.torus([0.0, 0.2, 0.0], UP, 0.105, 0.018, 10, 5, CREAM);
        }
        // Linden blossom: pale stars under a leaf.
        (1, 1) => {
            leaf(
                &mut m,
                [0.0, 0.05, 0.0],
                [0.34, 0.28, 0.1],
                0.13,
                [0.17, 0.29, 0.06],
            );
            leaf(
                &mut m,
                [0.0, 0.05, 0.0],
                [-0.3, 0.24, -0.14],
                0.12,
                [0.13, 0.25, 0.06],
            );
            for i in 0..7 {
                let p = round(
                    i,
                    7,
                    0.11 + 0.05 * (i % 2) as f32,
                    0.17 + 0.05 * (i % 3) as f32,
                );
                flower(&mut m, p, 5, 0.055, [0.78, 0.69, 0.30], [0.62, 0.36, 0.06]);
            }
        }
        // A pearl in its shell.
        (1, _) => shell(
            &mut m,
            [0.30, 0.31, 0.33],
            [0.62, 0.58, 0.62],
            [0.80, 0.77, 0.78],
        ),
        // Larch resin: amber beads on a piece of bark.
        (2, 0) => {
            m.tube(
                [-0.22, 0.06, 0.0],
                [0.22, 0.09, 0.03],
                0.085,
                0.075,
                8,
                [0.20, 0.11, 0.065],
            );
            m.mat = MAT_GLOSS;
            for (x, y, z, r) in [
                (-0.1, 0.14, 0.04, 0.07),
                (0.03, 0.17, 0.0, 0.085),
                (0.13, 0.15, 0.06, 0.05),
                (0.0, 0.1, 0.1, 0.05),
            ] {
                m.egg([x, y, z], [r, r * 0.8, r], [0.75, 0.33, 0.03]);
            }
        }
        // Rock crystal, grown out of a stone.
        (2, 1) => {
            m.egg([0.0, 0.03, 0.0], [0.2, 0.08, 0.16], [0.17, 0.16, 0.155]);
            m.mat = MAT_GLOSS;
            for (d, h, r) in [
                ([0.0, 0.0, 0.0], 0.42, 0.06),
                ([0.09, 0.0, 0.03], 0.3, 0.045),
                ([-0.09, 0.0, 0.04], 0.26, 0.04),
                ([0.02, 0.0, -0.09], 0.22, 0.04),
            ] {
                m.shard(
                    add(d, [0.0, 0.03, 0.0]),
                    [d[0] * 2.4, h, d[2] * 2.4],
                    r,
                    [0.50, 0.60, 0.68],
                );
            }
        }
        // Edelweiss.
        (2, _) => {
            for (p, r) in [
                ([0.0, 0.30, 0.0], 0.13),
                ([0.17, 0.2, 0.06], 0.1),
                ([-0.14, 0.22, 0.09], 0.1),
            ] {
                flower(&mut m, p, 8, r, [0.78, 0.78, 0.72], [0.62, 0.48, 0.12]);
            }
        }
        // Driftwood.
        (3, 0) => {
            let c = [0.40, 0.37, 0.33];
            m.tube([-0.34, 0.06, 0.0], [0.05, 0.1, 0.05], 0.04, 0.062, 7, c);
            m.tube(
                [0.05, 0.1, 0.05],
                [0.36, 0.05, -0.06],
                0.062,
                0.02,
                7,
                scale(c, 1.1),
            );
            m.tube(
                [0.05, 0.11, 0.05],
                [0.14, 0.3, 0.12],
                0.035,
                0.012,
                6,
                scale(c, 0.9),
            );
            m.tube([-0.16, 0.08, 0.02], [-0.2, 0.22, -0.1], 0.028, 0.01, 6, c);
        }
        // Sea glass: three worn pieces.
        (3, 1) => {
            m.mat = MAT_GLOSS;
            for (x, z, c, a) in [
                (-0.11, 0.03, [0.10, 0.42, 0.36], 0.3f32),
                (0.1, 0.08, [0.13, 0.30, 0.52], 1.5),
                (0.03, -0.11, [0.38, 0.56, 0.44], 2.4),
            ] {
                let (s, k) = a.sin_cos();
                let axes = [[k, 0.25, s], norm([-0.25, 1.0, 0.0]), [-s, 0.0, k]];
                m.ellipsoid_in([x, 0.08, z], axes, [0.13, 0.05, 0.085], 5, 7, c);
            }
        }
        // Amber.
        (3, _) => {
            m.mat = MAT_GLOSS;
            m.egg([0.0, 0.13, 0.0], [0.17, 0.13, 0.14], [0.85, 0.36, 0.03]);
            m.mat = MAT_LAMP;
            m.ball([0.02, 0.17, 0.02], 0.045, [0.9, 0.42, 0.06]);
        }
        // Cherry petals, in a drift.
        (4, 0) => {
            for i in 0..15 {
                let f = i as f32;
                let p = round(i * 4 % 15, 15, 0.05 + 0.016 * f, 0.10 - 0.005 * f);
                let a = f * 2.4;
                let d = [0.085 * a.cos(), 0.035 * (f * 1.3).sin(), 0.085 * a.sin()];
                let e = [-0.05 * a.sin(), 0.02, 0.05 * a.cos()];
                let c = lerp([0.80, 0.40, 0.48], [0.84, 0.62, 0.64], (f * 0.61).fract());
                m.sheet(&[sub(p, d), add(p, e), add(p, d), sub(p, e)], c);
            }
        }
        // Bamboo, cut in lengths.
        (4, 1) => {
            for (x, z, y, t) in [
                (-0.06, 0.0, 0.06, 0.03),
                (0.06, 0.02, 0.06, -0.05),
                (0.0, 0.01, 0.16, 0.02),
            ] {
                let (a, b): (V3, V3) = ([x + t, y, -0.34 + z], [x - t, y + 0.01, 0.34 + z]);
                m.tube(a, b, 0.055, 0.052, 9, [0.23, 0.36, 0.10]);
                for u in [0.0, 0.33, 0.66, 1.0] {
                    m.torus(
                        lerp(a, b, u),
                        [0.0, 0.0, 1.0],
                        0.052,
                        0.012,
                        9,
                        5,
                        [0.36, 0.44, 0.18],
                    );
                }
                for (p, n) in [(a, [0.0, 0.0, -1.0]), (b, [0.0, 0.0, 1.0])] {
                    m.disc(p, 0.053, n, 9, [0.60, 0.52, 0.28]);
                }
            }
            m.torus([0.0, 0.1, 0.0], [0.0, 0.0, 1.0], 0.135, 0.014, 12, 5, RED);
        }
        // River jade.
        (4, _) => {
            m.mat = MAT_GLOSS;
            m.egg([0.0, 0.09, 0.0], [0.19, 0.10, 0.14], [0.13, 0.40, 0.24]);
            m.egg([0.17, 0.05, 0.12], [0.09, 0.055, 0.07], [0.25, 0.50, 0.33]);
        }
        // Birch bark: a curled strip, white without and brown within.
        (5, 0) => {
            hollow(&mut m, 0.34);
            const N: usize = 11;
            let at = |i: usize, x: f32, r: f32| {
                let a = 0.4 + 5.0 * i as f32 / N as f32;
                let r = r + 0.012 * i as f32 * 0.5;
                [x, 0.17 + r * a.cos(), r * a.sin()]
            };
            for i in 0..N {
                for (k, r) in [(0, 0.115f32), (1, 0.105)] {
                    let c = if k == 1 {
                        [0.42, 0.19, 0.06]
                    } else {
                        scale([0.74, 0.70, 0.62], 0.9 + 0.1 * (i & 1) as f32)
                    };
                    m.sheet(
                        &[
                            at(i, -0.27, r),
                            at(i, 0.27, r),
                            at(i + 1, 0.25, r),
                            at(i + 1, -0.29, r),
                        ],
                        c,
                    );
                }
                // The dark flecks along it.
                let x = -0.2 + 0.4 * (i as f32 * 0.618).fract();
                let q = [
                    at(i, x, 0.123),
                    at(i, x + 0.1, 0.123),
                    at(i + 1, x + 0.1, 0.123),
                ];
                m.sheet(
                    &[
                        q[0],
                        q[1],
                        lerp(q[1], q[2], 0.4),
                        add(lerp(q[1], q[2], 0.4), [-0.1, 0.0, 0.0]),
                    ],
                    INK,
                );
            }
        }
        // A reindeer's antler, half sunk.
        (5, 1) => {
            hollow(&mut m, 0.36);
            let bone = [0.62, 0.50, 0.34];
            let beam = [
                [-0.2, 0.0, 0.0],
                [-0.17, 0.14, 0.02],
                [-0.05, 0.31, 0.03],
                [0.13, 0.42, 0.0],
                [0.31, 0.43, -0.05],
            ];
            for (i, w) in beam.windows(2).enumerate() {
                let r = 0.036 - 0.006 * i as f32;
                m.tube(
                    w[0],
                    w[1],
                    r,
                    r - 0.006,
                    7,
                    lerp([0.27, 0.15, 0.07], bone, (i as f32 * 0.6).min(1.0)),
                );
            }
            for (a, b, c) in [
                (1, [-0.02, 0.17, 0.09], [0.1, 0.27, 0.13]),
                (2, [-0.12, 0.43, 0.06], [-0.13, 0.55, 0.05]),
                (3, [0.13, 0.54, 0.03], [0.09, 0.63, 0.05]),
                (3, [0.24, 0.52, -0.01], [0.27, 0.6, 0.0]),
                (4, [0.38, 0.5, -0.06], [0.42, 0.57, -0.05]),
            ] {
                m.tube(beam[a], b, 0.02, 0.016, 6, bone);
                m.tube(b, c, 0.016, 0.003, 6, scale(bone, 1.1));
            }
        }
        // Star iron, in the hollow it melted.
        _ => {
            hollow(&mut m, 0.3);
            for (p, r) in [
                ([0.0, 0.13, 0.0], 0.14),
                ([0.1, 0.08, 0.05], 0.09),
                ([-0.09, 0.09, 0.06], 0.1),
            ] {
                m.mat = MAT_GLOSS;
                m.ellipsoid_in(p, UPRIGHT, [r, r * 0.9, r], 4, 6, [0.075, 0.075, 0.09]);
            }
            m.mat = MAT_MATT;
            for (p, r) in [
                ([0.05, 0.23, 0.08], 0.03),
                ([-0.09, 0.17, 0.13], 0.026),
                ([0.14, 0.13, 0.12], 0.024),
                ([0.0, 0.2, -0.11], 0.03),
            ] {
                m.ball(p, r, [0.03, 0.028, 0.03]);
            }
            m.mat = MAT_LAMP;
            m.ball([-0.02, 0.21, 0.09], 0.018, [1.0, 0.42, 0.10]);
        }
    }
    m
}

/// Bare earth where the snow has gone from round a thing, so that it shows.
fn hollow(m: &mut Mesh, r: f32) {
    m.lathe(
        O,
        &[(0.0, 0.015), (r * 0.8, 0.02), (r, -0.03)],
        13,
        [0.085, 0.07, 0.06],
    );
}

fn leaf(m: &mut Mesh, a: V3, b: V3, w: f32, c: V3) {
    let d = norm(sub(b, a));
    let s = scale(norm(cross(d, UP)), w);
    let mid = add(lerp(a, b, 0.45), [0.0, 0.02, 0.0]);
    m.sheet(&[a, add(mid, s), b], c);
    m.sheet(&[a, b, sub(mid, s)], scale(c, 0.85));
}

fn feather(m: &mut Mesh, h: f32, light: V3, dark: V3) {
    let at = |t: f32| [0.16 * h * (t * 1.8).sin(), h * t, 0.0];
    m.cord(
        &[at(0.0), at(0.25), at(0.5), at(0.75), at(1.0)],
        0.011,
        CREAM,
    );
    const N: usize = 8;
    for k in 0..N {
        let (t0, t1) = (0.2 + 0.1 * k as f32, 0.3 + 0.1 * k as f32);
        let w = |t: f32| 0.2 * h * ((t - 0.16) * 3.6).min(1.0) * (1.03 - t).max(0.0).powf(0.45);
        let c = if k % 3 == 1 { dark } else { light };
        for side in [-1.0, 1.0] {
            let out = |t: f32| add(at(t), [side * w(t), 0.09 * h, 0.05 * h]);
            m.sheet(&[at(t0), at(t1.min(1.0)), out(t1.min(1.0)), out(t0)], c);
        }
    }
}

/// An open shell with something round in it.
fn shell(m: &mut Mesh, outside: V3, inside: V3, pearl: V3) {
    m.mat = MAT_GLOSS;
    for (lift, c) in [(0.1f32, inside), (1.15, inside)] {
        let (s, k) = lift.sin_cos();
        let rib = |i: usize, r: f32| {
            let a = PI * i as f32 / 9.0;
            let bulge = 0.05 * (r / 0.22 * PI).sin();
            let (x, z) = (r * a.cos(), r * a.sin() * 1.1);
            [x, 0.05 + z * s + bulge * k, -0.1 + z * k - bulge * s]
        };
        for i in 0..9 {
            let c = scale(if i % 2 == 0 { c } else { outside }, 1.0);
            m.sheet(&[[0.0, 0.05, -0.1], rib(i, 0.12), rib(i + 1, 0.12)], c);
            m.sheet(
                &[
                    rib(i, 0.12),
                    rib(i, 0.23),
                    rib(i + 1, 0.23),
                    rib(i + 1, 0.12),
                ],
                c,
            );
        }
    }
    m.ball([0.0, 0.12, 0.03], 0.062, pearl);
}

/// A treasure, about its middle, some half a metre across.
fn treasure(land: usize, k: usize) -> Mesh {
    let mut m = Mesh {
        mat: MAT_MATT,
        ..Default::default()
    };
    match (land, k) {
        // The Vale: the miller's table.
        (0, 0) => {
            m.tube([0.0, -0.32, 0.0], [0.0, 0.12, 0.0], 0.02, 0.026, 7, PALE);
            m.egg([0.0, 0.2, 0.0], [0.1, 0.13, 0.035], PALE);
            m.egg([0.0, 0.2, 0.022], [0.075, 0.1, 0.025], scale(PALE, 0.55));
        }
        (0, 1) => {
            m.mat = MAT_GLOSS;
            m.tube([0.0, -0.32, 0.0], [0.0, 0.02, 0.0], 0.014, 0.014, 6, BRASS);
            m.cord(&[[-0.2, -0.16, 0.0], [0.2, -0.16, 0.0]], 0.012, BRASS);
            m.cord(&[[0.0, -0.16, -0.2], [0.0, -0.16, 0.2]], 0.012, BRASS);
            m.egg([0.0, 0.08, 0.0], [0.15, 0.085, 0.03], GOLD);
            m.egg([0.14, 0.18, 0.0], [0.05, 0.075, 0.026], GOLD);
            m.sheet(
                &[[0.18, 0.2, 0.0], [0.27, 0.175, 0.0], [0.18, 0.165, 0.0]],
                BRASS,
            );
            m.sheet(
                &[
                    [0.1, 0.24, 0.0],
                    [0.13, 0.31, 0.0],
                    [0.15, 0.26, 0.0],
                    [0.19, 0.3, 0.0],
                    [0.18, 0.22, 0.0],
                ],
                RED,
            );
            for t in 0..4 {
                let y = 0.1 + 0.075 * t as f32;
                m.sheet(
                    &[
                        [-0.08, 0.08, 0.0],
                        [-0.2, y, 0.0],
                        [-0.27, y + 0.09, 0.0],
                        [-0.17, y + 0.07, 0.0],
                    ],
                    scale(GOLD, 0.6 + 0.13 * t as f32),
                );
            }
        }
        (0, 2) => {
            m.mat = MAT_GLOSS;
            bell(&mut m, 0.2, 0.3, BRASS);
            m.mat = MAT_MATT;
            m.tube([0.0, 0.14, 0.0], [0.0, 0.34, 0.0], 0.03, 0.036, 8, WOOD);
        }
        (0, 3) => {
            // A jug made as an owl.
            let c = [0.38, 0.20, 0.10];
            m.lathe(
                [0.0, -0.27, 0.0],
                &[
                    (0.0, 0.0),
                    (0.13, 0.0),
                    (0.19, 0.12),
                    (0.19, 0.24),
                    (0.13, 0.38),
                    (0.15, 0.5),
                    (0.11, 0.5),
                ],
                14,
                c,
            );
            for x in [-0.062, 0.062] {
                m.ellipsoid_in([x, 0.09, 0.125], UPRIGHT, [0.05, 0.05, 0.025], 5, 9, CREAM);
                m.ball([x, 0.09, 0.147], 0.02, INK);
                m.tube([x * 1.5, 0.2, 0.06], [x * 2.0, 0.3, 0.07], 0.04, 0.0, 5, c);
            }
            m.tube([0.0, 0.06, 0.13], [0.0, 0.02, 0.18], 0.024, 0.0, 5, STRAW);
            for x in [-0.17, 0.17] {
                m.egg([x, -0.08, 0.02], [0.045, 0.13, 0.1], scale(c, 0.65));
            }
        }
        (0, 4) => {
            let c = [0.40, 0.375, 0.34];
            m.torus(O, [0.0, 0.0, 1.0], 0.155, 0.075, 18, 7, c);
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU;
                let (s, k) = a.sin_cos();
                m.tube(
                    [0.1 * k, 0.1 * s, 0.076],
                    [0.21 * k, 0.21 * s, 0.066],
                    0.012,
                    0.012,
                    4,
                    scale(c, 0.45),
                );
            }
            m.cord(
                &[
                    [-0.03, 0.2, 0.0],
                    [-0.05, 0.31, 0.0],
                    [0.05, 0.31, 0.0],
                    [0.03, 0.2, 0.0],
                ],
                0.013,
                RED,
            );
        }
        (0, _) => {
            // An ear of golden corn.
            m.mat = MAT_GLOSS;
            m.tube([0.0, -0.36, 0.0], [0.0, 0.28, 0.0], 0.012, 0.009, 5, GOLD);
            for i in 0..7 {
                for s in [-1.0f32, 1.0] {
                    let y = -0.04 + 0.055 * i as f32;
                    let axes = [
                        norm([1.0, -0.5 * s, 0.0]),
                        norm([0.5 * s, 1.0, 0.0]),
                        [0.0, 0.0, 1.0],
                    ];
                    m.ellipsoid_in([s * 0.045, y, 0.0], axes, [0.026, 0.056, 0.03], 4, 6, GOLD);
                    m.tube(
                        [s * 0.06, y + 0.04, 0.0],
                        [s * 0.13, y + 0.2, 0.0],
                        0.005,
                        0.002,
                        3,
                        scale(GOLD, 1.1),
                    );
                }
            }
            leaf(
                &mut m,
                [0.0, -0.3, 0.0],
                [0.2, -0.05, 0.05],
                0.03,
                scale(GOLD, 0.8),
            );
            m.mat = MAT_MATT;
        }
        // Stillwater: from the drowned hall.
        (1, 0) => {
            m.mat = MAT_GLOSS;
            m.lathe(
                [0.0, -0.27, 0.0],
                &[
                    (0.13, 0.0),
                    (0.12, 0.03),
                    (0.03, 0.07),
                    (0.025, 0.2),
                    (0.05, 0.24),
                    (0.14, 0.32),
                    (0.155, 0.53),
                    (0.14, 0.53),
                    (0.12, 0.33),
                    (0.0, 0.29),
                ],
                14,
                SILVER,
            );
            m.torus([0.0, 0.13, 0.0], UP, 0.155, 0.013, 16, 5, GOLD);
            for i in 0..5 {
                m.ball(round(i, 5, 0.146, 0.06), 0.024, [0.06, 0.16, 0.45]);
            }
        }
        (1, 1) => {
            // A key as long as a hand.
            m.mat = MAT_GLOSS;
            m.torus([0.0, 0.2, 0.0], [0.0, 0.0, 1.0], 0.085, 0.022, 14, 6, IRON);
            for s in [-1.0, 1.0] {
                m.torus(
                    [0.09 * s, 0.08, 0.0],
                    [0.0, 0.0, 1.0],
                    0.045,
                    0.018,
                    10,
                    5,
                    IRON,
                );
            }
            m.tube(
                [0.0, 0.12, 0.0],
                [0.0, -0.31, 0.0],
                0.024,
                0.022,
                8,
                scale(SILVER, 0.5),
            );
            m.cuboid(
                [0.0, -0.3, -0.012],
                [0.12, -0.24, 0.012],
                scale(SILVER, 0.5),
            );
            m.cuboid(
                [0.0, -0.2, -0.012],
                [0.09, -0.15, 0.012],
                scale(SILVER, 0.5),
            );
        }
        (1, 2) => {
            // A swan of pewter.
            m.mat = MAT_GLOSS;
            let c = [0.58, 0.60, 0.62];
            m.egg([0.0, -0.1, 0.0], [0.21, 0.105, 0.12], c);
            m.sheet(
                &[
                    [-0.16, -0.08, 0.0],
                    [-0.33, 0.06, 0.05],
                    [-0.33, 0.06, -0.05],
                ],
                c,
            );
            m.cord(
                &[
                    [0.15, -0.07, 0.0],
                    [0.24, 0.04, 0.0],
                    [0.2, 0.16, 0.0],
                    [0.17, 0.25, 0.0],
                    [0.23, 0.31, 0.0],
                ],
                0.032,
                c,
            );
            m.egg([0.25, 0.3, 0.0], [0.055, 0.04, 0.036], c);
            m.tube(
                [0.29, 0.295, 0.0],
                [0.36, 0.27, 0.0],
                0.02,
                0.004,
                5,
                [0.6, 0.22, 0.03],
            );
            for z in [-0.1, 0.1] {
                m.ellipsoid_in(
                    [-0.05, -0.04, z],
                    UPRIGHT,
                    [0.17, 0.09, 0.03],
                    5,
                    9,
                    scale(c, 0.85),
                );
            }
        }
        (1, 3) => {
            m.mat = MAT_GLOSS;
            m.torus([0.0, -0.05, 0.0], [0.0, 0.0, 1.0], 0.16, 0.035, 20, 7, GOLD);
            m.lathe(
                [0.0, 0.1, 0.0],
                &[(0.05, 0.0), (0.1, 0.06), (0.1, 0.09), (0.08, 0.1)],
                10,
                GOLD,
            );
            m.egg([0.0, 0.2, 0.0], [0.075, 0.035, 0.075], [0.04, 0.14, 0.42]);
        }
        (1, 4) => {
            // A hand mirror.
            m.mat = MAT_GLOSS;
            m.torus([0.0, 0.1, 0.0], [0.0, 0.0, 1.0], 0.16, 0.024, 20, 6, SILVER);
            m.disc(
                [0.0, 0.1, 0.012],
                0.155,
                [0.0, 0.0, 1.0],
                20,
                [0.34, 0.47, 0.56],
            );
            m.disc(
                [0.0, 0.1, -0.012],
                0.155,
                [0.0, 0.0, -1.0],
                20,
                scale(SILVER, 0.6),
            );
            m.tube([0.0, -0.07, 0.0], [0.0, -0.33, 0.0], 0.02, 0.032, 8, SILVER);
            m.ball([0.0, -0.34, 0.0], 0.036, SILVER);
        }
        (1, _) => {
            // The lake king's crown.
            m.mat = MAT_GLOSS;
            m.lathe(
                [0.0, -0.14, 0.0],
                &[(0.2, 0.0), (0.21, 0.1), (0.195, 0.1), (0.185, 0.0)],
                20,
                GOLD,
            );
            for i in 0..8 {
                let (a, b) = (
                    round(i, 8, 0.205, -0.04),
                    round(i, 8, 0.23, if i % 2 == 0 { 0.17 } else { 0.08 }),
                );
                m.tube(a, b, 0.045, 0.008, 6, GOLD);
                m.ball(b, 0.024, if i % 2 == 0 { [0.80, 0.78, 0.80] } else { GOLD });
                m.ball(round(i, 8, 0.212, -0.09), 0.022, [0.05, 0.20, 0.50]);
            }
        }
        // The High Pass: the herder's winter.
        (2, 0) => {
            m.mat = MAT_GLOSS;
            bell(&mut m, 0.19, 0.27, [0.44, 0.25, 0.09]);
            m.mat = MAT_MATT;
            m.torus([0.0, 0.19, 0.0], [0.0, 0.0, 1.0], 0.12, 0.028, 14, 5, RED);
        }
        (2, 1) => {
            // A marmot, whittled.
            m.egg([0.0, -0.1, 0.0], [0.125, 0.19, 0.12], PALE);
            m.egg([0.0, 0.13, 0.03], [0.09, 0.085, 0.1], PALE);
            m.ball([0.0, 0.115, 0.13], 0.022, INK);
            for s in [-1.0, 1.0] {
                m.ball([0.07 * s, 0.2, 0.0], 0.03, scale(PALE, 0.7));
                m.ball([0.045 * s, 0.155, 0.105], 0.014, INK);
                m.tube(
                    [0.1 * s, 0.0, 0.05],
                    [0.04 * s, -0.06, 0.14],
                    0.032,
                    0.025,
                    6,
                    scale(PALE, 0.85),
                );
                m.egg(
                    [0.075 * s, -0.27, 0.07],
                    [0.045, 0.03, 0.085],
                    scale(PALE, 0.8),
                );
            }
        }
        (2, 2) => {
            // A small alphorn.
            let p = |t: f32| [-0.33 + 0.6 * t, 0.2 - 0.52 * t + 0.3 * t * t * t, 0.0];
            for i in 0..8 {
                let (a, b) = (i as f32 / 8.0, (i + 1) as f32 / 8.0);
                let r = |t: f32| 0.018 + 0.075 * t.powi(4) + 0.02 * t;
                m.tube(
                    p(a),
                    p(b),
                    r(a),
                    r(b),
                    9,
                    if i % 3 == 1 { RED } else { PALE },
                );
            }
            m.torus(p(1.0), norm(sub(p(1.0), p(0.9))), 0.11, 0.014, 14, 5, WOOD);
        }
        (2, 3) => {
            // Frost in a flask.
            m.mat = MAT_GLOSS;
            m.lathe(
                [0.0, -0.27, 0.0],
                &[
                    (0.0, 0.0),
                    (0.15, 0.01),
                    (0.18, 0.12),
                    (0.15, 0.25),
                    (0.05, 0.34),
                    (0.045, 0.45),
                ],
                14,
                [0.33, 0.52, 0.62],
            );
            m.mat = MAT_LAMP;
            for i in 0..6 {
                let (s, c) = (i as f32 / 6.0 * TAU).sin_cos();
                m.tube(
                    [0.0, -0.13, 0.17],
                    [0.09 * c, -0.13 + 0.09 * s, 0.165],
                    0.008,
                    0.005,
                    4,
                    [0.6, 0.8, 0.95],
                );
            }
            m.mat = MAT_MATT;
            m.tube([0.0, 0.17, 0.0], [0.0, 0.25, 0.0], 0.042, 0.05, 8, PALE);
        }
        (2, 4) => {
            // The clockmaker's cuckoo.
            m.cuboid([-0.14, -0.2, -0.07], [0.14, 0.1, 0.07], WOOD);
            for s in [-1.0, 1.0] {
                m.quad(
                    [0.0, 0.29, 0.1],
                    [0.0, 0.29, -0.1],
                    [0.21 * s, 0.07, -0.1],
                    [0.21 * s, 0.07, 0.1],
                    scale(WOOD, 0.6),
                );
                m.sheet(
                    &[
                        [0.0, 0.27, 0.075 * s],
                        [0.17, 0.1, 0.075 * s],
                        [-0.17, 0.1, 0.075 * s],
                    ],
                    WOOD,
                );
                m.cord(
                    &[[0.06 * s, -0.2, 0.03], [0.06 * s, -0.32, 0.03]],
                    0.005,
                    BRASS,
                );
                m.egg(
                    [0.06 * s, -0.34, 0.03],
                    [0.02, 0.04, 0.02],
                    scale(WOOD, 0.6),
                );
            }
            m.disc([0.0, -0.06, 0.075], 0.095, [0.0, 0.0, 1.0], 16, CREAM);
            m.cord(&[[0.0, -0.06, 0.08], [0.0, 0.01, 0.08]], 0.007, INK);
            m.cord(&[[0.0, -0.06, 0.08], [0.045, -0.08, 0.08]], 0.007, INK);
            m.egg([0.0, 0.14, 0.11], [0.03, 0.035, 0.055], [0.10, 0.26, 0.40]);
            m.tube([0.0, 0.145, 0.155], [0.0, 0.14, 0.2], 0.012, 0.0, 4, STRAW);
        }
        (2, _) => {
            // The star off the summit.
            m.mat = MAT_LAMP;
            for i in 0..8 {
                let (s, c) = (i as f32 / 8.0 * TAU).sin_cos();
                let l = if i % 2 == 0 { 0.32 } else { 0.18 };
                m.tube(O, [l * s, l * c, 0.0], 0.055, 0.0, 6, [0.85, 0.66, 0.34]);
            }
            m.ball(O, 0.085, [1.0, 0.86, 0.55]);
        }
        // Saltmarsh Coast: the keeper's shelf.
        (3, 0) => {
            // A ship in a bottle.
            m.mat = MAT_GLOSS;
            m.tube(
                [-0.2, 0.0, 0.0],
                [-0.27, 0.0, 0.0],
                0.11,
                0.06,
                12,
                [0.12, 0.30, 0.27],
            );
            m.tube(
                [0.2, 0.0, 0.0],
                [0.28, 0.0, 0.0],
                0.13,
                0.035,
                12,
                [0.12, 0.30, 0.27],
            );
            m.tube([0.28, 0.0, 0.0], [0.34, 0.0, 0.0], 0.036, 0.036, 8, PALE);
            for y in [-0.115, 0.115] {
                m.cord(&[[-0.2, y, 0.0], [0.2, y, 0.0]], 0.012, [0.16, 0.38, 0.34]);
                m.cord(&[[-0.2, 0.0, y], [0.2, 0.0, y]], 0.012, [0.16, 0.38, 0.34]);
            }
            m.mat = MAT_MATT;
            m.egg([0.0, -0.07, 0.0], [0.18, 0.035, 0.08], [0.05, 0.20, 0.32]);
            m.egg([0.0, -0.045, 0.0], [0.11, 0.03, 0.035], WOOD);
            for (x, h) in [(-0.05, 0.11), (0.04, 0.13)] {
                m.tube([x, -0.03, 0.0], [x, h - 0.03, 0.0], 0.005, 0.004, 4, WOOD);
                m.sheet(
                    &[
                        [x, h - 0.04, 0.0],
                        [x + 0.065, -0.01, 0.02],
                        [x, -0.01, 0.0],
                    ],
                    CREAM,
                );
            }
        }
        (3, 1) => {
            m.mat = MAT_GLOSS;
            for (a, b, r) in [
                (-0.33, -0.1, 0.075),
                (-0.1, 0.13, 0.06),
                (0.13, 0.34, 0.046),
            ] {
                m.tube(
                    [a, a * 0.4, 0.0],
                    [b, b * 0.4, 0.0],
                    r,
                    r,
                    12,
                    if r > 0.07 { WOOD } else { BRASS },
                );
                m.torus(
                    [a, a * 0.4, 0.0],
                    norm([1.0, 0.4, 0.0]),
                    r,
                    0.014,
                    14,
                    5,
                    GOLD,
                );
            }
            m.disc(
                [-0.33, -0.133, 0.0],
                0.07,
                norm([-1.0, -0.4, 0.0]),
                12,
                [0.20, 0.36, 0.46],
            );
            m.torus(
                [0.34, 0.136, 0.0],
                norm([1.0, 0.4, 0.0]),
                0.046,
                0.014,
                12,
                5,
                GOLD,
            );
        }
        (3, 2) => {
            // A spiral shell.
            m.mat = MAT_GLOSS;
            for i in 0..26 {
                let f = |i: usize| {
                    let t = i as f32 / 26.0;
                    let a = t * TAU * 3.2;
                    let r = 0.15 * (1.0 - t);
                    (
                        [r * a.cos(), -0.17 + 0.46 * t, r * a.sin()],
                        0.105 * (1.0 - t) + 0.004,
                    )
                };
                let ((a, r), (b, s)) = (f(i), f(i + 1));
                m.tube(
                    a,
                    b,
                    r,
                    s,
                    8,
                    if i % 2 == 0 {
                        [0.70, 0.45, 0.32]
                    } else {
                        CREAM
                    },
                );
            }
        }
        (3, 3) => {
            // A compass that points somewhere else.
            m.mat = MAT_GLOSS;
            m.tube([0.0, 0.0, -0.04], [0.0, 0.0, 0.03], 0.22, 0.22, 20, BRASS);
            m.disc([0.0, 0.0, -0.04], 0.22, [0.0, 0.0, -1.0], 20, BRASS);
            m.torus([0.0, 0.0, 0.03], [0.0, 0.0, 1.0], 0.21, 0.022, 20, 6, GOLD);
            m.disc([0.0, 0.0, 0.03], 0.2, [0.0, 0.0, 1.0], 20, CREAM);
            m.sheet(
                &[
                    [0.03, -0.02, 0.045],
                    [0.12, 0.13, 0.045],
                    [-0.03, 0.02, 0.045],
                ],
                RED,
            );
            m.sheet(
                &[
                    [0.03, -0.02, 0.045],
                    [-0.03, 0.02, 0.045],
                    [-0.12, -0.13, 0.045],
                ],
                INK,
            );
            m.torus([0.0, 0.26, 0.0], [0.0, 0.0, 1.0], 0.04, 0.012, 10, 5, GOLD);
        }
        (3, 4) => {
            m.mat = MAT_GLOSS;
            let c = scale(BRASS, 0.8);
            m.tube([0.0, 0.2, 0.0], [0.0, -0.27, 0.0], 0.026, 0.034, 8, c);
            m.torus([0.0, 0.25, 0.0], [0.0, 0.0, 1.0], 0.05, 0.016, 12, 5, c);
            m.tube([-0.13, 0.13, 0.0], [0.13, 0.13, 0.0], 0.02, 0.02, 7, c);
            let arc = |a: f32| [0.23 * a.sin(), -0.03 - 0.24 * a.cos(), 0.0];
            for s in [-1.0f32, 1.0] {
                m.cord(
                    &[arc(0.0), arc(0.45 * s), arc(0.9 * s), arc(1.3 * s)],
                    0.026,
                    c,
                );
                m.tube(
                    arc(1.2 * s),
                    add(arc(1.55 * s), [0.0, 0.05, 0.0]),
                    0.065,
                    0.0,
                    5,
                    c,
                );
            }
        }
        (3, _) => {
            // The lighthouse's first lens.
            m.mat = MAT_GLOSS;
            for y in [-0.25, 0.25] {
                m.lathe(
                    [0.0, y, 0.0],
                    &[(0.0, -0.025), (0.17, -0.025), (0.17, 0.025), (0.0, 0.025)],
                    16,
                    BRASS,
                );
            }
            for i in 0..4 {
                m.cord(
                    &[round(i, 4, 0.165, -0.24), round(i, 4, 0.165, 0.24)],
                    0.01,
                    BRASS,
                );
            }
            for i in 0..7 {
                let y = -0.18 + 0.06 * i as f32;
                m.torus(
                    [0.0, y, 0.0],
                    UP,
                    0.13 - 0.12 * y.abs(),
                    0.03,
                    16,
                    6,
                    [0.30, 0.52, 0.50],
                );
            }
            m.mat = MAT_LAMP;
            m.egg(O, [0.07, 0.13, 0.07], [1.0, 0.78, 0.36]);
        }
        // Sakura Lake: from the tea house.
        (4, 0) => {
            // A bowl, mended with gold.
            m.mat = MAT_GLOSS;
            m.lathe(
                [0.0, -0.13, 0.0],
                &[
                    (0.08, 0.0),
                    (0.09, 0.03),
                    (0.17, 0.1),
                    (0.21, 0.26),
                    (0.195, 0.26),
                    (0.155, 0.11),
                    (0.0, 0.06),
                ],
                18,
                [0.05, 0.08, 0.11],
            );
            for a in [0.3f32, 1.7, 3.9] {
                let p = |t: f32, w: f32| {
                    let r = 0.115 + 0.1 * t;
                    [r * (a + w).cos(), -0.09 + 0.21 * t, r * (a + w).sin()]
                };
                m.cord(
                    &[p(0.0, 0.0), p(0.35, 0.16), p(0.6, 0.02), p(1.0, 0.14)],
                    0.009,
                    GOLD,
                );
            }
        }
        (4, 1) => {
            // A fan.
            let at = |i: usize, r: f32| {
                let a = -1.15 + 2.3 * i as f32 / 12.0;
                let fold = if i.is_multiple_of(2) { 0.012 } else { -0.012 };
                [r * a.sin(), -0.2 + r * a.cos(), fold]
            };
            for i in 0..12 {
                let c = lerp(RED, [0.80, 0.52, 0.36], ((i as f32 - 6.0) / 7.0).powi(2));
                m.sheet(
                    &[at(i, 0.17), at(i, 0.45), at(i + 1, 0.45), at(i + 1, 0.17)],
                    c,
                );
            }
            for i in 0..13 {
                m.tube(at(i, 0.0), at(i, 0.2), 0.006, 0.008, 4, WOOD);
            }
            m.disc([0.08, 0.13, 0.022], 0.06, [0.0, 0.0, 1.0], 14, GOLD);
        }
        (4, 2) => {
            // A paper crane.
            let c = [0.80, 0.77, 0.70];
            m.sheet(
                &[
                    [0.0, 0.02, 0.06],
                    [0.13, -0.08, 0.0],
                    [0.0, -0.14, 0.0],
                    [-0.13, -0.08, 0.0],
                ],
                c,
            );
            m.sheet(
                &[
                    [0.0, 0.02, -0.06],
                    [0.13, -0.08, 0.0],
                    [0.0, -0.14, 0.0],
                    [-0.13, -0.08, 0.0],
                ],
                c,
            );
            for s in [-1.0, 1.0] {
                m.sheet(
                    &[
                        [0.08, -0.05, 0.02 * s],
                        [-0.08, -0.05, 0.02 * s],
                        [-0.05, 0.16, 0.34 * s],
                    ],
                    scale(c, 0.85 + 0.1 * s),
                );
            }
            m.sheet(
                &[
                    [0.05, -0.08, 0.0],
                    [0.15, -0.08, 0.0],
                    [0.28, 0.21, 0.0],
                    [0.25, 0.2, 0.0],
                ],
                c,
            );
            m.sheet(
                &[[0.27, 0.2, 0.0], [0.25, 0.15, 0.012], [0.36, 0.12, 0.0]],
                RED,
            );
            m.sheet(
                &[[-0.04, -0.08, 0.0], [-0.14, -0.08, 0.0], [-0.33, 0.18, 0.0]],
                c,
            );
        }
        (4, 3) => {
            // A spinning top.
            m.mat = MAT_GLOSS;
            for (o, c) in [
                (&[(0.0, -0.27), (0.03, -0.21), (0.12, -0.09)][..], WOOD),
                (&[(0.12, -0.09), (0.2, 0.0)], RED),
                (&[(0.2, 0.0), (0.2, 0.04), (0.14, 0.07)], GOLD),
                (
                    &[(0.14, 0.07), (0.08, 0.09), (0.03, 0.1)],
                    [0.05, 0.18, 0.24],
                ),
                (&[(0.03, 0.1), (0.022, 0.27), (0.0, 0.28)], WOOD),
            ] {
                m.lathe(O, o, 16, c);
            }
        }
        (4, 4) => {
            // A fox's face.
            let c = [0.80, 0.77, 0.71];
            m.ellipsoid_in([0.0, 0.0, 0.0], UPRIGHT, [0.19, 0.2, 0.09], 8, 12, c);
            m.tube([0.0, -0.07, 0.05], [0.0, -0.13, 0.2], 0.085, 0.025, 9, c);
            m.ball([0.0, -0.12, 0.2], 0.026, INK);
            for s in [-1.0, 1.0] {
                m.tube(
                    [0.11 * s, 0.13, 0.0],
                    [0.16 * s, 0.34, 0.0],
                    0.07,
                    0.0,
                    6,
                    c,
                );
                m.tube(
                    [0.112 * s, 0.14, 0.022],
                    [0.155 * s, 0.29, 0.03],
                    0.045,
                    0.0,
                    5,
                    RED,
                );
                m.cord(
                    &[
                        [0.05 * s, 0.015, 0.093],
                        [0.09 * s, 0.045, 0.084],
                        [0.14 * s, 0.075, 0.062],
                    ],
                    0.012,
                    INK,
                );
                m.cord(
                    &[[0.09 * s, -0.06, 0.085], [0.15 * s, -0.045, 0.06]],
                    0.01,
                    RED,
                );
            }
            m.egg([0.0, 0.12, 0.078], [0.018, 0.04, 0.014], RED);
        }
        (4, _) => {
            // The golden koi.
            m.mat = MAT_GLOSS;
            m.egg([0.02, 0.0, 0.0], [0.2, 0.095, 0.075], GOLD);
            m.egg([0.14, 0.0, 0.0], [0.1, 0.075, 0.07], [0.85, 0.36, 0.06]);
            m.sheet(
                &[
                    [-0.15, 0.0, 0.0],
                    [-0.34, 0.13, 0.03],
                    [-0.27, 0.0, 0.0],
                    [-0.34, -0.12, -0.03],
                ],
                [0.88, 0.62, 0.25],
            );
            m.sheet(
                &[[0.08, 0.08, 0.0], [0.0, 0.19, 0.0], [-0.1, 0.06, 0.0]],
                [0.85, 0.36, 0.06],
            );
            for s in [-1.0, 1.0] {
                m.sheet(
                    &[
                        [0.09, -0.04, 0.06 * s],
                        [0.02, -0.11, 0.17 * s],
                        [0.02, -0.04, 0.07 * s],
                    ],
                    [0.88, 0.62, 0.25],
                );
                m.ball([0.19, 0.02, 0.045 * s], 0.014, INK);
                m.cord(
                    &[[0.23, -0.02, 0.025 * s], [0.27, -0.06, 0.05 * s]],
                    0.005,
                    GOLD,
                );
            }
        }
        // Midwinter: from under the snow.
        (5, 0) => {
            // A drinking horn, rimmed and tipped with silver.
            let p = |t: f32| [-0.28 + 0.52 * t, -0.17 + 0.42 * t * t, 0.0];
            for i in 0..9 {
                let (a, b) = (i as f32 / 9.0, (i + 1) as f32 / 9.0);
                let r = |t: f32| 0.012 + 0.095 * t;
                m.mat = if i == 0 || i == 8 {
                    MAT_GLOSS
                } else {
                    MAT_MATT
                };
                let c = if i == 0 || i == 8 {
                    SILVER
                } else {
                    lerp([0.10, 0.07, 0.05], [0.55, 0.40, 0.23], a)
                };
                m.tube(p(a), p(b), r(a), r(b), 11, c);
            }
            m.mat = MAT_GLOSS;
            m.torus(
                p(1.0),
                norm(sub(p(1.0), p(0.9))),
                0.107,
                0.013,
                16,
                5,
                SILVER,
            );
            m.disc(
                add(p(1.0), [-0.01, -0.01, 0.0]),
                0.1,
                norm(sub(p(1.0), p(0.9))),
                14,
                [0.07, 0.04, 0.02],
            );
        }
        (5, 1) => {
            // A skate made of a shin bone, with its thong.
            let bone = [0.66, 0.57, 0.42];
            m.tube([-0.28, -0.05, 0.0], [0.2, -0.05, 0.0], 0.05, 0.046, 9, bone);
            m.egg([-0.29, -0.04, 0.0], [0.065, 0.06, 0.07], bone);
            m.tube([0.2, -0.05, 0.0], [0.33, 0.06, 0.0], 0.046, 0.016, 9, bone);
            m.sheet(
                &[
                    [-0.28, -0.1, 0.0],
                    [0.2, -0.1, 0.0],
                    [0.2, -0.075, 0.04],
                    [-0.28, -0.075, 0.04],
                ],
                scale(bone, 1.2),
            );
            for x in [-0.18, 0.1] {
                let hoop: Vec<V3> = (0..=8)
                    .map(|i| {
                        let a = PI * i as f32 / 8.0;
                        [x, -0.03 + 0.19 * a.sin(), 0.075 * a.cos()]
                    })
                    .collect();
                m.cord(&hoop, 0.013, [0.25, 0.12, 0.05]);
            }
        }
        (5, 2) => {
            // A stick cut with runes.
            let at = |y: f32, x: f32| [x + 0.25 * y, y, 0.045];
            m.tube(
                [-0.085, -0.34, 0.0],
                [0.085, 0.34, 0.0],
                0.055,
                0.045,
                4,
                PALE,
            );
            for (i, sides) in [1.0f32, -1.0, 1.0, 0.0, -1.0, 1.0].into_iter().enumerate() {
                let y = -0.26 + 0.1 * i as f32;
                m.cord(&[at(y - 0.035, 0.0), at(y + 0.035, 0.0)], 0.007, INK);
                m.cord(
                    &[at(y + 0.03, 0.0), at(y + 0.005, 0.03 * sides)],
                    0.006,
                    INK,
                );
                m.cord(
                    &[at(y + 0.005, 0.0), at(y - 0.02, 0.03 * sides)],
                    0.006,
                    INK,
                );
            }
            m.torus(
                [0.078, 0.31, 0.0],
                norm([0.25, 1.0, 0.0]),
                0.05,
                0.012,
                10,
                5,
                RED,
            );
        }
        (5, 3) => {
            // A ring brooch and its pin.
            m.mat = MAT_GLOSS;
            m.torus(O, [0.0, 0.0, 1.0], 0.19, 0.034, 24, 7, SILVER);
            for i in 0..12 {
                let (s, c) = (i as f32 / 12.0 * TAU).sin_cos();
                m.ball([0.19 * c, 0.19 * s, 0.033], 0.014, scale(SILVER, 1.3));
            }
            for (x, y) in [(-0.09, -0.17), (0.09, -0.17), (0.0, 0.19)] {
                m.ball([x, y, 0.02], 0.045, SILVER);
                m.ball([x, y, 0.055], 0.018, [0.50, 0.05, 0.04]);
            }
            m.tube(
                [0.05, 0.3, 0.05],
                [-0.07, -0.33, 0.055],
                0.015,
                0.004,
                6,
                scale(SILVER, 1.2),
            );
        }
        (5, 4) => {
            // Sledge bells on their strap.
            let arc = |a: f32| [0.27 * a.sin(), 0.16 - 0.27 * a.cos(), 0.0];
            let strap: Vec<V3> = (0..=10).map(|i| arc(-1.35 + 0.27 * i as f32)).collect();
            m.cord(&strap, 0.022, [0.30, 0.07, 0.04]);
            m.mat = MAT_GLOSS;
            for i in 0..5 {
                let p = add(arc(-1.1 + 0.55 * i as f32), [0.0, -0.06, 0.03]);
                m.ball(p, 0.062, BRASS);
                m.torus(p, UP, 0.062, 0.007, 12, 4, scale(BRASS, 1.5));
                m.cuboid(
                    add(p, [-0.03, -0.066, -0.006]),
                    add(p, [0.03, -0.045, 0.006]),
                    INK,
                );
            }
        }
        _ => {
            // Northern light, in a jar.
            m.mat = MAT_LAMP;
            for (k, c) in [[0.10, 0.75, 0.42], [0.12, 0.55, 0.62], [0.42, 0.22, 0.62]]
                .into_iter()
                .enumerate()
            {
                let f = k as f32;
                for i in 0..9 {
                    let at = |i: usize, y: f32| {
                        let a = i as f32 * 0.42 + f * 2.1;
                        [0.095 * a.cos(), y + 0.03 * (a * 1.7).sin(), 0.095 * a.sin()]
                    };
                    let (y0, y1) = (-0.2 + 0.07 * f, 0.04 + 0.05 * f);
                    let c = scale(c, 0.55 + 0.45 * (i as f32 * 1.1).sin().abs());
                    m.sheet(&[at(i, y0), at(i + 1, y0), at(i + 1, y1), at(i, y1)], c);
                }
            }
            m.mat = MAT_GLOSS;
            // (The glass is its ribs and rims: nothing here can be seen through.)
            let glass = [0.34, 0.50, 0.52];
            for i in 0..8 {
                m.cord(
                    &[
                        round(i, 8, 0.15, -0.27),
                        round(i, 8, 0.165, -0.1),
                        round(i, 8, 0.16, 0.12),
                        round(i, 8, 0.1, 0.21),
                    ],
                    0.007,
                    glass,
                );
            }
            m.lathe(
                [0.0, -0.3, 0.0],
                &[(0.0, 0.0), (0.15, 0.0), (0.158, 0.03), (0.0, 0.04)],
                16,
                glass,
            );
            m.torus([0.0, 0.21, 0.0], UP, 0.1, 0.014, 16, 5, glass);
            m.mat = MAT_MATT;
            m.tube([0.0, 0.2, 0.0], [0.0, 0.29, 0.0], 0.088, 0.1, 12, PALE);
            m.disc([0.0, 0.29, 0.0], 0.1, UP, 12, scale(PALE, 1.15));
            m.torus([0.0, 0.225, 0.0], UP, 0.108, 0.01, 14, 4, RED);
        }
    }
    m
}

/// See [`THINGS`].
fn thing(k: usize) -> Mesh {
    let mut m = Mesh {
        mat: MAT_MATT,
        ..Default::default()
    };
    let m = &mut m;
    let gloss = |m: &mut Mesh| m.mat = MAT_GLOSS;
    match THINGS[k] {
        "oil" => {
            gloss(m);
            m.lathe(
                [0.0, -0.27, 0.0],
                &[
                    (0.0, 0.0),
                    (0.17, 0.0),
                    (0.19, 0.08),
                    (0.17, 0.22),
                    (0.05, 0.31),
                    (0.045, 0.42),
                    (0.07, 0.45),
                ],
                16,
                [0.62, 0.30, 0.04],
            );
            m.torus([0.0, 0.05, 0.0], UP, 0.055, 0.014, 12, 5, BRASS);
            m.mat = MAT_MATT;
            m.tube([0.0, 0.16, 0.0], [0.0, 0.26, 0.0], 0.045, 0.055, 9, PALE);
        }
        "flare" => {
            for y in [-0.2f32, 0.18] {
                m.torus([0.0, y, 0.0], UP, 0.105, 0.012, 14, 5, RED);
            }
            m.tube([0.0, -0.22, 0.0], [0.0, 0.2, 0.0], 0.1, 0.1, 12, CREAM);
            m.tube([0.0, 0.2, 0.0], [0.0, 0.34, 0.0], 0.115, 0.0, 12, RED);
            m.tube([0.07, -0.42, 0.0], [0.09, 0.05, 0.0], 0.011, 0.011, 5, WOOD);
            m.cord(
                &[
                    [0.0, -0.22, 0.0],
                    [-0.04, -0.29, 0.02],
                    [-0.02, -0.35, 0.03],
                ],
                0.008,
                INK,
            );
        }
        "gust" => {
            gloss(m);
            let c = [0.33, 0.50, 0.58];
            for i in 0..9 {
                m.cord(
                    &[
                        round(i, 9, 0.08, -0.27),
                        round(i, 9, 0.18, -0.12),
                        round(i, 9, 0.16, 0.04),
                        round(i, 9, 0.05, 0.15),
                        round(i, 9, 0.05, 0.25),
                    ],
                    0.007,
                    c,
                );
            }
            m.lathe(
                [0.0, -0.29, 0.0],
                &[(0.0, 0.0), (0.1, 0.0), (0.1, 0.03), (0.0, 0.04)],
                14,
                c,
            );
            m.mat = MAT_LAMP;
            let turn: Vec<V3> = (0..26)
                .map(|i| {
                    let (t, a) = (i as f32 / 25.0, i as f32 * 0.62);
                    let r = 0.03 + 0.1 * t * (1.25 - t);
                    [r * a.cos(), -0.24 + 0.36 * t, r * a.sin()]
                })
                .collect();
            m.cord(&turn, 0.012, [0.62, 0.80, 0.86]);
            m.mat = MAT_MATT;
            m.tube([0.0, 0.2, 0.0], [0.0, 0.31, 0.0], 0.05, 0.06, 9, PALE);
        }
        "needle" => {
            m.cord(&[[0.0, 0.36, 0.0], [0.0, 0.02, 0.0]], 0.007, RED);
            m.tube([0.0, 0.0, 0.0], [0.32, -0.12, 0.0], 0.022, 0.003, 6, STRAW);
            m.tube(
                [0.0, 0.0, 0.0],
                [-0.27, 0.1, 0.0],
                0.022,
                0.017,
                6,
                scale(STRAW, 1.2),
            );
            m.torus(
                [0.0, 0.0, 0.0],
                norm([1.0, -0.37, 0.0]),
                0.03,
                0.01,
                9,
                5,
                RED,
            );
            leaf(m, [-0.25, 0.09, 0.0], [-0.36, 0.2, 0.0], 0.04, CREAM);
            leaf(m, [-0.25, 0.09, 0.0], [-0.38, 0.09, 0.0], 0.04, CREAM);
        }
        "cake" => {
            m.lathe(
                [0.0, -0.12, 0.0],
                &[
                    (0.0, 0.0),
                    (0.2, 0.0),
                    (0.24, 0.1),
                    (0.22, 0.17),
                    (0.0, 0.2),
                ],
                14,
                [0.50, 0.27, 0.08],
            );
            gloss(m);
            m.ellipsoid_in(
                [0.0, 0.055, 0.0],
                UPRIGHT,
                [0.205, 0.035, 0.205],
                6,
                14,
                [0.72, 0.38, 0.06],
            );
            m.mat = MAT_MATT;
            for i in 0..5 {
                let d = round(i, 5, 0.06, 0.1);
                m.ellipsoid_in(d, UPRIGHT, [0.045, 0.012, 0.045], 4, 7, [0.76, 0.69, 0.36]);
            }
            m.ball([0.0, 0.11, 0.0], 0.026, STRAW);
        }
        "pin" => {
            let mut f = Mesh {
                mat: MAT_MATT,
                ..Default::default()
            };
            feather(&mut f, 0.58, [0.50, 0.36, 0.21], [0.14, 0.085, 0.045]);
            f.set(m, [-0.06, -0.24, 0.0], 0.0, 1.0);
            gloss(m);
            m.tube(
                [-0.26, -0.24, 0.03],
                [0.2, -0.05, 0.05],
                0.013,
                0.003,
                6,
                SILVER,
            );
            m.ball([-0.26, -0.24, 0.03], 0.034, GOLD);
        }
        "whistle" => {
            m.egg([0.0, -0.05, 0.0], [0.15, 0.2, 0.15], [0.42, 0.22, 0.06]);
            m.lathe(
                [0.0, 0.04, 0.0],
                &[(0.175, 0.0), (0.16, 0.08), (0.06, 0.15), (0.0, 0.16)],
                14,
                [0.18, 0.11, 0.05],
            );
            m.ellipsoid_in([0.0, 0.0, 0.14], UPRIGHT, [0.05, 0.03, 0.02], 5, 9, INK);
            m.cord(
                &[
                    [0.0, 0.19, 0.0],
                    [0.07, 0.29, 0.0],
                    [0.0, 0.35, 0.0],
                    [-0.07, 0.29, 0.0],
                    [0.0, 0.19, 0.0],
                ],
                0.013,
                GREEN,
            );
        }
        "cord" => {
            for i in 0..5 {
                let y = -0.12 + 0.06 * i as f32;
                let c = if i % 2 == 0 {
                    [0.52, 0.62, 0.68]
                } else {
                    [0.36, 0.46, 0.56]
                };
                m.torus(
                    [0.0, y, 0.0],
                    norm([0.12, 1.0, 0.05 * i as f32]),
                    0.2,
                    0.034,
                    20,
                    6,
                    c,
                );
            }
            flower(
                m,
                [0.17, 0.2, 0.12],
                8,
                0.09,
                [0.78, 0.78, 0.72],
                [0.62, 0.48, 0.12],
            );
        }
        "glasseye" => {
            gloss(m);
            m.ball(O, 0.19, [0.12, 0.42, 0.38]);
            m.ellipsoid_in(
                [0.0, 0.0, 0.13],
                UPRIGHT,
                [0.12, 0.12, 0.075],
                6,
                14,
                [0.70, 0.74, 0.70],
            );
            m.ellipsoid_in([0.0, 0.0, 0.18], UPRIGHT, [0.05, 0.05, 0.035], 5, 10, INK);
            m.torus(O, [0.0, 0.0, 1.0], 0.2, 0.022, 20, 6, BRASS);
            m.torus([0.0, 0.25, 0.0], [0.0, 0.0, 1.0], 0.04, 0.012, 10, 5, BRASS);
        }
        "button" => {
            gloss(m);
            m.ellipsoid_in(O, UPRIGHT, [0.23, 0.23, 0.07], 8, 18, [0.80, 0.34, 0.03]);
            m.torus(
                [0.0, 0.0, 0.03],
                [0.0, 0.0, 1.0],
                0.17,
                0.02,
                18,
                5,
                [0.90, 0.46, 0.06],
            );
            for (x, y) in [(-0.05, -0.05), (0.05, -0.05), (0.05, 0.05), (-0.05, 0.05)] {
                m.ellipsoid_in(
                    [x, y, 0.065],
                    UPRIGHT,
                    [0.024, 0.024, 0.012],
                    4,
                    8,
                    [0.16, 0.05, 0.01],
                );
            }
        }
        "hook" => {
            gloss(m);
            let at = |i: usize| {
                let a = i as f32 * 0.36 - 1.75;
                [0.17 * a.cos() - 0.02, 0.17 * a.sin() - 0.08, 0.0]
            };
            for i in 0..12 {
                let r = |i: usize| 0.014 + 0.036 * (i as f32 / 12.0 * PI).sin().max(0.0);
                m.tube(at(i), at(i + 1), r(i), r(i + 1), 8, [0.13, 0.42, 0.25]);
            }
            m.mat = MAT_MATT;
            m.cord(
                &[
                    at(12),
                    [-0.12, 0.2, 0.0],
                    [0.0, 0.34, 0.0],
                    [0.1, 0.2, 0.0],
                    at(12),
                ],
                0.012,
                RED,
            );
        }
        "clasp" => {
            gloss(m);
            for i in 0..6 {
                let (s, c) = (i as f32 / 6.0 * TAU).sin_cos();
                m.tube(
                    O,
                    [0.27 * s, 0.27 * c, 0.0],
                    0.06,
                    0.004,
                    4,
                    [0.12, 0.125, 0.16],
                );
            }
            m.ball(O, 0.08, [0.10, 0.10, 0.13]);
            m.mat = MAT_LAMP;
            m.ball([0.0, 0.0, 0.06], 0.035, [1.0, 0.55, 0.16]);
        }
        "keep_vale" => {
            // A miller's thumb of brass, on a cord.
            gloss(m);
            m.egg([0.0, -0.05, 0.0], [0.1, 0.2, 0.085], BRASS);
            m.ellipsoid_in(
                [0.0, 0.03, 0.07],
                UPRIGHT,
                [0.06, 0.085, 0.03],
                6,
                10,
                scale(GOLD, 1.1),
            );
            m.lathe(
                [0.0, -0.3, 0.0],
                &[(0.0, 0.0), (0.1, 0.0), (0.105, 0.12), (0.09, 0.14)],
                14,
                scale(BRASS, 0.7),
            );
            m.mat = MAT_MATT;
            m.torus([0.0, 0.22, 0.0], [0.0, 0.0, 1.0], 0.07, 0.014, 12, 5, RED);
        }
        "keep_lake" => {
            m.tube([-0.2, -0.36, 0.0], [-0.2, 0.36, 0.0], 0.014, 0.012, 6, WOOD);
            for i in 0..5 {
                let x = |i: usize| -0.19 + 0.1 * i as f32;
                let w = |i: usize| 0.15 * (1.0 - i as f32 / 5.4);
                let z = |i: usize| 0.035 * (i as f32 * 1.4).sin();
                let c = if i % 2 == 0 {
                    [0.72, 0.74, 0.74]
                } else {
                    [0.12, 0.30, 0.42]
                };
                m.sheet(
                    &[
                        [x(i), 0.18 - w(i), z(i)],
                        [x(i + 1), 0.18 - w(i + 1), z(i + 1)],
                        [x(i + 1), 0.18 + w(i + 1), z(i + 1)],
                        [x(i), 0.18 + w(i), z(i)],
                    ],
                    c,
                );
            }
        }
        "keep_pass" => {
            m.cord(
                &[
                    [0.0, -0.4, 0.0],
                    [0.0, 0.2, 0.0],
                    [0.04, 0.32, 0.0],
                    [0.13, 0.36, 0.0],
                    [0.2, 0.28, 0.0],
                    [0.17, 0.2, 0.0],
                ],
                0.022,
                PALE,
            );
            for y in [0.02, 0.07] {
                m.torus([0.0, y, 0.0], UP, 0.028, 0.012, 10, 5, RED);
            }
            m.cord(&[[0.0, 0.05, 0.02], [0.09, 0.0, 0.03]], 0.006, RED);
            flower(
                m,
                [0.1, -0.01, 0.05],
                8,
                0.07,
                [0.78, 0.78, 0.72],
                [0.62, 0.48, 0.12],
            );
        }
        "keep_coast" => {
            gloss(m);
            m.lathe(
                [0.0, -0.25, 0.0],
                &[
                    (0.0, 0.0),
                    (0.19, 0.0),
                    (0.19, 0.05),
                    (0.07, 0.1),
                    (0.07, 0.2),
                    (0.12, 0.22),
                    (0.12, 0.26),
                    (0.0, 0.27),
                ],
                16,
                BRASS,
            );
            m.mat = MAT_MATT;
            m.tube([0.0, 0.0, 0.0], [0.0, 0.1, 0.0], 0.03, 0.028, 7, CREAM);
            m.mat = MAT_LAMP;
            m.egg([0.0, 0.18, 0.0], [0.055, 0.12, 0.055], [1.0, 0.60, 0.16]);
        }
        "keep_sakura" => {
            gloss(m);
            m.torus([0.0, 0.26, 0.0], UP, 0.1, 0.014, 16, 5, GOLD);
            m.mat = MAT_MATT;
            for i in 0..6 {
                let d = round(i, 6, 0.1, 0.26);
                let c = lerp([0.80, 0.40, 0.48], CREAM, (i % 3) as f32 / 2.0);
                let side = round(i * 4 + 6, 24, 0.045, 0.0);
                let at = |t: f32| {
                    add(
                        d,
                        [
                            0.13 * (t * 3.0 + i as f32).sin() * t,
                            -0.6 * t,
                            0.07 * t * (i as f32).cos(),
                        ],
                    )
                };
                for k in 0..5 {
                    let (a, b) = (at(k as f32 / 5.0), at((k + 1) as f32 / 5.0));
                    m.sheet(&[sub(a, side), add(a, side), add(b, side), sub(b, side)], c);
                }
            }
        }
        _ => {
            // A reindeer's bell, on a collar of woven red.
            gloss(m);
            bell(m, 0.16, 0.24, SILVER);
            m.mat = MAT_MATT;
            m.torus([0.0, 0.17, 0.0], [0.0, 0.0, 1.0], 0.15, 0.03, 18, 6, RED);
            for i in 0..9 {
                let (s, c) = (i as f32 / 9.0 * TAU).sin_cos();
                m.ball([0.15 * c, 0.17 + 0.15 * s, 0.028], 0.013, CREAM);
            }
        }
    }
    std::mem::take(m)
}

fn bell(m: &mut Mesh, r: f32, h: f32, c: V3) {
    let o = [
        (0.88, 0.05),
        (1.0, 0.0),
        (0.92, 0.12),
        (0.68, 0.45),
        (0.58, 0.8),
        (0.4, 0.97),
        (0.0, 1.0),
    ];
    let o: Vec<_> = o.iter().map(|(x, y)| (x * r, y * h - 0.2)).collect();
    m.lathe(O, &o, 16, c);
    m.torus(
        [0.0, 0.3 * h - 0.2, 0.0],
        UP,
        0.81 * r,
        0.011,
        16,
        5,
        scale(c, 1.4),
    );
    m.tube(
        [0.0, 0.5 * h - 0.2, 0.0],
        [0.0, -0.23, 0.0],
        0.012,
        0.012,
        5,
        IRON,
    );
    m.ball([0.0, -0.23, 0.0], 0.036, IRON);
}

/// A chest at the ground, `grand` 0 to 2, its lid `open` 0 to 1.
fn chest(m: &mut Mesh, grand: usize, open: f32) {
    let (wood, band, w) = [
        (WOOD, scale(IRON, 0.9), 0.5),
        ([0.27, 0.12, 0.05], BRASS, 0.58),
        ([0.045, 0.05, 0.12], GOLD, 0.68),
    ][grand.min(2)];
    let (d, h) = (w * 0.62, w * 0.66);
    m.mat = MAT_MATT;
    // The box: planks, a floor, and what shines in it.
    for k in 0..3 {
        let (y0, y1) = (h * k as f32 / 3.0, h * (k + 1) as f32 / 3.0 - 0.012);
        let c = scale(wood, [0.9, 1.1, 1.0][k]);
        let t = 0.05;
        m.cuboid([-w, y0, d - t], [w, y1, d], c);
        m.cuboid([-w, y0, -d], [w, y1, t - d], c);
        m.cuboid([-w, y0, t - d], [t - w, y1, d - t], c);
        m.cuboid([w - t, y0, t - d], [w, y1, d - t], c);
    }
    m.cuboid(
        [-w + 0.05, 0.0, 0.05 - d],
        [w - 0.05, h * 0.55, d - 0.05],
        scale(wood, 0.35),
    );
    if open > 0.05 {
        m.mat = MAT_LAMP;
        for k in 0..18 {
            let f = k as f32;
            let p = [
                (w - 0.14) * (f * 2.4).sin(),
                h * 0.56,
                (d - 0.12) * (f * 3.7).cos(),
            ];
            m.ellipsoid_in(
                p,
                UPRIGHT,
                [0.07, 0.035, 0.07],
                4,
                7,
                scale([1.0, 0.62, 0.18], open * (0.45 + 0.3 * (f * 1.9).sin())),
            );
        }
    }
    // Lid: a barrel top, turned about the back edge.
    m.mat = MAT_MATT;
    let (s, c) = (open * 1.9).sin_cos();
    let lid = |x: f32, a: f32, r: f32| {
        let (y, z) = (r * a.sin() * 0.72, d + r * a.cos());
        [x, h + y * c + z * s, -d + z * c - y * s]
    };
    const N: usize = 8;
    let mut hoop = |x0: f32, x1: f32, r: f32, col: V3| {
        for i in 0..N {
            let (a, b) = (PI * i as f32 / N as f32, PI * (i + 1) as f32 / N as f32);
            let c = scale(col, if i % 2 == 0 { 1.0 } else { 0.88 });
            m.quad(
                lid(x0, a, r),
                lid(x1, a, r),
                lid(x1, b, r),
                lid(x0, b, r),
                c,
            );
        }
        for x in [x0, x1] {
            let p: Vec<V3> = (0..=N)
                .map(|i| lid(x, PI * i as f32 / N as f32, r))
                .collect();
            m.sheet(&p, scale(col, 0.8));
        }
    };
    hoop(-w, w, d, wood);
    for x in [-w * 0.66, w * 0.66] {
        hoop(x - 0.045, x + 0.045, d + 0.018, band);
    }
    m.mat = MAT_GLOSS;
    for x in [-w * 0.66, w * 0.66] {
        for z in [d, -d] {
            m.cuboid(
                [x - 0.045, 0.0, z - 0.018],
                [x + 0.045, h - 0.01, z + 0.018],
                band,
            );
        }
    }
    for x in [-w, w] {
        for z in [-d, d] {
            m.cuboid(
                [x - 0.03, -0.02, z - 0.03],
                [x + 0.03, 0.12, z + 0.03],
                band,
            );
        }
        m.torus(
            [x * 1.04, h * 0.6, 0.0],
            [1.0, 0.0, 0.0],
            0.075,
            0.016,
            10,
            5,
            band,
        );
    }
    // The lock hangs from the lid.
    let q = lid(0.0, 0.05, d + 0.03);
    m.egg(
        sub(q, [0.0, 0.06 * (1.0 - open), 0.0]),
        [0.075, 0.09, 0.035],
        band,
    );
    if grand == 2 {
        m.mat = MAT_LAMP;
        m.ball(
            add(q, [0.0, -0.06 * (1.0 - open), 0.035]),
            0.03,
            [0.15, 0.62, 0.90],
        );
    }
    m.mat = MAT_MATT;
}

fn mound(m: &mut Mesh) {
    m.mat = MAT_MATT;
    m.egg([0.0, -0.05, 0.0], [0.75, 0.2, 0.6], [0.13, 0.085, 0.05]);
    for i in 0..9 {
        let p = round(i, 9, 0.62 + 0.12 * (i % 3) as f32, 0.02);
        m.ellipsoid_in(p, UPRIGHT, [0.1, 0.07, 0.09], 4, 6, [0.16, 0.105, 0.06]);
    }
    // Two crossed sticks, as whoever buried it left them.
    for s in [-1.0, 1.0] {
        m.tube(
            [-0.3 * s, 0.1, 0.05],
            [0.3 * s, 0.42, -0.02 * s],
            0.025,
            0.018,
            5,
            PALE,
        );
    }
}

thread_local! {
    static MODELS: RefCell<HashMap<Find, Rc<Mesh>>> = RefCell::default();
}

/// The model of `what`, made the first time it is asked for.
pub fn model(what: Find) -> Rc<Mesh> {
    MODELS.with(|all| {
        let mut all = all.borrow_mut();
        let made = all.entry(what).or_insert_with(|| {
            Rc::new(match what {
                Find::Material(l, k) => material(l, k),
                Find::Treasure(l, k) => treasure(l, k),
                Find::Thing(k) => thing(k),
                Find::Chest(grand) => {
                    let mut m = Mesh::default();
                    chest(&mut m, grand, 0.0);
                    m
                }
                Find::Candle => {
                    let mut m = Mesh::default();
                    candle(&mut m);
                    m
                }
                Find::Shelf(lit) => {
                    let mut m = Mesh::default();
                    shelf(&mut m, lit);
                    m
                }
                Find::Mound => {
                    let mut m = Mesh::default();
                    mound(&mut m);
                    m
                }
            })
        });
        made.clone()
    })
}

/// Where each treasure stands on the shelf, from its foot, the front to +z.
pub const SHELF: [V3; TREASURES] = [
    [-0.58, 1.31, 0.02],
    [0.0, 1.31, 0.02],
    [0.58, 1.31, 0.02],
    [-0.58, 0.72, 0.04],
    [0.0, 0.72, 0.04],
    [0.58, 0.72, 0.04],
];

/// How large `what` is made to be `tall` high and `wide` round at most, and
/// where its foot is.
pub fn fits(what: Find, tall: f32, wide: f32) -> (f32, f32) {
    let m = model(what);
    let (mut lo, mut hi, mut r) = (f32::MAX, f32::MIN, 0.0f32);
    for v in m.v.chunks_exact(VERTEX_STRIDE) {
        (lo, hi) = (lo.min(v[1]), hi.max(v[1]));
        r = r.max(v[0].hypot(v[2]));
    }
    ((tall / (hi - lo)).min(0.5 * wide / r), lo)
}

/// An open cupboard under a little roof, two boards of three places.
fn shelf(m: &mut Mesh, lit: bool) {
    let oak = [0.27, 0.165, 0.085];
    let shade = |k: usize| scale(oak, 0.84 + 0.3 * ((k * 37 + 11) % 17) as f32 / 16.0);
    m.mat = MAT_MATT;
    for x in [-0.96f32, 0.96] {
        for z in [-0.24f32, 0.24] {
            m.cuboid(
                [x - 0.05, -0.4, z - 0.05],
                [x + 0.05, 1.98, z + 0.05],
                shade(4),
            );
        }
        m.cuboid([x - 0.025, 0.3, -0.19], [x + 0.025, 1.98, 0.19], shade(9));
    }
    // Boards behind, a little lighter within so that what stands there shows.
    for k in 0..7 {
        let x = -0.91 + 0.26 * k as f32;
        let c = scale(shade(k * 5 + 2), 1.35);
        m.cuboid([x, 0.3, -0.25], [x + 0.25, 1.98, -0.21], c);
    }
    for (k, y) in [0.3f32, 0.68, 1.27].into_iter().enumerate() {
        m.cuboid(
            [-0.93, y, -0.21],
            [0.93, y + 0.04, 0.27],
            scale(shade(k * 3), 1.2),
        );
        m.cuboid(
            [-0.93, y - 0.05, 0.27],
            [0.93, y + 0.05, 0.295],
            shade(k * 7 + 1),
        );
    }
    // Two doors to the cupboard under it.
    for (k, x) in [-0.9f32, 0.02].into_iter().enumerate() {
        m.cuboid([x, 0.34, 0.2], [x + 0.88, 0.63, 0.235], shade(k * 9 + 3));
        m.ball(
            [if k == 0 { -0.08 } else { 0.08 }, 0.49, 0.25],
            0.022,
            [0.46, 0.27, 0.07],
        );
    }
    // The roof, in three courses of shingles to a side.
    for side in [-1.0f32, 1.0] {
        for row in 0..3 {
            let (a, b) = (row as f32 / 3.0, (row + 1) as f32 / 3.0 + 0.05);
            let at = |t: f32, up: f32| [2.36 - 0.36 * t + up, side * 0.5 * t];
            for k in 0..10 {
                let x = -1.2 + 0.24 * k as f32;
                let c = scale(
                    [0.17, 0.125, 0.09],
                    0.75 + 0.5 * ((k * 7 + row * 5) % 9) as f32 / 9.0,
                );
                let ([y0, z0], [y1, z1]) = (at(a, 0.0), at(b, 0.03));
                m.sheet(
                    &[
                        [x, y0, z0],
                        [x + 0.23, y0, z0],
                        [x + 0.23, y1, z1],
                        [x, y1, z1],
                    ],
                    c,
                );
            }
        }
    }
    for x in [-0.98f32, 0.98] {
        m.sheet(
            &[[x, 1.96, -0.46], [x, 1.96, 0.46], [x, 2.33, 0.0]],
            shade(6),
        );
    }
    m.tube(
        [-1.22, 2.37, 0.0],
        [1.22, 2.37, 0.0],
        0.035,
        0.035,
        5,
        shade(1),
    );
    // A lantern under the eaves, lit from the first thing set out.
    m.mat = MAT_GLOSS;
    let brass = [0.46, 0.27, 0.07];
    m.tube([0.0, 2.12, 0.42], [0.0, 2.02, 0.42], 0.006, 0.006, 4, brass);
    m.lathe(
        [0.0, 1.8, 0.42],
        &[(0.0, 0.24), (0.075, 0.19), (0.08, 0.17)],
        6,
        brass,
    );
    m.lathe(
        [0.0, 1.8, 0.42],
        &[(0.07, 0.02), (0.07, 0.0), (0.0, 0.0)],
        6,
        brass,
    );
    let glass = if lit {
        [1.0, 0.56, 0.19]
    } else {
        [0.05, 0.06, 0.08]
    };
    m.mat = if lit { MAT_LAMP } else { MAT_GLOSS };
    m.lathe([0.0, 1.8, 0.42], &[(0.05, 0.02), (0.06, 0.17)], 6, glass);
    m.mat = MAT_MATT;
}

/// A candle on a worn stone, a metre high in all.
fn candle(m: &mut Mesh) {
    m.mat = MAT_MATT;
    let stone = [0.30, 0.31, 0.34];
    let foot = [(0.30, -0.4), (0.27, 0.10), (0.20, 0.20), (0.165, 0.52)];
    m.lathe([0.0; 3], &foot, 9, scale(stone, 0.85));
    let head = [(0.165, 0.52), (0.25, 0.60), (0.26, 0.68), (0.0, 0.70)];
    m.lathe([0.0; 3], &head, 9, stone);
    let wax = [0.86, 0.78, 0.60];
    let stub = [(0.115, 0.69), (0.085, 0.73), (0.075, 0.96), (0.0, 0.94)];
    m.lathe([0.0; 3], &stub, 9, wax);
    for k in 0..4 {
        // What ran down it.
        let a = k as f32 * 1.7 + 0.4;
        let at = [
            0.078 * a.cos(),
            0.80 + 0.03 * (k % 3) as f32,
            0.078 * a.sin(),
        ];
        m.egg(at, [0.018, 0.09, 0.018], scale(wax, 0.96));
    }
    m.tube(
        [0.0, 0.93, 0.0],
        [0.01, 1.02, 0.0],
        0.008,
        0.006,
        4,
        [0.04; 3],
    );
}

/// A chest, its lid `open` 0 to 1.
pub fn chest_at(m: &mut Mesh, at: V3, yaw: f32, grand: usize, open: f32) {
    let mut c = Mesh::default();
    chest(&mut c, grand, open);
    c.set(m, at, yaw, 1.0);
}

/// A few planks to float a chest on.
pub fn raft(m: &mut Mesh, p: V3, yaw: f32) {
    let mut r = Mesh::default();
    for k in -3..=3 {
        let z = k as f32 * 0.3;
        let half = 1.15 + 0.1 * (k as f32 * 2.3).sin();
        let c = scale([0.23, 0.13, 0.06], 0.9 + 0.06 * (k & 1) as f32);
        r.tube([-half, 0.0, z], [half, 0.0, z], 0.14, 0.14, 7, c);
    }
    r.set(m, p, yaw, 1.0);
}

/// The light that hangs over a thing worth going to: a few sparks turning.
pub fn glint(m: &mut Mesh, p: V3, r: f32, t: f32, c: V3) {
    m.mat = MAT_LAMP;
    for k in 0..3 {
        let a = t * 1.3 + k as f32 * TAU / 3.0;
        let y = 0.12 * (t * 1.9 + k as f32 * 2.1).sin();
        props::speck(m, add(p, [r * a.cos(), y, r * a.sin()]), 0.035, c);
    }
    m.mat = MAT_MATT;
}

/// How bright and what colour the light of a thing is, by how rare: found
/// everywhere, found here and there, seldom, and once.
pub const GLINTS: [V3; 4] = [
    [0.75, 0.52, 0.20],
    [0.24, 0.62, 0.80],
    [0.95, 0.42, 0.50],
    [1.0, 0.66, 0.22],
];

/// A treasure where it waits: turning slowly in a ring of light.
pub fn shown(m: &mut Mesh, what: Find, p: V3, t: f32) {
    let y = 0.08 * (t * 1.2).sin();
    model(what).set(m, add(p, [0.0, y, 0.0]), t * 0.7, 1.25);
    m.mat = MAT_LAMP;
    m.torus(
        add(p, [0.0, -0.62, 0.0]),
        UP,
        0.5,
        0.012,
        24,
        4,
        scale(GLINTS[3], 0.8),
    );
    glint(m, p, 0.62, t, GLINTS[3]);
}

/// A picture of `what`, `side` points across: red, green, blue and how
/// solid, a byte each. Drawn at twice the size and brought down.
pub fn picture(what: Find, side: usize) -> Vec<u8> {
    let m = model(what);
    let n = side * 2;
    let (yaw, tilt) = match what {
        Find::Treasure(..) | Find::Thing(_) => (-0.42f32, 0.22f32),
        _ => (-0.6, 0.5),
    };
    let ((ys, yc), (ts, tc)) = (yaw.sin_cos(), tilt.sin_cos());
    // Turned to the one who looks: right, up, and towards them.
    let turn = |v: &[f32]| {
        let (x, z) = (v[0] * yc + v[2] * ys, v[2] * yc - v[0] * ys);
        [x, v[1] * tc - z * ts, z * tc + v[1] * ts]
    };
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for v in m.v.chunks_exact(VERTEX_STRIDE) {
        let p = turn(v);
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let size = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(0.01);
    let k = n as f32 * 0.9 / size;
    let mid = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let mut depth = vec![f32::MIN; n * n];
    let mut col = vec![[0.0f32; 3]; n * n];
    let light = norm([-0.5, 0.75, 0.62]);
    for t in m.v.chunks_exact(3 * VERTEX_STRIDE) {
        let v = |i: usize| &t[i * VERTEX_STRIDE..];
        let p: [V3; 3] = std::array::from_fn(|i| {
            let q = turn(v(i));
            let h = n as f32 / 2.0;
            [h + (q[0] - mid[0]) * k, h - (q[1] - mid[1]) * k, q[2]]
        });
        let area =
            (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
        if area.abs() < 1e-6 {
            continue;
        }
        let range = |a: usize| {
            let (lo, hi) = (
                p[0][a].min(p[1][a]).min(p[2][a]),
                p[0][a].max(p[1][a]).max(p[2][a]),
            );
            (
                lo.floor().max(0.0) as usize,
                (hi.ceil().max(0.0) as usize).min(n - 1),
            )
        };
        let ((x0, x1), (y0, y1)) = (range(0), range(1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let side = |a: V3, b: V3| {
                    ((b[0] - a[0]) * (fy - a[1]) - (fx - a[0]) * (b[1] - a[1])) / area
                };
                let w = [side(p[1], p[2]), side(p[2], p[0]), side(p[0], p[1])];
                if w.iter().any(|w| *w < -1e-4) {
                    continue;
                }
                let mix = |f: &dyn Fn(usize) -> f32| w[0] * f(0) + w[1] * f(1) + w[2] * f(2);
                let z = mix(&|i| p[i][2]);
                let at = y * n + x;
                if z <= depth[at] {
                    continue;
                }
                depth[at] = z;
                let nor = turn(&[mix(&|i| v(i)[3]), mix(&|i| v(i)[4]), mix(&|i| v(i)[5])]);
                let nor = norm(nor);
                let mat = v(0)[9];
                let lit = if mat == MAT_LAMP {
                    1.1
                } else {
                    0.42 + 1.0 * dot(nor, light).max(0.0) + 0.16 * nor[1]
                };
                let shine = if mat == MAT_GLOSS {
                    let half = norm(add(light, [0.0, 0.0, 1.0]));
                    0.55 * dot(nor, half).max(0.0).powi(28)
                } else {
                    0.0
                };
                col[at] = std::array::from_fn(|c| mix(&|i| v(i)[6 + c]) * lit + shine);
            }
        }
    }
    let mut out = Vec::with_capacity(side * side * 4);
    for y in 0..side {
        for x in 0..side {
            let four = [0, 1, n, n + 1].map(|d| 2 * y * n + 2 * x + d);
            let on = four.iter().filter(|i| depth[**i] > f32::MIN).count();
            for c in 0..3 {
                let sum: f32 = four.iter().map(|i| col[*i][c]).sum();
                let v = (sum / on.max(1) as f32).clamp(0.0, 1.0).powf(1.0 / 2.2);
                out.push((v * 255.0) as u8);
            }
            out.push((on * 255 / 4) as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Find> {
        let mut all = vec![Find::Mound, Find::Candle];
        all.extend((0..3).map(Find::Chest));
        all.extend((0..THINGS.len()).map(Find::Thing));
        for l in 0..6 {
            all.extend((0..MATERIALS).map(|k| Find::Material(l, k)));
            all.extend((0..TREASURES).map(|k| Find::Treasure(l, k)));
        }
        all
    }

    #[test]
    fn every_find_has_a_model_and_a_picture() {
        for f in all() {
            let m = model(f);
            assert!(m.v.iter().all(|v| v.is_finite()), "{f:?}");
            let tris = m.v.len() / 3 / VERTEX_STRIDE;
            assert!((16..2600).contains(&tris), "{f:?} has {tris} triangles");
            for v in m.v.chunks(VERTEX_STRIDE) {
                assert!((len([v[3], v[4], v[5]]) - 1.0).abs() < 0.02, "{f:?}");
                assert!(v[..3].iter().all(|p| p.abs() < 1.2), "{f:?} is too big");
            }
            let solid = picture(f, 48).chunks(4).filter(|p| p[3] > 0).count();
            assert!(solid > 48 * 48 / 14, "{f:?}: {solid} points");
        }
    }

    /// One sheet with every picture, to look at.
    #[test]
    #[ignore]
    fn write_pictures() {
        const S: usize = 128;
        let all = all();
        let (w, h) = (12, all.len().div_ceil(12));
        let mut out = vec![0u8; w * h * S * S * 3];
        for (i, f) in all.iter().enumerate() {
            for (j, p) in picture(*f, S).chunks(4).enumerate() {
                let (x, y) = (i % w * S + j % S, i / w * S + j / S);
                for c in 0..3 {
                    let a = p[3] as u32;
                    let paper = [242, 229, 198][c];
                    out[(y * w * S + x) * 3 + c] =
                        ((p[c] as u32 * a + paper * (255 - a)) / 255) as u8;
                }
            }
            println!("{f:?}: {}", model(*f).v.len() / 30);
        }
        let mut file = format!("P6 {} {} 255\n", w * S, h * S).into_bytes();
        file.extend(out);
        std::fs::write(std::env::var("OUT").unwrap(), file).unwrap();
    }
}
