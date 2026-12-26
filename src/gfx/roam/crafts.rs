//! What stands about the villages and lanes: the well, lamps, signposts,
//! benches, a cart, and the Otherworld's houses. Each is modelled in metres
//! about its foot, its front to +z.

use super::super::mesh::{tinted, Mesh, MAT_FABRIC, MAT_GLOSS, MAT_LAMP, MAT_MATT, MAT_RUBBLE};
use super::math::*;
use std::f32::consts::{PI, TAU};

const WOOD: V3 = [0.24, 0.15, 0.08];
const GREY_WOOD: V3 = [0.2, 0.165, 0.125];
const STONE: V3 = [0.3, 0.285, 0.26];
const IRON: V3 = [0.045, 0.043, 0.042];
const BRASS: V3 = [0.46, 0.27, 0.07];
const GLOW: V3 = [1.0, 0.56, 0.19];
const UPRIGHT: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const UP: V3 = [0.0, 1.0, 0.0];

/// A shade a little its own.
fn shade(c: V3, k: usize) -> V3 {
    scale(c, 0.84 + 0.32 * ((k * 37 + 11) % 17) as f32 / 16.0)
}

/// Square timber from `a` to `b`, `w` across.
fn beam(m: &mut Mesh, a: V3, b: V3, w: f32, c: V3) {
    m.tube(a, b, w * 0.7, w * 0.7, 4, c);
}

/// A lantern hanging from `p`: brass above and below, light between.
fn lantern(m: &mut Mesh, p: V3, s: f32) {
    let at = |y: f32| [p[0], p[1] - y * s, p[2]];
    m.mat = MAT_GLOSS;
    m.tube(p, at(0.09), 0.008 * s, 0.008 * s, 4, IRON);
    m.tube(at(0.18), at(0.08), 0.15 * s, 0.03 * s, 6, BRASS);
    m.tube(at(0.5), at(0.45), 0.13 * s, 0.13 * s, 6, BRASS);
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU + 0.4;
        let d = [a.cos() * 0.115 * s, 0.0, a.sin() * 0.115 * s];
        m.tube(
            add(at(0.46), d),
            add(at(0.17), d),
            0.01 * s,
            0.01 * s,
            4,
            BRASS,
        );
    }
    m.mat = MAT_LAMP;
    m.tube(at(0.44), at(0.19), 0.085 * s, 0.07 * s, 6, GLOW);
    m.mat = MAT_MATT;
}

/// A stone well under a shingled roof, its bucket on the kerb.
pub fn well() -> Mesh {
    let mut m = Mesh {
        mat: MAT_RUBBLE,
        ..Default::default()
    };
    const N: usize = 14;
    let ring = |i: usize, r: f32, y: f32| {
        let a = i as f32 / N as f32 * TAU;
        [r * a.cos(), y, r * a.sin()]
    };
    for i in 0..N {
        let c = shade(STONE, i);
        let j = i + 1;
        m.quad(
            ring(i, 1.0, -0.8),
            ring(i, 0.95, 0.8),
            ring(j, 0.95, 0.8),
            ring(j, 1.0, -0.8),
            c,
        );
        m.quad(
            ring(j, 0.68, 0.0),
            ring(j, 0.68, 0.8),
            ring(i, 0.68, 0.8),
            ring(i, 0.68, 0.0),
            scale(c, 0.5),
        );
    }
    m.mat = MAT_MATT;
    for i in 0..N {
        let c = shade(scale(STONE, 1.2), i * 3);
        let j = i + 1;
        m.quad(
            ring(i, 1.04, 0.92),
            ring(j, 1.04, 0.92),
            ring(j, 0.62, 0.92),
            ring(i, 0.62, 0.92),
            c,
        );
        m.quad(
            ring(i, 1.04, 0.78),
            ring(i, 1.04, 0.92),
            ring(j, 1.04, 0.92),
            ring(j, 1.04, 0.78),
            scale(c, 0.85),
        );
    }
    m.mat = MAT_GLOSS;
    m.disc([0.0, 0.3, 0.0], 0.69, UP, 12, [0.012, 0.02, 0.03]);
    m.mat = MAT_MATT;
    for x in [-0.86, 0.86] {
        beam(&mut m, [x, 0.5, 0.0], [x, 2.45, 0.0], 0.13, WOOD);
        for z in [-0.6, 0.6] {
            beam(&mut m, [x, 1.75, 0.0], [x, 2.28, z], 0.07, WOOD);
        }
    }
    // The winding shaft, its rope and handle.
    m.tube(
        [-1.0, 1.55, 0.0],
        [1.08, 1.55, 0.0],
        0.07,
        0.07,
        7,
        shade(WOOD, 5),
    );
    m.tube(
        [-0.2, 1.55, 0.0],
        [0.2, 1.55, 0.0],
        0.1,
        0.1,
        8,
        [0.42, 0.34, 0.2],
    );
    m.tube(
        [0.12, 1.5, 0.1],
        [0.42, 0.98, 0.74],
        0.014,
        0.014,
        4,
        [0.42, 0.34, 0.2],
    );
    m.tube([1.08, 1.55, 0.0], [1.08, 1.27, 0.1], 0.025, 0.025, 5, IRON);
    m.tube([1.08, 1.27, 0.1], [1.32, 1.27, 0.1], 0.03, 0.03, 5, WOOD);
    // Shingles, in courses.
    for side in [-1.0f32, 1.0] {
        for row in 0..5 {
            let (t0, t1) = (row as f32 / 5.0, (row as f32 + 1.18) / 5.0);
            let at = |x: f32, t: f32, up: f32| [x, 3.12 - 0.86 * t + up, side * 0.98 * t];
            for k in 0..8 {
                let x = |k: usize| -1.26 + 2.52 * k as f32 / 8.0;
                let c = shade([0.17, 0.12, 0.08], row * 9 + k * 5);
                let (a, b) = (x(k), x(k + 1) - 0.015);
                m.quad(
                    at(a, t0, 0.0),
                    at(b, t0, 0.0),
                    at(b, t1, 0.05),
                    at(a, t1, 0.05),
                    c,
                );
            }
        }
        m.quad(
            [-1.2, 3.06, 0.0],
            [1.2, 3.06, 0.0],
            [1.2, 2.24, side * 0.95],
            [-1.2, 2.24, side * 0.95],
            scale(WOOD, 0.4),
        );
    }
    beam(&mut m, [-1.3, 3.15, 0.0], [1.3, 3.15, 0.0], 0.09, WOOD);
    // The bucket.
    let b = [0.42, 0.92, 0.8];
    m.tube(b, add(b, [0.0, 0.3, 0.0]), 0.12, 0.155, 10, shade(WOOD, 2));
    m.disc(add(b, [0.0, 0.24, 0.0]), 0.14, UP, 10, [0.03, 0.05, 0.06]);
    m.torus(add(b, [0.0, 0.2, 0.0]), UP, 0.15, 0.012, 10, 4, IRON);
    m
}

/// A post with a lantern on its arm.
pub fn lamp_post() -> Mesh {
    let mut m = Mesh {
        mat: MAT_RUBBLE,
        ..Default::default()
    };
    m.tube([0.0, -0.5, 0.0], [0.0, 0.22, 0.0], 0.24, 0.19, 8, STONE);
    m.mat = MAT_MATT;
    beam(&mut m, [0.0, 0.1, 0.0], [0.0, 2.95, 0.0], 0.12, WOOD);
    beam(&mut m, [0.0, 2.78, -0.14], [0.0, 2.78, 0.72], 0.08, WOOD);
    beam(&mut m, [0.0, 2.32, 0.02], [0.0, 2.74, 0.42], 0.06, WOOD);
    m.tube(
        [0.0, 2.95, 0.0],
        [0.0, 3.08, 0.0],
        0.1,
        0.02,
        4,
        shade(WOOD, 3),
    );
    lantern(&mut m, [0.0, 2.74, 0.62], 1.15);
    m
}

/// The post its fingers are nailed to (`fingers`), a small lantern on top.
pub fn signpost() -> Mesh {
    let mut m = Mesh {
        mat: MAT_RUBBLE,
        ..Default::default()
    };
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let at = [0.24 * a.cos(), 0.02, 0.24 * a.sin()];
        m.ellipsoid_in(at, UPRIGHT, [0.17, 0.14, 0.15], 4, 6, shade(STONE, k * 3));
    }
    m.mat = MAT_MATT;
    m.tube([0.0, -0.6, 0.0], [0.0, 2.75, 0.0], 0.1, 0.075, 8, GREY_WOOD);
    beam(&mut m, [0.0, 2.7, 0.0], [0.0, 2.95, 0.3], 0.05, GREY_WOOD);
    lantern(&mut m, [0.0, 2.93, 0.28], 0.8);
    m
}

/// The boards of a signpost at `p`, each pointing where it leads and
/// lettered on both sides. `fingers` are headings and words.
pub fn fingers(m: &mut Mesh, p: V3, fingers: &[(f64, String)]) {
    let mut seen: Vec<&str> = Vec::new();
    for (k, (heading, words)) in fingers.iter().enumerate() {
        // Both ways to the same place: the first will do.
        if seen.contains(&words.as_str()) && fingers.len() > 2 {
            continue;
        }
        seen.push(words);
        let (s, c) = heading.sin_cos();
        let along = [s as f32, 0.0, -c as f32];
        let out = [along[2], 0.0, -along[0]];
        let y = 2.42 - 0.34 * (seen.len() - 1) as f32;
        let tall = 0.13;
        let wide = super::super::lettering::width(words, tall) + 0.34;
        let at = |a: f32, up: f32, o: f32| {
            add(
                p,
                add([0.0, y + up, 0.0], add(scale(along, a), scale(out, o))),
            )
        };
        let (from, tip, half, thick) = (-0.16, wide + 0.12, 0.135, 0.022);
        let c = shade([0.34, 0.24, 0.14], k * 5 + words.len());
        m.mat = MAT_MATT;
        for o in [-1.0f32, 1.0] {
            let face = |a, up| at(a, up, o * thick + 0.09);
            let q = [
                face(from, -half),
                face(wide - 0.05, -half),
                face(tip, 0.0),
                face(wide - 0.05, half),
                face(from, half),
            ];
            let n = scale(out, o);
            for t in [[0, 1, 2], [0, 2, 3], [0, 3, 4]] {
                for i in t {
                    m.push(q[i], n, c);
                }
            }
        }
        let rim = [
            (from, -half),
            (wide - 0.05, -half),
            (tip, 0.0),
            (wide - 0.05, half),
            (from, half),
        ];
        for i in 0..5 {
            let (a, b) = (rim[i], rim[(i + 1) % 5]);
            let e = |r: (f32, f32), o: f32| at(r.0, r.1, o * thick + 0.09);
            m.quad(e(a, 1.0), e(b, 1.0), e(b, -1.0), e(a, -1.0), scale(c, 0.75));
        }
        for o in [-1.0f32, 1.0] {
            let centre = at(
                (wide - 0.05 + from) / 2.0 + 0.02,
                -0.0,
                o * (thick + 0.004) + 0.09,
            );
            super::super::lettering::paint(
                m,
                words,
                centre,
                scale(along, -o),
                UP,
                tall,
                [0.75, 0.68, 0.5],
            );
        }
    }
}

/// A split log on two others, worn smooth.
pub fn bench() -> Mesh {
    let mut m = Mesh::default();
    for x in [-0.62f32, 0.62] {
        m.cuboid(
            [x - 0.07, -0.3, -0.17],
            [x + 0.07, 0.42, 0.17],
            shade(WOOD, 4),
        );
    }
    for (k, z) in [-0.155f32, 0.0, 0.155].into_iter().enumerate() {
        let c = shade(scale(WOOD, 1.25), k * 3);
        m.cuboid([-0.95, 0.42, z - 0.07], [0.95, 0.475, z + 0.07], c);
    }
    m.cuboid([-0.95, 0.7, -0.26], [0.95, 0.9, -0.22], shade(WOOD, 7));
    for x in [-0.7f32, 0.7] {
        beam(&mut m, [x, 0.4, -0.19], [x, 0.92, -0.26], 0.06, WOOD);
    }
    m
}

fn barrel(m: &mut Mesh, p: V3, s: f32, k: usize) {
    let c = shade([0.26, 0.16, 0.085], k);
    let up = |y: f32| add(p, [0.0, y * s, 0.0]);
    for (y0, y1, r0, r1) in [
        (0.0, 0.28, 0.27, 0.33),
        (0.28, 0.56, 0.33, 0.33),
        (0.56, 0.84, 0.33, 0.27),
    ] {
        m.tube(up(y0), up(y1), r0 * s, r1 * s, 11, c);
    }
    m.disc(up(0.82), 0.265 * s, UP, 11, scale(c, 1.2));
    for y in [0.1, 0.27, 0.57, 0.74] {
        let r = if (0.2..0.6).contains(&y) {
            0.334
        } else {
            0.297
        };
        m.torus(up(y), UP, r * s, 0.012, 11, 4, IRON);
    }
}

fn crate_at(m: &mut Mesh, p: V3, w: f32, turn: f32, k: usize) {
    let (s, c) = turn.sin_cos();
    let at = |x: f32, y: f32, z: f32| add(p, [c * x + s * z, y, c * z - s * x]);
    let col = shade([0.32, 0.22, 0.12], k);
    let h = w * 0.42;
    for (n, i) in [(0, 1.0f32), (1, 1.0), (0, -1.0), (1, -1.0)] {
        for row in 0..3 {
            let (y0, y1) = (h * 0.62 * row as f32, h * 0.62 * row as f32 + h * 0.54);
            let f = |u: f32, y: f32| {
                if n == 0 {
                    at(u * i, y, h * i)
                } else {
                    at(h * i, y, -u * i)
                }
            };
            m.quad(
                f(-h, y0),
                f(h, y0),
                f(h, y1),
                f(-h, y1),
                shade(col, row + k),
            );
        }
    }
    let top = h * 1.5;
    m.quad(
        at(-h, top, h),
        at(h, top, h),
        at(h, top, -h),
        at(-h, top, -h),
        scale(col, 0.35),
    );
}

/// Barrels, crates and a heap of apples, where someone means to come back.
pub fn crates() -> Mesh {
    let mut m = Mesh::default();
    barrel(&mut m, [-0.52, 0.0, -0.2], 1.0, 1);
    barrel(&mut m, [-0.36, 0.0, 0.52], 0.86, 6);
    crate_at(&mut m, [0.38, 0.0, -0.08], 0.82, 0.2, 3);
    crate_at(&mut m, [0.42, 0.54, -0.06], 0.66, 0.55, 8);
    crate_at(&mut m, [0.52, 0.0, 0.66], 0.6, -0.3, 12);
    for k in 0..14 {
        let a = k as f32 * 2.4;
        let r = 0.05 + 0.135 * (k as f32 / 14.0).sqrt();
        let p = [
            0.52 + r * a.cos(),
            0.4 + 0.05 * (1.0 - k as f32 / 14.0),
            0.66 + r * a.sin(),
        ];
        let c = if k % 3 == 0 {
            [0.42, 0.3, 0.04]
        } else {
            [0.45, 0.06, 0.035]
        };
        m.ellipsoid_in(p, UPRIGHT, [0.05; 3], 4, 6, c);
    }
    m
}

/// A hand cart, resting on its shafts, with sacks and straw.
pub fn cart() -> Mesh {
    let mut m = Mesh::default();
    let tip = |x: f32, y: f32, z: f32| [x, y - 0.13 * z, z];
    for k in 0..6 {
        let x = -0.55 + 0.22 * k as f32;
        let c = shade(WOOD, k * 5);
        m.quad(
            tip(x - 0.105, 0.86, 1.0),
            tip(x + 0.105, 0.86, 1.0),
            tip(x + 0.105, 0.86, -1.0),
            tip(x - 0.105, 0.86, -1.0),
            c,
        );
        m.quad(
            tip(x - 0.105, 0.8, -1.0),
            tip(x + 0.105, 0.8, -1.0),
            tip(x + 0.105, 0.8, 1.0),
            tip(x - 0.105, 0.8, 1.0),
            scale(c, 0.5),
        );
    }
    for x in [-0.68f32, 0.68] {
        for (row, y) in [0.86f32, 1.06].into_iter().enumerate() {
            let c = shade(scale(WOOD, 1.1), row * 3 + 2);
            for (n, dx) in [(1.0f32, 0.02f32), (-1.0, -0.02)] {
                let q = [
                    tip(x + dx, y, 1.0),
                    tip(x + dx, y, -1.0),
                    tip(x + dx, y + 0.17, -1.0),
                    tip(x + dx, y + 0.17, 1.0),
                ];
                for i in [0, 1, 2, 0, 2, 3] {
                    m.push(q[i], [n, 0.0, 0.0], c);
                }
            }
        }
        beam(
            &mut m,
            tip(x * 0.82, 0.8, -1.1),
            tip(x * 0.7, 0.72, 2.35),
            0.07,
            shade(WOOD, 9),
        );
        // The wheel.
        let hub = [x * 1.24, 0.6, 0.0];
        m.torus(hub, [1.0, 0.0, 0.0], 0.56, 0.042, 20, 6, shade(WOOD, 1));
        m.torus(hub, [1.0, 0.0, 0.0], 0.6, 0.014, 20, 4, IRON);
        for k in 0..10 {
            let a = k as f32 / 10.0 * TAU;
            let to = add(hub, [0.0, 0.55 * a.sin(), 0.55 * a.cos()]);
            m.tube(hub, to, 0.026, 0.02, 5, shade(WOOD, k));
        }
        m.tube(
            add(hub, [-0.08, 0.0, 0.0]),
            add(hub, [0.08, 0.0, 0.0]),
            0.09,
            0.09,
            8,
            WOOD,
        );
    }
    m.tube([-0.86, 0.6, 0.0], [0.86, 0.6, 0.0], 0.04, 0.04, 6, IRON);
    m.mat = MAT_FABRIC;
    for (k, p) in [
        [-0.28f32, 1.06, -0.55f32],
        [0.3, 1.06, -0.5],
        [0.02, 1.32, -0.5],
    ]
    .into_iter()
    .enumerate()
    {
        m.ellipsoid_in(
            p,
            UPRIGHT,
            [0.29, 0.21, 0.37],
            6,
            9,
            shade([0.36, 0.29, 0.19], k * 4),
        );
    }
    m.mat = MAT_MATT;
    for k in 0..46 {
        let a = k as f32 * 2.4;
        let r = 0.42 * (k as f32 / 46.0).sqrt();
        let p = [
            r * 1.1 * a.cos(),
            0.92 + 0.22 * (1.0 - r / 0.42),
            0.42 + r * a.sin(),
        ];
        let to = add(
            p,
            [
                0.24 * (a * 1.7).cos(),
                0.05 + 0.08 * (a * 3.1).sin(),
                0.24 * (a * 1.7).sin(),
            ],
        );
        m.tube(p, to, 0.02, 0.004, 3, shade([0.5, 0.37, 0.13], k));
    }
    m
}

/// A hitching rail, and a trough under it.
pub fn rail() -> Mesh {
    let mut m = Mesh::default();
    for x in [-1.5f32, 0.0, 1.5] {
        m.tube([x, -0.5, 0.0], [x, 1.12, 0.0], 0.075, 0.065, 7, GREY_WOOD);
    }
    m.tube(
        [-1.75, 1.0, 0.0],
        [1.75, 1.03, 0.0],
        0.055,
        0.05,
        7,
        shade(GREY_WOOD, 6),
    );
    for x in [-0.75f32, 0.8] {
        m.torus([x, 0.93, 0.07], [0.0, 0.0, 1.0], 0.065, 0.011, 9, 4, IRON);
    }
    m.mat = MAT_RUBBLE;
    let (z0, z1) = (-0.72, -0.2);
    for (a, b) in [
        ([-1.1, -0.3, z0], [1.1, 0.5, z0 + 0.09]),
        ([-1.1, -0.3, z1 - 0.09], [1.1, 0.5, z1]),
        ([-1.1, -0.3, z0], [-1.0, 0.5, z1]),
        ([1.0, -0.3, z0], [1.1, 0.5, z1]),
    ] {
        m.cuboid(a, b, STONE);
    }
    m.mat = MAT_GLOSS;
    m.quad(
        [-1.0, 0.42, z1 - 0.09],
        [1.0, 0.42, z1 - 0.09],
        [1.0, 0.42, z0 + 0.09],
        [-1.0, 0.42, z0 + 0.09],
        [0.02, 0.035, 0.045],
    );
    m
}

/// The village's notice board under its little roof, papers pinned to it.
pub fn notice() -> Mesh {
    let mut m = Mesh::default();
    for x in [-0.8f32, 0.8] {
        beam(&mut m, [x, -0.5, 0.0], [x, 2.1, 0.0], 0.1, WOOD);
    }
    for k in 0..5 {
        let y = 0.86 + 0.2 * k as f32;
        m.cuboid(
            [-0.78, y, -0.03],
            [0.78, y + 0.19, 0.02],
            shade(scale(WOOD, 1.2), k * 7),
        );
    }
    for side in [-1.0f32, 1.0] {
        let q = [
            [-1.02, 2.32, 0.0],
            [1.02, 2.32, 0.0],
            [1.02, 2.0, side * 0.36],
            [-1.02, 2.0, side * 0.36],
        ];
        m.quad(q[0], q[1], q[2], q[3], [0.16, 0.11, 0.075]);
    }
    let paper = [0.62, 0.55, 0.4];
    for (k, (x, y, w, h, a)) in [
        (-0.5f32, 1.52f32, 0.15f32, 0.2f32, 0.05f32),
        (-0.08, 1.4, 0.18, 0.24, -0.04),
        (0.42, 1.56, 0.16, 0.13, 0.09),
        (0.45, 1.14, 0.14, 0.18, -0.07),
        (-0.46, 1.06, 0.17, 0.12, 0.03),
    ]
    .into_iter()
    .enumerate()
    {
        let (s, c) = a.sin_cos();
        let z = 0.026 + 0.004 * k as f32;
        let at = |u: f32, v: f32| [x + u * c - v * s, y + u * s + v * c, z];
        m.quad(
            at(-w, -h),
            at(w, -h),
            at(w, h),
            at(-w, h),
            shade(paper, k * 5),
        );
        // Lines of writing, and a drop of wax.
        for l in 0..4 {
            let v = h * (0.62 - 0.36 * l as f32);
            let e = w * (0.75 - 0.3 * ((l * 7 + k) % 3) as f32 * 0.5);
            let at = |u: f32, v: f32| add(at(u, v), [0.0, 0.0, 0.002]);
            m.quad(
                at(-w * 0.78, v - 0.007),
                at(e, v - 0.007),
                at(e, v + 0.007),
                at(-w * 0.78, v + 0.007),
                [0.1, 0.08, 0.07],
            );
        }
        m.disc(
            add(at(0.0, h * 0.86), [0.0, 0.0, 0.004]),
            0.018,
            [0.0, 0.0, 1.0],
            7,
            [0.4, 0.06, 0.03],
        );
    }
    m
}

/// A turned shape: `outline` is radius and height, foot to top, waved a
/// little round so it looks grown.
fn grown(
    m: &mut Mesh,
    outline: &[(f32, f32)],
    sides: usize,
    wave: f32,
    col: impl Fn(usize, usize) -> V3,
) {
    let at = |k: usize, i: usize| {
        let (r, y) = outline[k];
        let a = i as f32 / sides as f32 * TAU;
        let r = r * (1.0 + wave * (5.0 * a + 0.5 * y).sin());
        [r * a.sin(), y, r * a.cos()]
    };
    let normal = |k: usize, i: usize| {
        let (k0, k1) = (k.saturating_sub(1), (k + 1).min(outline.len() - 1));
        let across = sub(at(k, i + 1), at(k, i + sides - 1));
        norm(cross(across, sub(at(k1, i), at(k0, i))))
    };
    for k in 0..outline.len() - 1 {
        for i in 0..sides {
            for (k, i) in [
                (k, i),
                (k, i + 1),
                (k + 1, i + 1),
                (k, i),
                (k + 1, i + 1),
                (k + 1, i),
            ] {
                m.push(at(k, i), normal(k, i), col(k, i));
            }
        }
    }
}

const SHELL: V3 = [0.5, 0.43, 0.4];
const COOL: V3 = [0.16, 0.62, 0.6];

/// A round door at the front of a pod `r` from its middle, and its step.
fn round_door(m: &mut Mesh, r: f32) {
    m.mat = MAT_MATT;
    m.disc(
        [0.0, 1.0, r + 0.02],
        0.86,
        [0.0, 0.0, 1.0],
        18,
        [0.13, 0.075, 0.1],
    );
    for x in [-0.42f32, -0.14, 0.14, 0.42] {
        let h = (0.72f32 - x * x).sqrt();
        m.cuboid(
            [x - 0.012, 1.0 - h, r + 0.02],
            [x + 0.012, 1.0 + h, r + 0.035],
            [0.06, 0.035, 0.05],
        );
    }
    m.mat = MAT_GLOSS;
    m.ellipsoid_in([0.5, 1.0, r + 0.07], UPRIGHT, [0.05; 3], 4, 6, BRASS);
    m.mat = MAT_LAMP;
    m.torus(
        [0.0, 1.0, r + 0.03],
        [0.0, 0.0, 1.0],
        0.9,
        0.05,
        22,
        5,
        scale(COOL, 0.55),
    );
    m.mat = MAT_MATT;
    m.tube(
        [0.0, -0.6, r + 0.3],
        [0.0, 0.13, r + 0.3],
        1.0,
        0.95,
        14,
        SHELL,
    );
    m.disc([0.0, 0.13, r + 0.3], 0.95, UP, 14, scale(SHELL, 1.1));
}

/// A round window lit from within, `a` round from the front.
fn round_window(m: &mut Mesh, a: f32, y: f32, r: f32, size: f32) {
    let out = [a.sin(), 0.0, a.cos()];
    let c = add(scale(out, r), [0.0, y, 0.0]);
    m.mat = MAT_LAMP;
    m.disc(c, size, out, 12, scale(GLOW, 0.42));
    m.mat = MAT_MATT;
    m.torus(c, out, size, 0.055, 14, 5, scale(SHELL, 0.7));
    let across = cross(UP, out);
    for d in [across, UP] {
        m.tube(
            add(c, scale(d, -size)),
            add(c, scale(d, size)),
            0.02,
            0.02,
            4,
            scale(SHELL, 0.6),
        );
    }
}

/// Ribs of light running down a cap, and beads round its rim.
fn rim_lights(m: &mut Mesh, r: f32, y: f32, n: usize) {
    for k in 0..n {
        let a = (k as f32 + 0.5) / n as f32 * TAU;
        let p = [r * a.sin(), y, r * a.cos()];
        let drop = 0.22 + 0.16 * ((k * 5) % 3) as f32;
        m.mat = MAT_MATT;
        m.tube(
            p,
            add(p, [0.0, -drop, 0.0]),
            0.012,
            0.008,
            3,
            scale(SHELL, 0.4),
        );
        m.mat = MAT_LAMP;
        let c = if k % 3 == 0 { scale(GLOW, 0.8) } else { COOL };
        m.ellipsoid_in(
            add(p, [0.0, -drop - 0.07, 0.0]),
            UPRIGHT,
            [0.065, 0.085, 0.065],
            4,
            6,
            c,
        );
    }
    m.mat = MAT_MATT;
}

/// An Otherworld house: a gourd that grew a door, under a cap with a curl.
pub fn pod() -> Mesh {
    let mut m = Mesh::default();
    let wall = |k: usize, i: usize| shade(SHELL, k * 2 + i % 3);
    grown(
        &mut m,
        &[
            (3.0, -1.2),
            (3.25, 0.0),
            (3.5, 0.9),
            (3.42, 1.9),
            (2.95, 2.9),
            (2.7, 3.3),
        ],
        22,
        0.012,
        wall,
    );
    let cap = |k: usize, i: usize| {
        let c = 0.72 + 0.09 * (k % 2) as f32 + 0.16 * ((i * 7 + k * 3) % 5) as f32 / 4.0;
        tinted([c, c, c])
    };
    grown(
        &mut m,
        &[
            (2.7, 3.05),
            (4.3, 2.72),
            (4.5, 2.85),
            (4.25, 3.35),
            (3.5, 4.1),
            (2.5, 4.9),
            (1.45, 5.8),
            (0.75, 6.8),
            (0.42, 7.7),
            (0.2, 8.3),
        ],
        24,
        0.02,
        cap,
    );
    // The curl at its tip, with a light in it.
    let mut p = [0.0, 8.25, 0.0];
    for k in 0..9 {
        let a = k as f32 * 0.42;
        let to = add(p, [0.2 * a.sin(), 0.2 * a.cos(), 0.0]);
        m.tube(
            p,
            to,
            0.2 - 0.017 * k as f32,
            0.183 - 0.017 * k as f32,
            8,
            tinted([0.8; 3]),
        );
        p = to;
    }
    m.mat = MAT_LAMP;
    m.ellipsoid_in(add(p, [0.0, -0.1, 0.0]), UPRIGHT, [0.13; 3], 5, 8, COOL);
    round_door(&mut m, 3.5);
    for a in [-0.95, 0.95, 2.3, -2.3] {
        round_window(&mut m, a, 1.65, 3.5, 0.42);
    }
    rim_lights(&mut m, 4.36, 2.76, 16);
    m
}

/// A taller one, two caps one over the other.
pub fn pod_tall() -> Mesh {
    let mut m = Mesh::default();
    let wall = |k: usize, i: usize| shade(SHELL, k * 2 + i % 3);
    grown(
        &mut m,
        &[
            (2.7, -1.2),
            (2.75, 0.0),
            (2.85, 1.0),
            (2.6, 2.2),
            (2.2, 3.3),
            (1.95, 4.4),
            (1.95, 5.6),
            (1.7, 6.6),
        ],
        20,
        0.014,
        wall,
    );
    let cap = |k: usize, i: usize| {
        let c = 0.72 + 0.09 * (k % 2) as f32 + 0.16 * ((i * 7 + k * 3) % 5) as f32 / 4.0;
        tinted([c, c, c])
    };
    grown(
        &mut m,
        &[
            (2.2, 3.1),
            (3.5, 2.75),
            (3.65, 2.9),
            (3.3, 3.4),
            (2.6, 3.95),
            (1.95, 4.4),
        ],
        22,
        0.02,
        cap,
    );
    grown(
        &mut m,
        &[
            (1.7, 6.5),
            (3.0, 6.1),
            (3.12, 6.25),
            (2.8, 6.8),
            (2.05, 7.6),
            (1.2, 8.5),
            (0.55, 9.4),
            (0.12, 10.2),
        ],
        22,
        0.025,
        cap,
    );
    m.mat = MAT_LAMP;
    m.ellipsoid_in([0.0, 10.35, 0.0], UPRIGHT, [0.17, 0.22, 0.17], 5, 8, COOL);
    round_door(&mut m, 2.85);
    for a in [-1.0, 1.0, PI] {
        round_window(&mut m, a, 1.6, 2.8, 0.38);
    }
    for a in [0.0, 1.6, -1.6, PI] {
        round_window(&mut m, a, 5.1, 1.97, 0.34);
    }
    rim_lights(&mut m, 3.54, 2.8, 13);
    rim_lights(&mut m, 3.03, 6.15, 11);
    m
}

/// The Otherworld's lamp: a stalk that bows under its light.
pub fn stalk_lamp() -> Mesh {
    let mut m = Mesh::default();
    let mut p = [0.0, -0.4, 0.0];
    for k in 0..12 {
        let a = (k as f32 / 11.0).powi(2) * 2.6;
        let to = add(p, [0.0, 0.34 * a.cos(), 0.34 * a.sin()]);
        let r = |k: usize| 0.12 - 0.0075 * k as f32;
        m.tube(p, to, r(k), r(k + 1), 7, shade([0.12, 0.2, 0.2], k));
        p = to;
    }
    grown_at(&mut m, p);
    for k in 0..3 {
        let a = k as f32 * 2.1 + 0.6;
        let tip = [0.5 * a.sin(), 0.42 + 0.1 * k as f32, 0.5 * a.cos()];
        m.tube([0.0, 0.0, 0.0], tip, 0.07, 0.01, 4, [0.09, 0.2, 0.17]);
    }
    m
}

fn grown_at(m: &mut Mesh, p: V3) {
    m.mat = MAT_LAMP;
    m.ellipsoid_in(
        add(p, [0.0, -0.22, 0.0]),
        UPRIGHT,
        [0.2, 0.27, 0.2],
        7,
        10,
        scale([1.0, 0.62, 0.3], 0.8),
    );
    m.mat = MAT_MATT;
    m.tube(
        add(p, [0.0, -0.12, 0.0]),
        add(p, [0.0, 0.08, 0.0]),
        0.25,
        0.06,
        9,
        [0.2, 0.12, 0.2],
    );
}
