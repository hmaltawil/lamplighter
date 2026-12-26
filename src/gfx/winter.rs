//! What grows and lies in the Midwinter scenery: spruces bowed under snow,
//! bare birches white with frost, thickets, stalks and rune stones; the
//! reindeer; the ice on its fjord and the falls frozen on its crags. Its
//! houses are in `northern.rs`.
//!
//! The snow that lies on them is the shader's (`snow_on` in
//! `winter_shaders.rs`): it whitens whatever faces up. Trees, thickets and
//! stalks are one unit tall, like those in `mesh.rs`; the rest is in metres.

use super::math::*;
use super::mesh::{hued, noise3, rnd, sheet, tinted, Mesh, MAT_GLOSS, MAT_LEAF, MAT_MATT};
use super::mix3;
use std::f32::consts::{PI, TAU};

/// Snow where a model has it whichever way it faces: the shader's `SNOW`.
pub(super) const SNOW: V3 = [0.74, 0.79, 0.88];
const SPRUCE: V3 = [0.022, 0.05, 0.036];
const SPRUCE_BARK: V3 = [0.09, 0.062, 0.048];
const BIRCH_WHITE: V3 = [0.6, 0.58, 0.55];
const TWIG: V3 = [0.13, 0.082, 0.085];
const FROST: V3 = [0.58, 0.63, 0.72];
const STRAW: V3 = [0.34, 0.25, 0.125];
/// Grey rock with a little rust in it.
const ROCK: V3 = [0.13, 0.128, 0.135];
/// Ice, thin and thick.
const ICE: V3 = [0.5, 0.66, 0.76];
const ICE_DEEP: V3 = [0.13, 0.33, 0.45];

// ---- trees -----------------------------------------------------------------

/// A spruce: `tiers` of branches weighed down by the snow on them, `wide`
/// at the foot.
fn spruce_of(tiers: usize, tips: usize, wide: f32, seed: u32) -> Mesh {
    let mut m = Mesh::default();
    m.sweep(
        &[
            ([0.0, 0.0, 0.0], 0.034),
            ([0.0, 0.06, 0.0], 0.024),
            ([0.004, 0.4, 0.002], 0.016),
            ([0.0, 0.8, 0.0], 0.006),
        ],
        6,
        |_, _| SPRUCE_BARK,
    );
    m.mat = MAT_LEAF;
    for k in 0..tiers {
        let t = k as f32 / (tiers - 1) as f32;
        let q = |n: u32| rnd(seed, k as u32, n);
        let y0 = 0.1 + 0.8 * t.powf(0.94) + 0.014 * (q(1) - 0.5);
        let r = (wide * (1.0 - t).powf(0.86) + 0.026) * (0.86 + 0.26 * q(2));
        let y1 = if k + 1 == tiers {
            1.0
        } else {
            y0 + 0.92 / tiers as f32 + 0.06 + 0.45 * r
        };
        let a = q(6) * TAU;
        let off = 0.01 * (1.0 - t);
        m.whorl(
            y0,
            y1.min(1.0),
            r,
            tips,
            tinted(hued(SPRUCE, 0.3 * (q(3) - 0.5), 0.8 + 0.4 * t)),
            seed + 1 + k as u32,
            k as f32 * 2.399_963 + 0.3 * q(4),
            [a.cos() * off, a.sin() * off],
        );
    }
    // Every branch hangs: its tip lower than the tree it is part of would
    // hold it in summer.
    for v in m.v.chunks_mut(super::mesh::VERTEX_STRIDE) {
        if v[9] == MAT_LEAF {
            let out = v[0].hypot(v[2]);
            v[1] -= 0.75 * out * out * (0.4 + 0.6 * (1.0 - v[1]));
            v[1] = v[1].max(0.012);
        }
    }
    m
}

/// The common spruce, broad and bowed.
pub fn spruce() -> Mesh {
    spruce_of(13, 14, 0.27, 811)
}

/// The slender one of the high woods, a spire with hardly any width.
pub fn spire_spruce() -> Mesh {
    spruce_of(15, 12, 0.13, 853)
}

/// A birch without its leaves, every twig furred with frost.
pub fn winter_birch() -> Mesh {
    let mut m = Mesh::default();
    let trunk = [
        ([0.0f32, 0.0, 0.0], 0.026f32),
        ([0.008, 0.14, 0.004], 0.02),
        ([0.02, 0.38, 0.0], 0.016),
        ([0.012, 0.64, -0.008], 0.01),
        ([0.026, 0.92, 0.0], 0.003),
    ];
    m.sweep(&trunk, 6, |ring, side| match ring {
        0 => [0.12, 0.11, 0.1],
        _ if rnd(877, ring as u32, side as u32) < 0.22 => scale(BIRCH_WHITE, 0.3),
        _ => BIRCH_WHITE,
    });
    // The bark's dark flecks.
    for k in 0..12u32 {
        let q = |n: u32| rnd(881, k, n);
        let y = 0.08 + 0.55 * q(1);
        let (a, r) = (q(2) * TAU, 0.0215 - 0.017 * y);
        let c = [0.02 * (y * 2.6).min(1.0) + a.cos() * r, y, a.sin() * r];
        let side = [-a.sin(), 0.0, a.cos()];
        let (w, h) = (0.008, 0.0035 + 0.003 * q(3));
        m.facing(
            vec![
                add(c, add(scale(side, -w), [0.0, -h, 0.0])),
                add(c, add(scale(side, w), [0.0, -h * 0.4, 0.0])),
                add(c, add(scale(side, w), [0.0, h, 0.0])),
                add(c, add(scale(side, -w), [0.0, h * 0.4, 0.0])),
            ],
            [a.cos(), 0.0, a.sin()],
            [0.035, 0.03, 0.03],
        );
    }
    // Branches, up and then over; twigs hanging from all along them.
    for k in 0..15u32 {
        let q = |n: u32| rnd(883, k, n);
        let t = k as f32 / 14.0;
        let y = 0.24 + 0.6 * t;
        let a = k as f32 * 2.399_963 + q(1);
        let long = (0.27 - 0.17 * t) * (0.8 + 0.4 * q(2));
        let d = [a.cos(), 0.0, a.sin()];
        let from = [0.015, y, 0.0];
        let mid = add(from, add(scale(d, 0.55 * long), [0.0, 0.62 * long, 0.0]));
        let end = add(from, add(scale(d, long), [0.0, 0.78 * long, 0.0]));
        m.sweep(
            &[(from, 0.0058), (mid, 0.0036), (end, 0.0015)],
            3,
            |i, _| {
                if i == 0 {
                    BIRCH_WHITE
                } else {
                    scale(TWIG, 1.3)
                }
            },
        );
        m.mat = MAT_LEAF;
        for j in 0..9u32 {
            let p = |n: u32| rnd(887 + j, k, n);
            let u = 0.25 + 0.75 * (j as f32 + p(1)) / 9.0;
            let on = if u < 0.55 {
                add(from, scale(sub(mid, from), u / 0.55))
            } else {
                add(mid, scale(sub(end, mid), (u - 0.55) / 0.45))
            };
            let b = a + 2.4 * (p(2) - 0.5);
            let l = 0.075 + 0.075 * p(3);
            let hang = [
                b.cos() * l * 0.62,
                l * (0.2 - 0.9 * p(4)),
                b.sin() * l * 0.62,
            ];
            let tip = add(on, hang);
            let side = scale(norm(cross(hang, [0.13, 1.0, 0.21])), 0.0042);
            let n = norm([b.cos(), 0.55, b.sin()]);
            // Each a thin blade, with two smaller ones branching off it.
            for (f, s, turn) in [
                (0.0f32, 1.0f32, 0.0f32),
                (0.35, 0.62, 0.9),
                (0.55, 0.5, -0.9),
            ] {
                let foot = add(on, scale(hang, f));
                let (ts, tc) = turn.sin_cos();
                let way = [
                    (hang[0] * tc - hang[2] * ts) * s,
                    hang[1] * s,
                    (hang[0] * ts + hang[2] * tc) * s,
                ];
                let end = if f == 0.0 { tip } else { add(foot, way) };
                for (v, c) in [
                    (sub(foot, side), TWIG),
                    (add(foot, side), TWIG),
                    (end, FROST),
                ] {
                    m.push(v, n, c);
                }
            }
        }
        m.mat = MAT_MATT;
    }
    m
}

// ---- lower down --------------------------------------------------------------

/// A thicket the snow has drifted over: a white mound, red stems and a few
/// berries sticking out of it.
pub fn thicket() -> Mesh {
    let mut m = Mesh {
        mat: MAT_LEAF,
        ..Default::default()
    };
    sheet(
        &mut m,
        (12, 5),
        true,
        true,
        |i, j| {
            let (a, t) = (i as f32 / 12.0 * TAU, j as f32 / 5.0);
            let up = (t * PI / 2.0).sin();
            let r = 0.46 * (1.0 - up * up).max(0.0).sqrt() + 0.02;
            let k = 1.0 + 0.24 * noise3([a.cos() * 1.6, t * 2.0, a.sin() * 1.6], 5);
            [
                a.cos() * r * k,
                -0.08 + 0.58 * up * k,
                a.sin() * r * 0.86 * k,
            ]
        },
        |_, _, _, _| SNOW,
    );
    for k in 0..26u32 {
        let q = |n: u32| rnd(907, k, n);
        let a = q(1) * TAU;
        let r = 0.38 * q(2).sqrt();
        let foot = [a.cos() * r, 0.22, a.sin() * r];
        let lean = 0.1 + 0.3 * r + 0.12 * q(3);
        let top = [
            foot[0] + a.cos() * lean,
            0.62 + 0.38 * q(4) * (1.0 - r),
            foot[2] + a.sin() * lean,
        ];
        let side = [-a.sin() * 0.011, 0.0, a.cos() * 0.011];
        let n = norm([a.cos(), 0.1, a.sin()]);
        let stem = scale([0.19, 0.045, 0.04], 0.7 + 0.7 * q(5));
        for (v, c) in [
            (sub(foot, side), stem),
            (add(foot, side), stem),
            (top, FROST),
        ] {
            m.push(v, n, c);
        }
        if q(6) < 0.4 {
            m.mat = MAT_MATT;
            m.boulder(
                add(top, [0.0, -0.03, 0.0]),
                [0.02; 3],
                2,
                4,
                [0.42, 0.02, 0.025],
                910 + k,
            );
            m.mat = MAT_LEAF;
        }
    }
    m
}

/// Last summer's reeds and grasses, standing straw-pale out of the snow.
pub fn stalks() -> Mesh {
    let mut m = Mesh {
        mat: MAT_LEAF,
        ..Default::default()
    };
    for k in 0..22u32 {
        let q = |n: u32| rnd(919, k, n);
        let a = q(1) * TAU;
        let r = 0.3 * q(2).sqrt();
        let foot = [a.cos() * r, -0.03, a.sin() * r];
        let tall = 0.55 + 0.45 * q(3);
        let b = q(4) * TAU;
        let lean = 0.06 + 0.16 * q(5);
        let mid = [
            foot[0] + b.cos() * lean * 0.35,
            tall * 0.6,
            foot[2] + b.sin() * lean * 0.35,
        ];
        let top = [foot[0] + b.cos() * lean, tall, foot[2] + b.sin() * lean];
        let col = tinted(hued(STRAW, 0.6 * (q(6) - 0.5), 0.75 + 0.5 * q(7)));
        let side = [-b.sin() * 0.009, 0.0, b.cos() * 0.009];
        let n = [b.cos(), 0.0, b.sin()];
        m.facing(
            vec![
                sub(foot, side),
                add(foot, side),
                add(mid, scale(side, 0.8)),
                sub(mid, scale(side, 0.8)),
            ],
            n,
            col,
        );
        m.facing(
            vec![sub(mid, scale(side, 0.8)), add(mid, scale(side, 0.8)), top],
            n,
            col,
        );
        // Every second one keeps its head, heavy with frost.
        if k % 2 == 0 {
            let (w, h) = (0.026, 0.13);
            let base = sub(top, [0.0, h, 0.0]);
            for (dx, dz) in [(b.cos(), b.sin()), (-b.sin(), b.cos())] {
                let s = [dx * w, 0.0, dz * w];
                let c = mix3([0.3, 0.21, 0.12], FROST, 0.35);
                m.facing(
                    vec![
                        base,
                        add(add(base, s), [0.0, h * 0.4, 0.0]),
                        add(top, [b.cos() * 0.03, 0.02, b.sin() * 0.03]),
                        add(sub(base, s), [0.0, h * 0.4, 0.0]),
                    ],
                    [-dz, 0.2, dx],
                    c,
                );
            }
        }
    }
    m
}

/// A rune stone, taller than you: a slab set on end, a serpent cut round its
/// edge with the words in its back, and red still in the cuts.
pub fn rune_stone() -> Mesh {
    let mut m = Mesh::default();
    let (tall, wide, thick) = (2.7f32, 0.72f32, 0.21f32);
    // Its outline: straight sides, a rounded head a little to one side.
    let half = |t: f32| {
        wide * (1.0 - 0.16 * t)
            * (1.0 - ((t - 0.68).max(0.0) / 0.335).powi(3))
                .max(0.0)
                .sqrt()
    };
    let lean = |t: f32| 0.1 * t * t;
    let (nu, nv) = (20usize, 14usize);
    sheet(
        &mut m,
        (nu, nv),
        true,
        true,
        |i, j| {
            let t = j as f32 / nv as f32;
            let a = i as f32 / nu as f32 * TAU;
            // A squared-off round: flat faces, soft edges.
            let (c, s) = (a.cos(), a.sin());
            let p = |v: f32| v.signum() * v.abs().powf(0.36);
            let rough = 1.0 + 0.045 * noise3([c * 2.0, t * 7.0, s * 2.0], 9);
            [
                lean(t) + p(c) * half(t) * rough,
                -0.7 + (tall + 0.7) * t,
                p(s) * thick * rough * (half(t) / wide).max(0.0).powf(0.4),
            ]
        },
        |i, j, _, _| scale(ROCK, 1.05 + 0.5 * rnd(31, i as u32, j as u32)),
    );
    // What is cut in it, on both faces: laid a finger's breadth proud, or it
    // would flicker through the stone.
    let red = [0.27, 0.055, 0.035];
    for s in [1.0f32, -1.0] {
        let z = |t: f32| s * (thick * 1.05 * (half(t) / wide).powf(0.4) + 0.012);
        let strip = |m: &mut Mesh, a: [f32; 2], b: [f32; 2], w: f32| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy).max(1e-4);
            let (nx, ny) = (-dy / l * w, dx / l * w);
            let p = |x: f32, y: f32| {
                let t = ((y + 0.7) / (tall + 0.7)).clamp(0.0, 0.96);
                [x + lean(t), y, z(t)]
            };
            m.facing(
                vec![
                    p(a[0] - nx, a[1] - ny),
                    p(b[0] - nx, b[1] - ny),
                    p(b[0] + nx, b[1] + ny),
                    p(a[0] + nx, a[1] + ny),
                ],
                [0.0, 0.0, s],
                red,
            );
        };
        // The serpent's two sides, up one edge, over and down the other.
        for inset in [0.76f32, 0.5] {
            let n = 22;
            let at = |k: usize| {
                let u = k as f32 / n as f32 * PI;
                [
                    -u.cos() * wide * inset * 0.94,
                    0.5 + (tall - 1.02) * (u.sin()).powf(0.55) * (0.72 + 0.28 * inset / 0.76),
                ]
            };
            for k in 0..n {
                strip(&mut m, at(k), at(k + 1), 0.014);
            }
        }
        // Its runes, a stave and a twig or two each.
        for k in 0..17u32 {
            let u = (k as f32 + 0.8) / 17.6 * PI;
            let mid = |i: f32| {
                [
                    -u.cos() * wide * i * 0.94,
                    0.5 + (tall - 1.02) * u.sin().powf(0.55) * (0.72 + 0.28 * i / 0.76),
                ]
            };
            let (a, b) = (mid(0.54), mid(0.72));
            strip(&mut m, a, b, 0.012);
            let on = |f: f32| [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
            let (dx, dy) = ((b[1] - a[1]) * 0.45, -(b[0] - a[0]) * 0.45);
            for (n, f) in [(0u32, 0.75f32), (1, 0.42)] {
                if rnd(37, k, n) < 0.62 {
                    let p = on(f);
                    let k = if rnd(41, k, n) < 0.5 { 1.0 } else { -1.0 };
                    let q = [p[0] + dx * k, p[1] + dy * k - 0.03];
                    strip(&mut m, p, q, 0.01);
                }
            }
        }
        // A cross-shaped knot in the middle.
        for (a, b) in [
            ([-0.17f32, 1.05f32], [0.17f32, 1.39f32]),
            ([0.17, 1.05], [-0.17, 1.39]),
            ([-0.2, 1.22], [0.0, 1.42]),
            ([0.0, 1.42], [0.2, 1.22]),
            ([0.2, 1.22], [0.0, 1.02]),
            ([0.0, 1.02], [-0.2, 1.22]),
        ] {
            strip(&mut m, a, b, 0.017);
        }
    }
    // Stones packed round its foot.
    for k in 0..9u32 {
        let q = |n: u32| rnd(43, k, n);
        let a = (k as f32 + q(1)) / 9.0 * TAU;
        let r = 0.16 + 0.12 * q(2);
        m.boulder(
            [a.cos() * 0.86, 0.02, a.sin() * 0.44],
            [r * 1.2, r, r],
            3,
            6,
            scale(ROCK, 0.9),
            50 + k,
        );
    }
    m
}

/// A cairn marking the way: flat stones piled as high as your chest, a niche
/// in it for a light.
pub fn cairn() -> Mesh {
    let mut m = Mesh::default();
    let courses = 9;
    for j in 0..courses {
        let t = j as f32 / courses as f32;
        let r = 0.72 * (1.0 - 0.62 * t);
        let n = (6.0 - 3.0 * t) as u32;
        for k in 0..n {
            let q = |s: u32| rnd(61 + s, j as u32, k);
            let a = (k as f32 + 0.5 * (j % 2) as f32 + 0.3 * q(0)) / n as f32 * TAU;
            // The niche, open to the front on the way up.
            let front = (a - PI / 2.0).sin().abs() < 0.5 && a.sin() > 0.0;
            if front && (4..6).contains(&j) {
                continue;
            }
            let s = 0.26 + 0.12 * q(1);
            m.boulder(
                [
                    a.cos() * (r - s * 0.7).max(0.05),
                    0.1 + 1.62 * t,
                    a.sin() * (r - s * 0.7).max(0.05),
                ],
                [s * 1.15, 0.15, s],
                3,
                6,
                scale(ROCK, 0.85 + 0.6 * q(2)),
                70 + j as u32 * 9 + k,
            );
        }
    }
    m.boulder([0.02, 1.76, 0.0], [0.2, 0.15, 0.17], 3, 6, ROCK, 171);
    m.boulder([0.0, -0.1, 0.0], [0.8, 0.3, 0.76], 3, 8, ROCK, 173);
    m
}

// ---- the reindeer ------------------------------------------------------------

fn reindeer(grazing: bool) -> Mesh {
    let mut m = Mesh::default();
    let coat = tinted([1.0, 0.94, 0.9]);
    let dark = tinted([0.5, 0.45, 0.43]);
    let pale = tinted([2.3, 2.3, 2.3]);
    let level = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    m.ellipsoid_in([-0.02, 0.9, 0.0], level, [0.64, 0.29, 0.25], 7, 10, coat);
    m.ellipsoid_in([0.42, 0.93, 0.0], level, [0.28, 0.29, 0.22], 6, 8, coat);
    m.ellipsoid_in([-0.5, 0.94, 0.0], level, [0.26, 0.26, 0.22], 6, 8, coat);
    // White under the tail and along the belly.
    m.ellipsoid_in([-0.72, 0.96, 0.0], level, [0.08, 0.14, 0.12], 5, 7, pale);
    m.ellipsoid_in([-0.05, 0.72, 0.0], level, [0.48, 0.14, 0.17], 5, 8, pale);
    for (x, z, swing) in [
        (0.44f32, 0.12f32, 0.05f32),
        (0.36, -0.12, -0.07),
        (-0.52, 0.13, -0.05),
        (-0.6, -0.13, 0.07),
    ] {
        let knee = [x + swing * 0.4, 0.44, z];
        m.tube([x, 0.86, z], knee, 0.09, 0.045, 6, coat);
        m.tube(knee, [x + swing, 0.07, z], 0.04, 0.03, 5, dark);
        // Broad hooves, and the leg on down for a slope.
        m.tube(
            [x + swing, 0.1, z],
            [x + swing + 0.02, -0.22, z],
            0.045,
            0.06,
            6,
            [0.03, 0.028, 0.03],
        );
    }
    let (poll, nose): (V3, V3) = if grazing {
        ([0.92, 0.5, 0.02], [1.06, 0.12, 0.05])
    } else {
        ([0.86, 1.33, 0.0], [1.16, 1.2, 0.08])
    };
    // The neck, and its beard of long white hair.
    m.tube([0.48, 0.98, 0.0], poll, 0.2, 0.1, 8, pale);
    let throat = add(scale(add([0.6, 0.88, 0.0], poll), 0.5), [0.02, -0.14, 0.0]);
    m.ellipsoid_in(throat, level, [0.11, 0.17, 0.07], 5, 7, pale);
    let along = norm(sub(nose, poll));
    let side = norm(cross(along, [0.0, 1.0, 0.0]));
    let brow = cross(side, along);
    let axes = [along, brow, side];
    let put = |f: f32, u: f32, s: f32| {
        add(
            add(add(poll, scale(along, f)), scale(brow, u)),
            scale(side, s),
        )
    };
    m.ellipsoid_in(put(0.09, 0.0, 0.0), axes, [0.17, 0.1, 0.085], 6, 8, coat);
    m.ellipsoid_in(put(0.26, -0.01, 0.0), axes, [0.11, 0.065, 0.06], 5, 7, dark);
    m.ellipsoid_in(put(0.35, -0.01, 0.0), axes, [0.035, 0.05, 0.05], 4, 6, pale);
    for s in [-1.0f32, 1.0] {
        m.ellipsoid_in(
            put(-0.03, 0.05, s * 0.13),
            axes,
            [0.03, 0.03, 0.08],
            4,
            6,
            coat,
        );
        m.ellipsoid_in(
            put(0.12, 0.045, s * 0.075),
            axes,
            [0.02; 3],
            3,
            5,
            [0.01; 3],
        );
        // Antlers: a long beam back and up and over, points off its front.
        let horn = [0.3, 0.235, 0.16];
        let beam = [
            put(0.0, 0.08, s * 0.05),
            put(-0.15, 0.3, s * 0.17),
            put(-0.17, 0.55, s * 0.27),
            put(-0.02, 0.8, s * 0.27),
            put(0.1, 0.9, s * 0.2),
        ];
        m.sweep(
            &[
                (beam[0], 0.024),
                (beam[1], 0.019),
                (beam[2], 0.016),
                (beam[3], 0.012),
                (beam[4], 0.005),
            ],
            5,
            |_, _| horn,
        );
        for (from, to) in [
            (beam[0], put(0.2, 0.2, s * 0.03)),
            (put(-0.09, 0.2, s * 0.12), put(0.1, 0.36, s * 0.14)),
            (beam[2], put(-0.33, 0.68, s * 0.28)),
            (put(-0.08, 0.7, s * 0.27), put(-0.2, 0.92, s * 0.24)),
            (beam[3], put(0.0, 0.98, s * 0.2)),
        ] {
            m.tube(from, to, 0.013, 0.004, 4, horn);
        }
    }
    m
}

pub fn reindeer_grazing() -> Mesh {
    reindeer(true)
}

pub fn reindeer_watching() -> Mesh {
    reindeer(false)
}

// ---- ice -----------------------------------------------------------------------

/// How far a floe reaches, and how high an iceberg stands (m).
pub const FLOE_REACH: f32 = 7.5;
pub const BERG_REACH: f32 = 9.0;

/// A floe, flat enough to stand on: one of three shapes, its edges pushed up
/// where others have run into it.
pub fn floe(shape: u32) -> Mesh {
    let mut m = Mesh::default();
    let (nu, nv) = (22usize, 6usize);
    let seed = 1000 + shape;
    let rim = |a: f32| {
        let n = noise3([a.cos() * 1.3, shape as f32 * 3.0, a.sin() * 1.3], seed);
        let corner = (a * (4.0 + shape as f32) + shape as f32).sin().abs();
        5.0 + 1.5 * n + 0.8 * corner
    };
    // (Radius as a share of the rim's, height.)
    let rings = [
        (0.86f32, -1.1f32),
        (1.0, -0.25),
        (1.02, 0.18),
        (0.95, 0.42),
        (0.8, 0.34),
        (0.4, 0.38),
        (0.0, 0.4),
    ];
    m.mat = MAT_GLOSS;
    sheet(
        &mut m,
        (nu, nv),
        true,
        true,
        |i, j| {
            let a = i as f32 / nu as f32 * TAU;
            let (k, y) = rings[j];
            let r = rim(a) * k;
            let up = if (2..5).contains(&j) {
                0.16 * rnd(seed, i as u32, j as u32)
            } else {
                0.0
            };
            [a.cos() * r, y + up, a.sin() * r * 0.82]
        },
        |_, j, _, _| match j {
            0 => ICE_DEEP,
            1 => mix3(ICE_DEEP, ICE, 0.55),
            2 => ICE,
            _ => SNOW,
        },
    );
    // Blocks heaved up along one side.
    for k in 0..5u32 {
        let q = |n: u32| rnd(seed + 7, k, n);
        let a = shape as f32 * 2.0 + 0.3 * k as f32 + 0.2 * q(0);
        let r = rim(a) * 0.86;
        m.boulder(
            [a.cos() * r, 0.45, a.sin() * r * 0.82],
            [0.5 + 0.5 * q(1), 0.3 + 0.4 * q(2), 0.35 + 0.3 * q(3)],
            3,
            5,
            mix3(ICE, SNOW, 0.4 * q(4)),
            seed + 20 + k,
        );
    }
    m
}

/// A small iceberg come down from the glacier at the fjord's head: `shape` 1
/// a broken table, 2 a pair of towers.
pub fn berg(shape: u32) -> Mesh {
    let mut m = Mesh {
        mat: MAT_GLOSS,
        ..Default::default()
    };
    let parts: &[(f32, f32, f32, f32)] = if shape == 1 {
        // (x, z, across, tall)
        &[(0.0, 0.0, 6.4, 4.6), (4.3, 1.6, 3.4, 2.1)]
    } else {
        &[
            (-2.0, 0.0, 4.2, 9.0),
            (2.9, 0.9, 3.4, 5.6),
            (0.4, -1.4, 4.0, 2.6),
        ]
    };
    for (p, &(x, z, r, h)) in parts.iter().enumerate() {
        let seed = 1100 + 10 * shape + p as u32;
        let (nu, nv) = (16usize, 7usize);
        let table = shape == 1;
        sheet(
            &mut m,
            (nu, nv),
            true,
            true,
            |i, j| {
                let a = i as f32 / nu as f32 * TAU;
                let t = j as f32 / nv as f32;
                let y = -2.2 + (h + 2.2) * t;
                let k = if table {
                    if j + 1 >= nv {
                        [0.72, 0.0][(j + 1 - nv).min(1)]
                    } else {
                        1.0 - 0.12 * t
                    }
                } else {
                    (1.0 - t.powf(1.5)).max(0.0) * 0.95 + 0.05 * (1.0 - t)
                };
                let n = noise3([a.cos() * 1.7, t * 3.1, a.sin() * 1.7], seed);
                let f = 1.0 + 0.32 * n;
                // One side sheer and high, the other sloping off.
                let tilt = if table { 0.3 * a.cos() * t } else { 0.0 };
                [
                    x + a.cos() * r * k * f + 0.5 * t * r * 0.3,
                    y + tilt * r * 0.4,
                    z + a.sin() * r * 0.78 * k * f,
                ]
            },
            |i, j, q, _| {
                let own = rnd(seed, i as u32, j as u32);
                let deep = (1.0 - q[1] / (0.6 * h)).clamp(0.0, 1.0);
                mix3(
                    mix3(SNOW, ICE, 0.35 + 0.5 * own),
                    ICE_DEEP,
                    0.75 * deep * deep,
                )
            },
        );
    }
    m
}

/// How high the crag of a frozen fall is, and how far it reaches (m).
pub const FALL_HIGH: f32 = 19.0;
pub const FALL_REACH: f32 = 22.0;

/// A crag with a waterfall frozen on it, facing +z: columns of blue ice from
/// its lip to the pool at its foot.
pub fn frozen_fall() -> Mesh {
    let mut m = Mesh::default();
    // The crag: a cliff in front, its top running back to meet the hill.
    let (nu, nv) = (30usize, 13usize);
    let face = |u: f32, v: f32| {
        // u: -1..1 across; v: 0 at the foot, 1 at the lip.
        let high =
            FALL_HIGH * (1.0 - 0.72 * u.abs().powf(2.3)) + 0.9 * noise3([u * 5.0, 1.0, 0.0], 3);
        let hollow = -3.4 * (-(u * 3.2).powi(2)).exp();
        let bulge =
            1.5 * noise3([u * 6.0, v * 4.0, 2.0], 7) + 0.7 * noise3([u * 14.0, v * 9.0, 5.0], 11);
        let z = 2.6 + hollow + bulge - 3.0 * v - 4.5 * u * u;
        [u * 19.0, -3.0 + (high + 3.0) * v, z]
    };
    sheet(
        &mut m,
        (nu, nv),
        false,
        false,
        |i, j| {
            let u = i as f32 / nu as f32 * 2.0 - 1.0;
            let v = j as f32 / (nv - 3) as f32;
            if v <= 1.0 {
                face(u, v)
            } else {
                // Back from the lip, sloping into the hill.
                let lip = face(u, 1.0);
                let back = (v - 1.0) * (nv - 3) as f32;
                [
                    lip[0] * (1.0 - 0.05 * back),
                    lip[1] + 0.8 - 1.0 * (back - 1.0).max(0.0).powi(2),
                    lip[2] - 3.6 * back,
                ]
            }
        },
        |i, j, _, _| scale(ROCK, 0.55 + 0.75 * rnd(1201, i as u32, j as u32)),
    );
    // The ice: columns close together, each swelling towards its foot.
    m.mat = MAT_GLOSS;
    for k in 0..46u32 {
        let q = |n: u32| rnd(1213, k, n);
        let u = 0.36 * (2.0 * (k as f32 + q(0)) / 46.0 - 1.0);
        let thick = (0.34 + 0.5 * q(1)) * (1.0 - 0.8 * (u / 0.4).powi(2));
        let whole = q(2) < 0.74;
        let low = if whole { -0.02 } else { 0.35 + 0.45 * q(3) };
        let n = 6;
        let path: Vec<(V3, f32)> = (0..=n)
            .map(|i| {
                let v = 1.02 - (1.02 - low) * i as f32 / n as f32;
                let p = face(u, v.clamp(0.0, 1.0));
                let swell = if whole {
                    0.7 + 0.75 * (1.0 - v)
                } else {
                    1.0 - 0.94 * i as f32 / n as f32
                };
                let r = thick * swell * (0.85 + 0.35 * rnd(1217, k, i as u32));
                (
                    [p[0], -3.0 + (p[1] + 3.0) * 1.0, p[2] + 0.45 + 0.35 * q(4)],
                    r,
                )
            })
            .collect();
        let own = q(5);
        m.sweep(&path, 6, |i, s| {
            let pale = 0.25 + 0.55 * rnd(1223, k * 7 + i as u32, s as u32);
            mix3(mix3(ICE, ICE_DEEP, own * 0.7), SNOW, pale * 0.6)
        });
    }
    // Mounds of it where it lands.
    for k in 0..9u32 {
        let q = |n: u32| rnd(1229, k, n);
        let r = 1.2 + 1.3 * q(1);
        m.boulder(
            [11.0 * (q(0) - 0.5), -0.6, 2.6 + 2.2 * q(2)],
            [r, r * 0.75, r * 0.9],
            4,
            7,
            mix3(ICE, SNOW, 0.5 * q(3)),
            1240 + k,
        );
    }
    m
}
