//! What stands beside the branch roads: a lamp of each land's own, and its
//! places to stop at (`wayside.rs` says where). Each is modelled in metres
//! about its foot, its front to -z, as `Set::stand` sets things.

use super::super::mesh::{
    Mesh, MAT_BOARDS, MAT_COAST_PLASTER, MAT_FABRIC, MAT_GLOSS, MAT_LAMP, MAT_LOGS, MAT_MATT,
    MAT_PAPER, MAT_RUBBLE, MAT_THATCH, MAT_WINDOW, VERTEX_STRIDE,
};
use super::crafts::{beam, shade, GLOW, GREY_WOOD, IRON, STONE, UP, UPRIGHT, WOOD};
use super::math::*;
use super::sparks::{self, GOLD};
use std::f32::consts::TAU;

const BRASS: V3 = [0.46, 0.27, 0.07];
const BRONZE: V3 = [0.3, 0.17, 0.055];
const COLD: V3 = [0.10, 0.42, 0.62];
const LIME: V3 = [0.62, 0.59, 0.52];
const CLAY: V3 = [0.42, 0.17, 0.08];
const RED: V3 = [0.42, 0.055, 0.035];
const SNOW: V3 = [0.62, 0.68, 0.78];
const SLATE: V3 = [0.16, 0.175, 0.2];
const ROPE: V3 = [0.42, 0.34, 0.2];

fn of(mat: f32) -> Mesh {
    Mesh {
        mat,
        ..Default::default()
    }
}

/// A number from 0 to 1 of `k`'s own.
fn own(k: usize) -> f32 {
    let s = (k as f32 * 12.9898 + 4.1).sin() * 43_758.547;
    s - s.floor()
}

/// A place `r` out and `y` up, `a` of a turn round.
fn round(a: f32, r: f32, y: f32) -> V3 {
    let (s, c) = (a * TAU).sin_cos();
    [r * c, y, r * s]
}

fn blob(m: &mut Mesh, p: V3, r: V3, c: V3) {
    m.ellipsoid_in(p, UPRIGHT, r, 6, 9, c);
}

/// A flat thing seen from both sides, with a little between.
fn sheet(m: &mut Mesh, q: [V3; 4], thick: V3, c: V3, under: V3) {
    m.quad(q[0], q[1], q[2], q[3], c);
    let u = q.map(|p| sub(p, thick));
    m.quad(u[3], u[2], u[1], u[0], under);
}

/// A roof of two slopes over (-w..w, -d..d), its ridge along x at `top` and
/// its eaves at `eaves`, in the material `m` has.
fn gable(m: &mut Mesh, w: f32, d: f32, eaves: f32, top: f32, c: V3) {
    for s in [-1.0f32, 1.0] {
        let (a, b) = ([-w * s, top, 0.0], [w * s, top, 0.0]);
        let (e, f) = ([w * s, eaves, d * s], [-w * s, eaves, d * s]);
        sheet(m, [a, f, e, b], [0.0, 0.07, 0.0], c, scale(c, 0.4));
    }
}

/// A roof of four slopes over (-w..w, -w..w), coming to a point.
fn hipped(m: &mut Mesh, w: f32, eaves: f32, top: f32, c: V3) {
    // (In two steps, so that it sweeps up a little at the eaves.)
    let mid = (0.45 * w, eaves + 0.5 * (top - eaves));
    let ring = |r: f32, y: f32, k: usize| {
        let (x, z) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][k % 4];
        [x * r, y, z * r]
    };
    for k in 0..4 {
        let c = shade(c, k * 5 + 3);
        let t = [0.0, 0.08, 0.0];
        let low = [
            ring(w, eaves, k + 1),
            ring(w, eaves, k),
            ring(mid.0, mid.1, k),
            ring(mid.0, mid.1, k + 1),
        ];
        sheet(m, low, t, c, scale(c, 0.4));
        let tip = [0.0, top, 0.0];
        m.tri(ring(mid.0, mid.1, k + 1), ring(mid.0, mid.1, k), tip, c);
    }
}

/// The glass of a lamp and what holds it, its middle at `p`: warm, or cold
/// and waiting.
fn light(m: &mut Mesh, p: V3, s: f32, metal: V3, lit: bool) {
    let at = |x: f32, y: f32, z: f32| add(p, [x * s, y * s, z * s]);
    m.mat = MAT_GLOSS;
    m.tube(
        at(0.0, 0.2, 0.0),
        at(0.0, 0.34, 0.0),
        0.17 * s,
        0.03 * s,
        6,
        metal,
    );
    m.tube(
        at(0.0, -0.2, 0.0),
        at(0.0, -0.16, 0.0),
        0.15 * s,
        0.14 * s,
        6,
        metal,
    );
    for k in 0..6 {
        let (lo, hi) = (
            round(k as f32 / 6.0, 0.13, -0.17),
            round(k as f32 / 6.0, 0.135, 0.21),
        );
        m.tube(
            at(lo[0], lo[1], lo[2]),
            at(hi[0], hi[1], hi[2]),
            0.012 * s,
            0.012 * s,
            4,
            metal,
        );
    }
    m.mat = MAT_LAMP;
    let c = if lit { GLOW } else { scale(COLD, 0.45) };
    let wide = if lit { 0.1 } else { 0.05 };
    m.ellipsoid_in(p, UPRIGHT, [wide * s, 0.15 * s, wide * s], 6, 8, c);
    m.mat = MAT_MATT;
    if lit {
        sparks::halo(m, p, 1.0 * s, scale(GOLD, 0.5), 0.004);
    } else {
        sparks::halo(m, p, 0.32 * s, scale(COLD, 0.5), 0.0022);
    }
}

/// A lamp by the lane, as `land` has them.
pub fn lamp(land: usize, lit: bool) -> Mesh {
    let mut m = of(MAT_MATT);
    let m1 = &mut m;
    match land {
        0 => {
            // A crooked hazel pole, and a horn lantern hung from its fork.
            for k in 0..5 {
                let p = round(k as f32 / 5.0, 0.2, -0.02);
                blob(m1, p, [0.15, 0.13, 0.14], shade(STONE, k * 3));
            }
            let bends = [
                [0.0, -0.4, 0.0],
                [0.05, 0.8, 0.03],
                [-0.03, 1.6, -0.02],
                [0.04, 2.25, -0.12],
                [0.0, 2.6, -0.42],
                [0.0, 2.56, -0.66],
            ];
            for (k, w) in bends.windows(2).enumerate() {
                let r = 0.062 - 0.007 * k as f32;
                m1.tube(w[0], w[1], r, r - 0.007, 7, WOOD);
            }
            m1.tube(bends[3], [0.12, 2.75, 0.12], 0.03, 0.016, 5, WOOD);
            for y in [1.98, 2.02, 2.06] {
                m1.torus([0.01, y, -0.07], UP, 0.045, 0.014, 8, 4, ROPE);
            }
            m1.tube([0.0, 2.56, -0.6], [0.0, 2.38, -0.6], 0.008, 0.008, 4, IRON);
            light(m1, [0.0, 2.05, -0.6], 1.0, [0.2, 0.12, 0.05], lit);
        }
        1 => {
            // A post with a shingled roof of its own over the light.
            m1.mat = MAT_RUBBLE;
            m1.tube([0.0, -0.5, 0.0], [0.0, 0.2, 0.0], 0.24, 0.2, 8, STONE);
            m1.mat = MAT_MATT;
            beam(m1, [0.0, 0.1, 0.0], [0.0, 1.72, 0.0], 0.13, WOOD);
            m1.cuboid([-0.25, 1.7, -0.25], [0.25, 1.77, 0.25], shade(WOOD, 4));
            for (x, z) in [(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)] {
                beam(m1, [x, 1.75, z], [x, 2.3, z], 0.045, WOOD);
                beam(m1, [0.0, 1.38, 0.0], [x, 1.7, z], 0.045, WOOD);
            }
            hipped(m1, 0.44, 2.26, 2.72, [0.16, 0.12, 0.085]);
            blob(
                m1,
                [-0.2, 2.42, 0.18],
                [0.16, 0.05, 0.14],
                [0.06, 0.1, 0.03],
            );
            light(m1, [0.0, 1.99, 0.0], 1.0, BRASS, lit);
        }
        2 => {
            // A pillar of the stone that lies about, slabs over the light.
            m1.mat = MAT_RUBBLE;
            let pale = [0.36, 0.34, 0.31];
            m1.tube([0.0, -0.6, 0.0], [0.0, 1.45, 0.0], 0.36, 0.26, 8, pale);
            m1.mat = MAT_MATT;
            let slab = |m: &mut Mesh, y: f32, w: f32, k: usize| {
                let c = shade(pale, k);
                m.cuboid([-w, y, -w * 0.9], [w * 0.94, y + 0.085, w], c);
            };
            slab(m1, 1.45, 0.36, 2);
            for (k, (x, z)) in [(-0.23, -0.2), (0.22, -0.2), (0.22, 0.22), (-0.23, 0.22)]
                .into_iter()
                .enumerate()
            {
                m1.tube(
                    [x, 1.5, z],
                    [x, 2.02, z],
                    0.075,
                    0.06,
                    6,
                    shade(pale, k * 4),
                );
            }
            slab(m1, 2.0, 0.42, 7);
            slab(m1, 2.085, 0.3, 11);
            blob(m1, [0.03, 2.22, 0.0], [0.17, 0.12, 0.15], shade(pale, 5));
            light(m1, [0.0, 1.76, 0.0], 0.95, IRON, lit);
        }
        3 => {
            // A whitewashed pier with a tiled cap.
            m1.mat = MAT_COAST_PLASTER;
            m1.cuboid([-0.27, -0.6, -0.27], [0.27, 1.4, 0.27], LIME);
            m1.mat = MAT_MATT;
            m1.cuboid([-0.29, -0.5, -0.29], [0.29, 0.22, 0.29], [0.05, 0.17, 0.28]);
            m1.cuboid([-0.32, 1.38, -0.32], [0.32, 1.46, 0.32], scale(LIME, 0.9));
            for (x, z) in [(-0.21, -0.21), (0.21, -0.21), (0.21, 0.21), (-0.21, 0.21)] {
                m1.cuboid(
                    [x - 0.055, 1.44, z - 0.055],
                    [x + 0.055, 2.0, z + 0.055],
                    LIME,
                );
            }
            m1.cuboid([-0.3, 1.98, -0.3], [0.3, 2.05, 0.3], scale(LIME, 0.92));
            hipped(m1, 0.4, 2.05, 2.36, CLAY);
            blob(m1, [0.0, 2.39, 0.0], [0.06, 0.08, 0.06], CLAY);
            light(m1, [0.0, 1.72, 0.0], 1.0, IRON, lit);
        }
        4 => {
            // A paper lantern in a frame of dark cedar.
            let dark = [0.085, 0.045, 0.028];
            m1.tube([0.0, -0.4, 0.0], [0.0, 0.12, 0.0], 0.22, 0.17, 8, STONE);
            beam(m1, [0.0, 0.05, 0.0], [0.0, 1.35, 0.0], 0.1, dark);
            m1.cuboid([-0.24, 1.32, -0.24], [0.24, 1.38, 0.24], dark);
            for (x, z) in [(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)] {
                beam(m1, [x, 1.36, z], [x, 2.0, z], 0.038, dark);
            }
            for y in [1.58, 1.8] {
                for k in 0..4 {
                    let e = [
                        (-0.2, -0.2),
                        (0.2, -0.2),
                        (0.2, 0.2),
                        (-0.2, 0.2),
                        (-0.2, -0.2),
                    ];
                    let (a, b) = (e[k], e[k + 1]);
                    beam(m1, [a.0, y, a.1], [b.0, y, b.1], 0.016, dark);
                }
            }
            hipped(m1, 0.42, 1.97, 2.28, [0.1, 0.085, 0.075]);
            let (mat, c) = if lit {
                (MAT_LAMP, [0.95, 0.5, 0.2])
            } else {
                (MAT_PAPER, [0.2, 0.32, 0.4])
            };
            m1.mat = mat;
            m1.cuboid([-0.18, 1.39, -0.18], [0.18, 1.98, 0.18], c);
            m1.mat = MAT_MATT;
            let p = [0.0, 1.7, 0.0];
            if lit {
                sparks::halo(m1, p, 1.05, scale(GOLD, 0.45), 0.004);
            } else {
                sparks::halo(m1, p, 0.4, scale(COLD, 0.45), 0.0022);
            }
        }
        _ => {
            // A tall pole that shows above the drifts, banded in red.
            blob(m1, [0.0, 0.0, 0.0], [0.62, 0.3, 0.55], SNOW);
            for k in 0..7 {
                let (y0, y1) = (0.1 + 0.4 * k as f32, 0.1 + 0.4 * (k + 1) as f32);
                let c = if k % 2 == 1 { RED } else { shade(GREY_WOOD, k) };
                m1.tube([0.0, y0, 0.0], [0.0, y1, 0.0], 0.062, 0.06, 8, c);
            }
            beam(m1, [0.0, 2.66, 0.1], [0.0, 2.66, -0.66], 0.06, GREY_WOOD);
            beam(m1, [0.0, 2.25, 0.0], [0.0, 2.62, -0.36], 0.045, GREY_WOOD);
            for s in [-1.0f32, 1.0] {
                let up = |x: f32, z: f32, y: f32| [x * s, y, z];
                let c = shade(WOOD, 6);
                let quad = [
                    up(0.0, 0.2, 3.0),
                    up(0.32, 0.2, 2.74),
                    up(0.32, -0.86, 2.74),
                    up(0.0, -0.86, 3.0),
                ];
                let quad = if s > 0.0 {
                    [quad[3], quad[2], quad[1], quad[0]]
                } else {
                    quad
                };
                sheet(m1, quad, [0.0, 0.05, 0.0], c, scale(c, 0.5));
                let snow = quad.map(|p| add(p, [-0.02 * s, 0.07, 0.0]));
                sheet(m1, snow, [0.0, 0.06, 0.0], SNOW, scale(SNOW, 0.8));
            }
            m1.tube([0.0, 2.66, -0.55], [0.0, 2.5, -0.55], 0.01, 0.01, 4, IRON);
            light(m1, [0.0, 2.17, -0.55], 1.0, IRON, lit);
        }
    }
    m
}

/// How far up its lamp a flame is.
pub fn flame_at(land: usize) -> V3 {
    match land {
        0 => [0.0, 2.05, -0.6],
        1 => [0.0, 1.99, 0.0],
        2 => [0.0, 1.76, 0.0],
        3 => [0.0, 1.72, 0.0],
        4 => [0.0, 1.7, 0.0],
        _ => [0.0, 2.17, -0.55],
    }
}

// --- the long view ---------------------------------------------------------

/// A bench with its back to the lane, a spyglass on its stand before it, and
/// something of the land's own to find it by.
pub fn view(land: usize) -> Mesh {
    let mut m = of(MAT_MATT);
    let m1 = &mut m;
    // The bench, behind (its sitter looks out over -z).
    let wood = if land == 3 { shade(WOOD, 3) } else { GREY_WOOD };
    for x in [-0.72, 0.72] {
        if land == 3 || land == 2 {
            m1.mat = MAT_RUBBLE;
            m1.cuboid([x - 0.14, -0.4, 0.62], [x + 0.14, 0.4, 1.04], STONE);
            m1.mat = MAT_MATT;
        } else {
            beam(m1, [x, -0.4, 0.66], [x, 0.42, 0.66], 0.09, wood);
            beam(m1, [x, -0.4, 1.0], [x, 0.95, 1.12], 0.09, wood);
        }
    }
    for (k, z) in [0.64f32, 0.8, 0.96].into_iter().enumerate() {
        m1.cuboid(
            [-0.98, 0.4, z - 0.07],
            [0.98, 0.46, z + 0.07],
            shade(wood, k * 4),
        );
    }
    if land != 3 && land != 2 {
        for y in [0.66, 0.84] {
            beam(m1, [-0.96, y, 1.08], [0.96, y, 1.08], 0.07, shade(wood, 9));
        }
    }
    // The spyglass, on three legs.
    let hub = [1.55, 1.16, -0.5];
    for k in 0..3 {
        let p = round(k as f32 / 3.0 + 0.08, 0.46, -1.4);
        m1.tube(add(hub, p), hub, 0.026, 0.02, 5, WOOD);
    }
    m1.mat = MAT_GLOSS;
    blob(m1, hub, [0.05, 0.06, 0.05], BRASS);
    let along = |t: f32| add(hub, [0.0, 0.08 + 0.1 * t, -0.62 * t]);
    m1.tube(along(-0.55), along(-0.1), 0.032, 0.036, 9, BRASS);
    m1.tube(along(-0.1), along(0.45), 0.045, 0.05, 9, [0.12, 0.05, 0.03]);
    m1.tube(along(0.45), along(0.75), 0.058, 0.062, 9, BRASS);
    m1.disc(
        along(0.76),
        0.055,
        [0.0, 0.16, -0.98],
        9,
        [0.03, 0.06, 0.09],
    );
    m1.mat = MAT_MATT;
    let at = [-2.2, 0.0, 0.3];
    match land {
        0 => {
            // A stile: two steps over a bar of fence.
            for x in [-3.6, -2.7, -1.7, -0.95f32] {
                beam(m1, [x, -0.5, 1.9], [x, 1.2, 1.9], 0.11, shade(WOOD, 5));
            }
            for (a, b) in [(-3.6, -2.7), (-1.7, -0.95)] {
                for y in [0.4, 0.75, 1.08] {
                    beam(m1, [a, y, 1.9], [b, y + 0.02, 1.9], 0.075, shade(WOOD, 8));
                }
            }
            beam(m1, [-2.7, 0.8, 1.9], [-1.7, 0.8, 1.9], 0.09, WOOD);
            for (y, z) in [(0.27, 0.5f32), (0.55, 0.22)] {
                m1.cuboid([-2.42, y, 1.9 - z], [-1.98, y + 0.06, 1.9 + z], GREY_WOOD);
                for s in [-1.0, 1.0] {
                    beam(
                        m1,
                        [-2.2, -0.4, 1.9 + s * z * 0.8],
                        [-2.2, y, 1.9 + s * z * 0.8],
                        0.1,
                        WOOD,
                    );
                }
            }
        }
        1 => {
            // A rail to lean on.
            for x in [-3.4, -2.0, -0.6, 0.8, 2.2f32] {
                beam(m1, [x, -0.6, -1.5], [x, 1.02, -1.5], 0.11, shade(WOOD, 2));
            }
            for y in [0.55, 0.98] {
                beam(m1, [-3.5, y, -1.5], [2.3, y, -1.5], 0.08, shade(WOOD, 7));
            }
            blob(m1, [-3.4, 1.06, -1.5], [0.1, 0.05, 0.09], [0.06, 0.1, 0.03]);
        }
        2 | 5 => {
            // A cairn, taller than anyone who built it.
            let c = if land == 2 {
                [0.35, 0.335, 0.31]
            } else {
                SLATE
            };
            let mut y = -0.2;
            for k in 0..11 {
                let r = 0.95 - 0.078 * k as f32;
                let n = (r * 7.0).max(1.0) as usize;
                for i in 0..n {
                    let a = (i as f32 + 0.5 * (k % 2) as f32) / n as f32;
                    let p = add(at, round(a, r * 0.72, y + 0.05 * own(k * 9 + i)));
                    let wide = 0.24 + 0.05 * own(k * 5 + i);
                    blob(m1, p, [wide, 0.13, wide * 0.9], shade(c, k * 7 + i));
                }
                if r > 0.3 {
                    m1.tube(
                        add(at, [0.0, y - 0.1, 0.0]),
                        add(at, [0.0, y + 0.12, 0.0]),
                        r * 0.7,
                        r * 0.66,
                        7,
                        scale(c, 0.6),
                    );
                }
                y += 0.19;
            }
            if land == 5 {
                blob(m1, add(at, [0.0, y - 0.03, 0.0]), [0.27, 0.1, 0.25], SNOW);
                blob(m1, add(at, [0.1, 0.0, 0.2]), [1.15, 0.2, 1.05], SNOW);
            } else {
                beam(
                    m1,
                    add(at, [0.0, 1.4, 0.0]),
                    add(at, [0.0, 2.9, 0.0]),
                    0.06,
                    GREY_WOOD,
                );
                m1.mat = MAT_FABRIC;
                for (k, c) in [RED, [0.5, 0.4, 0.2], [0.06, 0.12, 0.3]]
                    .into_iter()
                    .enumerate()
                {
                    let y = 2.82 - 0.2 * k as f32;
                    let q = [
                        add(at, [0.03, y, 0.0]),
                        add(at, [0.03, y - 0.17, 0.0]),
                        add(at, [0.5 - 0.05 * k as f32, y - 0.24, 0.1]),
                        add(at, [0.5 - 0.05 * k as f32, y - 0.1, 0.1]),
                    ];
                    sheet(m1, q, [0.0, 0.0, 0.012], c, c);
                }
                m1.mat = MAT_MATT;
            }
        }
        3 => {
            // What is left of something with columns.
            for (k, (x, h)) in [(-3.3, 3.1f32), (-1.9, 1.5), (2.9, 0.7)]
                .into_iter()
                .enumerate()
            {
                let foot = [x, 0.0, 1.5 - 0.6 * (k % 2) as f32];
                let up = |y: f32| add(foot, [0.0, y, 0.0]);
                let c = shade([0.52, 0.48, 0.4], k * 5);
                m1.cuboid(
                    add(foot, [-0.42, -0.5, -0.42]),
                    add(foot, [0.42, 0.14, 0.42]),
                    c,
                );
                m1.tube(up(0.14), up(h), 0.29, 0.25, 12, c);
                m1.torus(up(0.18), UP, 0.3, 0.05, 14, 5, c);
                if k == 0 {
                    m1.tube(up(h), up(h + 0.16), 0.26, 0.4, 12, c);
                    m1.cuboid(
                        add(foot, [-0.42, h + 0.16, -0.42]),
                        add(foot, [0.42, h + 0.3, 0.42]),
                        c,
                    );
                } else {
                    m1.disc(up(h), 0.25, norm([0.15, 1.0, 0.1]), 12, scale(c, 1.1));
                }
            }
            m1.tube(
                [1.2, 0.18, 2.6],
                [2.6, 0.2, 2.1],
                0.26,
                0.25,
                12,
                [0.48, 0.44, 0.37],
            );
        }
        _ => {
            // A gate no higher than it need be.
            for x in [-3.2, -1.2f32] {
                m1.tube(
                    [x, -0.4, 1.7],
                    [x * 0.98 - 0.04, 2.5, 1.7],
                    0.11,
                    0.095,
                    9,
                    RED,
                );
                m1.tube(
                    [x, -0.4, 1.7],
                    [x, 0.2, 1.7],
                    0.15,
                    0.14,
                    9,
                    [0.02, 0.02, 0.022],
                );
            }
            beam(m1, [-3.4, 2.02, 1.7], [-1.0, 2.02, 1.7], 0.13, RED);
            m1.cuboid([-3.75, 2.46, 1.55], [-0.65, 2.6, 1.85], RED);
            m1.cuboid([-3.85, 2.6, 1.5], [-0.55, 2.7, 1.9], [0.03, 0.028, 0.03]);
            m1.mat = MAT_FABRIC;
            for k in 0..3 {
                let x = -2.75 + 0.55 * k as f32;
                m1.mat = MAT_PAPER;
                let q = [
                    [x, 1.93, 1.68],
                    [x, 1.55, 1.68],
                    [x + 0.16, 1.5, 1.68],
                    [x + 0.16, 1.93, 1.68],
                ];
                sheet(
                    m1,
                    q,
                    [0.0, 0.0, -0.012],
                    [0.8, 0.78, 0.7],
                    [0.8, 0.78, 0.7],
                );
            }
            m1.mat = MAT_MATT;
        }
    }
    m
}

// --- those that sing ---------------------------------------------------------

/// How far out from the middle the singers stand, and where each is on the
/// arc (radians from the front, which is open).
pub const RING: f64 = 4.3;
pub fn arc(k: usize) -> f64 {
    std::f64::consts::PI + (k as f64 - 2.0) * 0.72
}

/// The `k`th of five, the deepest the largest. `awake` once their tune has
/// been given back to them.
pub fn singer(land: usize, k: usize, awake: bool) -> Mesh {
    let mut m = of(MAT_MATT);
    let m1 = &mut m;
    let size = 1.0 - 0.13 * k as f32;
    let mark = if awake { GOLD } else { scale(COLD, 0.7) };
    match land {
        0 | 2 | 5 => {
            // Standing stones, each with its sign cut in the face of it.
            let (c, h) = match land {
                0 => ([0.27, 0.265, 0.235], 2.3 * size),
                2 => ([0.4, 0.385, 0.36], 2.1 * size),
                _ => ([0.17, 0.185, 0.22], 2.5 * size),
            };
            let lean = 0.16 * (own(k + land * 7) - 0.5);
            let rings: Vec<(f32, f32)> = match land {
                0 => vec![
                    (-0.6, 0.62),
                    (0.25, 0.6),
                    (0.6, 0.54),
                    (0.88, 0.42),
                    (1.0, 0.2),
                ],
                2 => vec![
                    (-0.6, 0.55),
                    (0.3, 0.52),
                    (0.75, 0.5),
                    (0.97, 0.46),
                    (1.0, 0.4),
                ],
                _ => vec![
                    (-0.6, 0.5),
                    (0.4, 0.5),
                    (0.72, 0.42),
                    (0.92, 0.24),
                    (1.0, 0.06),
                ],
            };
            const N: usize = 9;
            let at = |j: usize, i: usize| {
                let (y, r) = rings[j];
                let a = i as f32 / N as f32 * TAU;
                let rough = 1.0 + 0.16 * (own(i % N + 13 * j + 29 * k) - 0.5);
                let deep = if land == 2 { 0.2 } else { 0.36 };
                let up = if y < 0.0 { y } else { y * h };
                [
                    r * size * rough * a.cos() + lean * up,
                    up,
                    r * deep / 0.6 * rough * a.sin() + 0.06 * up,
                ]
            };
            for j in 0..rings.len() - 1 {
                for i in 0..N {
                    let c = shade(c, j * 3 + i + k * 5);
                    m1.quad(at(j, i), at(j + 1, i), at(j + 1, i + 1), at(j, i + 1), c);
                }
            }
            let top = [lean * h, h + 0.02, 0.06 * h];
            for i in 0..N {
                m1.tri(
                    at(rings.len() - 1, i),
                    top,
                    at(rings.len() - 1, i + 1),
                    scale(c, 1.1),
                );
            }
            if land == 5 {
                blob(
                    m1,
                    [lean * h * 0.95, h * 0.985, 0.05],
                    [0.14, 0.07, 0.13],
                    SNOW,
                );
                blob(m1, [0.0, 0.0, -0.1], [0.8, 0.2, 0.62], SNOW);
            } else {
                for i in 0..5 {
                    let p = round(own(i + k * 3), 0.62 * size, -0.03);
                    blob(m1, p, [0.13, 0.1, 0.12], shade(c, i + 2));
                }
            }
            // Its sign: a stroke for each place it is from the deepest.
            let deep = if land == 2 { 0.2 } else { 0.36 };
            let face = |x: f32, y: f32| {
                let j = rings.iter().rposition(|r| r.0 * h <= y).unwrap_or(0);
                let (a, b) = (rings[j], rings[(j + 1).min(rings.len() - 1)]);
                let u = ((y - a.0 * h) / ((b.0 - a.0) * h).max(1e-3)).clamp(0.0, 1.0);
                let r = (a.1 + (b.1 - a.1) * u) * deep / 0.6;
                [x + lean * y, y, 0.06 * y - 1.1 * r]
            };
            m1.mat = MAT_LAMP;
            let y = 0.62 * h;
            m1.torus(face(0.0, y), [0.0, 0.05, -1.0], 0.13, 0.02, 14, 4, mark);
            for i in 0..=k {
                let x = 0.075 * (i as f32 - k as f32 / 2.0);
                m1.tube(face(x, y - 0.24), face(x, y - 0.42), 0.014, 0.014, 4, mark);
            }
            m1.mat = MAT_MATT;
        }
        1 | 4 => {
            // Bells under a small roof each; at Sakura Lake they are glass.
            let wood = if land == 4 {
                [0.085, 0.045, 0.028]
            } else {
                WOOD
            };
            let h = 1.55 + 0.75 * size;
            beam(m1, [0.0, -0.5, 0.2], [0.0, h, 0.2], 0.12, wood);
            beam(
                m1,
                [0.0, h - 0.08, 0.26],
                [0.0, h - 0.08, -0.52],
                0.08,
                wood,
            );
            beam(m1, [0.0, h - 0.5, 0.16], [0.0, h - 0.12, -0.2], 0.06, wood);
            let roof = if land == 4 {
                [0.1, 0.085, 0.075]
            } else {
                [0.16, 0.12, 0.085]
            };
            for s in [-1.0f32, 1.0] {
                let mut q = [
                    [0.0, h + 0.22, -0.72],
                    [0.42 * s, h, -0.72],
                    [0.42 * s, h, 0.42],
                    [0.0, h + 0.22, 0.42],
                ];
                if s < 0.0 {
                    q.reverse();
                }
                sheet(m1, q, [0.0, 0.045, 0.0], roof, scale(roof, 0.45));
            }
            let p = [0.0, h - 0.24, -0.42];
            m1.tube(p, add(p, [0.0, 0.14, 0.0]), 0.012, 0.012, 4, ROPE);
            if land == 4 {
                m1.mat = MAT_GLOSS;
                let c = [
                    [0.1, 0.3, 0.42],
                    [0.35, 0.12, 0.2],
                    [0.12, 0.34, 0.24],
                    [0.4, 0.28, 0.1],
                    [0.26, 0.2, 0.42],
                ][k];
                blob(
                    m1,
                    add(p, [0.0, -0.15 * size, 0.0]),
                    [0.19 * size, 0.17 * size, 0.19 * size],
                    c,
                );
                m1.torus(
                    add(p, [0.0, -0.27 * size, 0.0]),
                    UP,
                    0.13 * size,
                    0.012,
                    12,
                    4,
                    scale(c, 1.6),
                );
                m1.mat = MAT_PAPER;
                let y = p[1] - 0.42 * size;
                let q = [
                    [-0.06, y, -0.42],
                    [-0.06, y - 0.34, -0.42],
                    [0.06, y - 0.34, -0.42],
                    [0.06, y, -0.42],
                ];
                sheet(m1, q, [0.0, 0.0, -0.01], [0.85, 0.8, 0.7], [0.85, 0.8, 0.7]);
                m1.mat = MAT_MATT;
                m1.tube(
                    add(p, [0.0, -0.2 * size, 0.0]),
                    [0.0, y, -0.42],
                    0.005,
                    0.005,
                    3,
                    ROPE,
                );
            } else {
                hung_bell(m1, p, 0.26 * size, BRONZE);
            }
            m1.mat = MAT_LAMP;
            for i in 0..=k {
                let y = 1.35 - 0.1 * i as f32;
                m1.cuboid([-0.05, y, 0.105], [0.05, y + 0.035, 0.13], mark);
            }
            m1.mat = MAT_MATT;
        }
        _ => {
            // Tall jars for the sea wind to blow across.
            let s = 1.35 * size;
            let c = shade(CLAY, k * 4 + 1);
            m1.mat = MAT_COAST_PLASTER;
            m1.cuboid([-0.42, -0.6, -0.42], [0.42, 0.3, 0.42], LIME);
            m1.mat = MAT_MATT;
            let line = [
                (0.0, 0.14),
                (0.12, 0.24),
                (0.42, 0.37),
                (0.72, 0.36),
                (0.95, 0.22),
                (1.08, 0.13),
                (1.26, 0.12),
                (1.34, 0.18),
            ];
            for (j, w) in line.windows(2).enumerate() {
                let y = |v: f32| 0.3 + v * s;
                let c = if j == 3 { [0.5, 0.42, 0.28] } else { c };
                m1.tube(
                    [0.0, y(w[0].0), 0.0],
                    [0.0, y(w[1].0), 0.0],
                    w[0].1 * s,
                    w[1].1 * s,
                    16,
                    c,
                );
            }
            m1.disc(
                [0.0, 0.3 + 1.32 * s, 0.0],
                0.15 * s,
                UP,
                12,
                [0.02, 0.012, 0.01],
            );
            for x in [-1.0f32, 1.0] {
                let p = [
                    [0.12 * x * s, 0.3 + 1.2 * s, 0.0],
                    [0.34 * x * s, 0.3 + 1.14 * s, 0.0],
                    [0.33 * x * s, 0.3 + 0.86 * s, 0.0],
                ];
                m1.tube(p[0], p[1], 0.03 * s, 0.03 * s, 6, c);
                m1.tube(p[1], p[2], 0.03 * s, 0.03 * s, 6, c);
            }
            m1.mat = MAT_LAMP;
            for i in 0..=k {
                let a = 0.75 + 0.05 * (i as f32 - k as f32 / 2.0);
                let (r, y) = (0.373 * s, 0.3 + 0.57 * s);
                let p = round(a, r, y);
                m1.tube(
                    add(p, [0.0, -0.07 * s, 0.0]),
                    add(p, [0.0, 0.07 * s, 0.0]),
                    0.014,
                    0.014,
                    4,
                    mark,
                );
            }
            m1.mat = MAT_MATT;
        }
    }
    if awake {
        sparks::halo(m1, [0.0, 1.3 * size, -0.35], 0.5, scale(GOLD, 0.22), 0.0);
    }
    m
}

/// A bell hung from `p`, `r` across its mouth to each side.
fn hung_bell(m: &mut Mesh, p: V3, r: f32, c: V3) {
    m.mat = MAT_GLOSS;
    let line = [
        (0.0, 0.1),
        (-0.1, 0.42),
        (-0.35, 0.56),
        (-0.95, 0.68),
        (-1.3, 0.86),
        (-1.5, 1.0),
    ];
    for w in line.windows(2) {
        let y = |v: f32| add(p, [0.0, v * r, 0.0]);
        m.tube(y(w[1].0), y(w[0].0), w[1].1 * r, w[0].1 * r, 16, c);
    }
    m.torus(
        add(p, [0.0, -1.46 * r, 0.0]),
        UP,
        0.97 * r,
        0.06 * r,
        18,
        5,
        scale(c, 1.25),
    );
    m.torus(
        add(p, [0.0, -0.42 * r, 0.0]),
        UP,
        0.58 * r,
        0.03 * r,
        16,
        4,
        scale(c, 1.25),
    );
    m.disc(
        add(p, [0.0, -1.46 * r, 0.0]),
        0.93 * r,
        [0.0, -1.0, 0.0],
        14,
        [0.02, 0.012, 0.006],
    );
    m.tube(
        add(p, [0.0, -0.9 * r, 0.0]),
        add(p, [0.0, -1.62 * r, 0.0]),
        0.05 * r,
        0.12 * r,
        6,
        IRON,
    );
    m.mat = MAT_MATT;
}

// --- the bell ----------------------------------------------------------------

/// What the bell by the lane hangs in, and how high.
pub fn bell_frame(land: usize) -> Mesh {
    let mut m = of(MAT_MATT);
    let m1 = &mut m;
    let top = HOOK[land] as f32;
    match land {
        2 | 3 => {
            // An arch in a piece of wall.
            let (mat, c) = if land == 3 {
                (MAT_COAST_PLASTER, LIME)
            } else {
                (MAT_RUBBLE, [0.36, 0.345, 0.32])
            };
            m1.mat = mat;
            for x in [-1.0f32, 1.0] {
                let (a, b) = (0.72f32, 1.34f32);
                m1.cuboid(
                    [(a * x).min(b * x), -0.7, -0.3],
                    [(a * x).max(b * x), top - 0.2, 0.3],
                    c,
                );
            }
            // (The arch itself, in wedges.)
            const N: usize = 9;
            let at = |i: usize, r: f32, z: f32| {
                let a = i as f32 / N as f32 * TAU / 2.0;
                [-r * a.cos(), top - 0.2 + (r * a.sin()) * 0.72, z]
            };
            for i in 0..N {
                let c = shade(c, i * 3 + 2);
                m1.quad(
                    at(i, 0.72, -0.3),
                    at(i, 1.34, -0.3),
                    at(i + 1, 1.34, -0.3),
                    at(i + 1, 0.72, -0.3),
                    c,
                );
                m1.quad(
                    at(i + 1, 0.72, 0.3),
                    at(i + 1, 1.34, 0.3),
                    at(i, 1.34, 0.3),
                    at(i, 0.72, 0.3),
                    c,
                );
                m1.quad(
                    at(i, 1.34, -0.3),
                    at(i, 1.34, 0.3),
                    at(i + 1, 1.34, 0.3),
                    at(i + 1, 1.34, -0.3),
                    c,
                );
                m1.quad(
                    at(i, 0.72, 0.3),
                    at(i, 0.72, -0.3),
                    at(i + 1, 0.72, -0.3),
                    at(i + 1, 0.72, 0.3),
                    scale(c, 0.7),
                );
            }
            m1.mat = MAT_MATT;
            if land == 3 {
                m1.cuboid([-1.42, -0.5, -0.36], [-0.66, 0.2, 0.36], [0.05, 0.17, 0.28]);
                m1.cuboid([0.66, -0.5, -0.36], [1.42, 0.2, 0.36], [0.05, 0.17, 0.28]);
                blob(m1, [0.0, top + 0.9, 0.0], [0.13, 0.17, 0.13], CLAY);
            } else {
                for k in 0..7 {
                    let p = round(own(k), 1.5, -0.05);
                    blob(m1, p, [0.28, 0.2, 0.24], shade(c, k * 5));
                }
            }
            beam(m1, [-0.8, top, 0.0], [0.8, top, 0.0], 0.11, WOOD);
        }
        4 => {
            // Four cedar posts, leaning in, and a roof that turns up.
            let dark = [0.085, 0.045, 0.028];
            m1.mat = MAT_RUBBLE;
            m1.cuboid([-1.5, -0.7, -1.5], [1.5, 0.16, 1.5], STONE);
            m1.mat = MAT_MATT;
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0f32)] {
                m1.tube(
                    [1.15 * x, 0.1, 1.15 * z],
                    [0.95 * x, top + 0.1, 0.95 * z],
                    0.09,
                    0.08,
                    8,
                    dark,
                );
            }
            for s in [-1.0f32, 1.0] {
                beam(
                    m1,
                    [-1.2, top + 0.05, 0.95 * s],
                    [1.2, top + 0.05, 0.95 * s],
                    0.1,
                    dark,
                );
                beam(
                    m1,
                    [0.95 * s, top + 0.05, -1.2],
                    [0.95 * s, top + 0.05, 1.2],
                    0.1,
                    dark,
                );
                beam(m1, [-1.0, 0.7, 1.05 * s], [1.0, 0.7, 1.05 * s], 0.06, dark);
            }
            beam(m1, [-1.1, top, 0.0], [1.1, top, 0.0], 0.13, dark);
            m1.mat = MAT_THATCH;
            hipped(m1, 1.85, top + 0.02, top + 1.15, [0.2, 0.15, 0.09]);
            m1.mat = MAT_MATT;
            blob(m1, [0.0, top + 1.17, 0.0], [0.12, 0.14, 0.12], dark);
            // The beam it is struck with, on its ropes.
            m1.tube([0.0, 1.35, 1.75], [0.0, 1.35, 0.72], 0.075, 0.08, 8, WOOD);
            for z in [0.9, 1.6] {
                m1.tube(
                    [0.0, 1.4, z],
                    [0.0, top + 0.1, z * 0.62],
                    0.012,
                    0.012,
                    4,
                    ROPE,
                );
            }
        }
        _ => {
            // Two posts, a beam, and a little roof over it.
            let wood = if land == 5 { [0.1, 0.06, 0.04] } else { WOOD };
            for x in [-1.0f32, 1.0] {
                beam(m1, [x, -0.7, 0.0], [x, top + 0.1, 0.0], 0.17, wood);
                for z in [-0.75f32, 0.75] {
                    beam(m1, [x, 0.0, z], [x, 1.1, 0.0], 0.1, wood);
                }
                beam(
                    m1,
                    [x, top - 0.55, 0.0],
                    [0.5 * x, top - 0.02, 0.0],
                    0.09,
                    wood,
                );
            }
            beam(m1, [-1.2, top, 0.0], [1.2, top, 0.0], 0.17, wood);
            let c = if land == 1 {
                [0.16, 0.12, 0.085]
            } else {
                [0.2, 0.13, 0.075]
            };
            m1.mat = MAT_THATCH;
            if land != 0 {
                m1.mat = MAT_MATT;
            }
            gable(
                m1,
                1.45,
                0.72,
                top + 0.05,
                top + 0.62,
                if land == 0 { [0.4, 0.31, 0.18] } else { c },
            );
            m1.mat = MAT_MATT;
            if land == 5 {
                gable(m1, 1.4, 0.64, top + 0.19, top + 0.72, SNOW);
                for x in [-1.45f32, 1.45] {
                    // (A beast's head at each end of the ridge.)
                    let s = x.signum();
                    m1.tube(
                        [x, top + 0.62, 0.0],
                        [x + 0.3 * s, top + 1.0, 0.0],
                        0.07,
                        0.055,
                        6,
                        wood,
                    );
                    m1.tube(
                        [x + 0.3 * s, top + 1.0, 0.0],
                        [x + 0.62 * s, top + 0.96, 0.0],
                        0.065,
                        0.02,
                        6,
                        wood,
                    );
                }
                blob(m1, [0.0, -0.02, 0.0], [1.7, 0.16, 1.0], SNOW);
            }
        }
    }
    m
}

/// How high the bell's beam is, land by land (m).
pub const HOOK: [f64; 6] = [2.5, 2.5, 2.6, 2.6, 2.5, 2.7];

/// The bell and its rope, hung from nought and swung by `a` (radians).
pub fn bell(land: usize, a: f32) -> Mesh {
    let mut m = Mesh::default();
    let r = [0.42, 0.4, 0.44, 0.38, 0.55, 0.42][land];
    let c = match land {
        2 => [0.34, 0.24, 0.12],
        4 => [0.11, 0.15, 0.12],
        5 => [0.2, 0.17, 0.15],
        _ => BRONZE,
    };
    hung_bell(&mut m, [0.0, -0.08, 0.0], r, c);
    m.tube([0.0, 0.0, 0.0], [0.0, -0.1, 0.0], 0.05, 0.05, 6, IRON);
    if land != 4 {
        let low = -1.62 * r - 0.08;
        m.tube(
            [0.0, low, 0.0],
            [0.0, low - 0.62, 0.0],
            0.014,
            0.014,
            5,
            ROPE,
        );
        m.ellipsoid_in(
            [0.0, low - 0.66, 0.0],
            UPRIGHT,
            [0.04, 0.07, 0.04],
            5,
            7,
            RED,
        );
    }
    // (To and fro: about the beam, which runs along x.)
    let (s, c) = a.sin_cos();
    for v in m.v.chunks_exact_mut(VERTEX_STRIDE) {
        for k in [1, 4] {
            let (y, z) = (v[k], v[k + 1]);
            (v[k], v[k + 1]) = (c * y - s * z, s * y + c * z);
        }
    }
    m
}

// --- a roof and a fire ---------------------------------------------------------

/// Somewhere to be out of the weather, open towards the fire before it.
pub fn shelter(land: usize) -> Mesh {
    let mut m = of(MAT_MATT);
    let m1 = &mut m;
    match land {
        0 => {
            // A shepherd's hut on wheels.
            for (x, z) in [(-1.1, -0.72), (1.1, -0.72), (-1.1, 0.72), (1.1, 0.72f32)] {
                m1.torus([x, 0.36, z], [0.0, 0.0, 1.0], 0.33, 0.045, 18, 6, IRON);
                for k in 0..6 {
                    let (s, c) = (k as f32 / 6.0 * TAU).sin_cos();
                    m1.tube(
                        [x, 0.36, z],
                        [x + 0.32 * c, 0.36 + 0.32 * s, z],
                        0.02,
                        0.02,
                        4,
                        WOOD,
                    );
                }
                m1.tube([x, 0.36, z * 0.9], [x, 0.36, z * 1.08], 0.07, 0.07, 8, IRON);
            }
            beam(m1, [-1.7, 0.6, 0.0], [1.9, 0.6, 0.0], 0.16, WOOD);
            m1.mat = MAT_BOARDS;
            m1.cuboid([-1.6, 0.66, -0.95], [1.6, 2.35, 0.95], [0.12, 0.2, 0.17]);
            m1.mat = MAT_MATT;
            // The roof, curved, of tarred boards.
            const N: usize = 8;
            let rib = |i: usize, x: f32| {
                let u = i as f32 / N as f32 * 2.0 - 1.0;
                [x, 2.33 + 0.5 * (1.0 - u * u), 1.12 * u]
            };
            for i in 0..N {
                let c = shade([0.09, 0.075, 0.065], i * 5);
                let q = [
                    rib(i, -1.75),
                    rib(i + 1, -1.75),
                    rib(i + 1, 1.75),
                    rib(i, 1.75),
                ];
                sheet(m1, q, [0.0, 0.05, 0.0], c, scale(c, 0.5));
                for (x, a, b) in [(-1.6, i, i + 1), (1.6, i + 1, i)] {
                    let (p, q) = (rib(a, x), rib(b, x));
                    let z = |v: f32| v.clamp(-0.95, 0.95);
                    m1.quad(
                        [x, 2.3, z(p[2])],
                        [x, 2.3, z(q[2])],
                        [x, q[1] - 0.03, z(q[2])],
                        [x, p[1] - 0.03, z(p[2])],
                        [0.1, 0.17, 0.145],
                    );
                }
            }
            // Door, steps, window and stove pipe.
            m1.cuboid([0.35, 0.68, -0.99], [1.1, 2.2, -0.94], shade(WOOD, 6));
            m1.mat = MAT_GLOSS;
            blob(m1, [0.46, 1.4, -1.01], [0.035; 3], BRASS);
            m1.mat = MAT_MATT;
            for (k, z) in [(0, -1.2f32), (1, -1.48)] {
                let y = 0.46 - 0.23 * k as f32;
                m1.cuboid([0.4, y - 0.06, z - 0.16], [1.05, y, z + 0.16], GREY_WOOD);
                for x in [0.44, 0.98] {
                    beam(m1, [x, -0.4, z], [x, y, z], 0.06, WOOD);
                }
            }
            m1.cuboid(
                [-1.05, 1.3, -0.985],
                [-0.25, 1.95, -0.945],
                scale(LIME, 0.9),
            );
            m1.mat = MAT_WINDOW;
            m1.cuboid([-0.98, 1.37, -1.0], [-0.32, 1.88, -0.98], [1.0, 0.55, 0.2]);
            m1.mat = MAT_MATT;
            beam(m1, [-0.65, 1.37, -1.005], [-0.65, 1.88, -1.005], 0.03, LIME);
            beam(m1, [-0.98, 1.62, -1.005], [-0.32, 1.62, -1.005], 0.03, LIME);
            m1.tube([-1.0, 2.6, 0.3], [-1.0, 3.4, 0.3], 0.07, 0.07, 8, IRON);
            m1.tube([-1.0, 3.4, 0.3], [-1.0, 3.5, 0.3], 0.13, 0.02, 8, IRON);
            sparks::halo(m1, [-0.65, 1.62, -1.1], 0.8, scale(GOLD, 0.2), 0.002);
        }
        4 => {
            // A tea house with no walls: four posts, thatch and a mat.
            let dark = [0.085, 0.045, 0.028];
            m1.mat = MAT_RUBBLE;
            m1.cuboid([-1.75, -0.6, -1.4], [1.75, 0.12, 1.6], STONE);
            m1.mat = MAT_MATT;
            m1.cuboid([-1.6, 0.12, -0.55], [1.6, 0.46, 1.45], dark);
            for k in 0..3 {
                let x = -1.55 + 1.04 * k as f32;
                m1.cuboid(
                    [x, 0.46, -0.5],
                    [x + 1.0, 0.5, 1.4],
                    shade([0.3, 0.32, 0.14], k * 5),
                );
            }
            for (x, z) in [(-1.5, -1.2), (1.5, -1.2), (1.5, 1.4), (-1.5, 1.4f32)] {
                m1.tube([x, 0.0, z], [x, 2.35, z], 0.075, 0.07, 8, dark);
            }
            for z in [-1.2, 1.4f32] {
                beam(m1, [-1.75, 2.3, z], [1.75, 2.3, z], 0.1, dark);
            }
            for x in [-1.5, 1.5f32] {
                beam(m1, [x, 2.3, -1.45], [x, 2.3, 1.65], 0.1, dark);
            }
            m1.mat = MAT_THATCH;
            let from = m1.v.len();
            hipped(m1, 2.35, 2.25, 3.75, [0.24, 0.18, 0.1]);
            for v in m1.v[from..].chunks_exact_mut(VERTEX_STRIDE) {
                v[2] += 0.1;
            }
            // A low table, and what is on it.
            m1.mat = MAT_MATT;
            m1.cuboid([-0.45, 0.5, 0.3], [0.45, 0.76, 0.8], shade(dark, 6));
            m1.mat = MAT_GLOSS;
            blob(m1, [-0.15, 0.86, 0.55], [0.13, 0.1, 0.13], IRON);
            for x in [0.12, 0.3] {
                m1.tube(
                    [x, 0.76, 0.5],
                    [x, 0.84, 0.5],
                    0.035,
                    0.05,
                    8,
                    [0.3, 0.36, 0.34],
                );
            }
            m1.mat = MAT_LAMP;
            for x in [-1.5f32, 1.5] {
                m1.ellipsoid_in(
                    [x, 1.85, -1.42],
                    UPRIGHT,
                    [0.15, 0.2, 0.15],
                    7,
                    10,
                    [0.95, 0.3, 0.12],
                );
                sparks::halo(m1, [x, 1.85, -1.42], 0.7, scale(GOLD, 0.3), 0.003);
            }
            m1.mat = MAT_MATT;
            for x in [-1.5f32, 1.5] {
                m1.tube([x, 2.05, -1.42], [x, 2.25, -1.42], 0.01, 0.01, 4, ROPE);
                m1.tube([x, 2.03, -1.42], [x, 2.07, -1.42], 0.09, 0.07, 8, dark);
                m1.tube([x, 1.63, -1.42], [x, 1.67, -1.42], 0.07, 0.09, 8, dark);
            }
        }
        3 => {
            // Striped cloth on four poles, cushions and jars in its shade.
            let poles = [
                (-1.7, -1.3, 2.25f32),
                (1.7, -1.3, 2.25),
                (1.7, 1.3, 1.75),
                (-1.7, 1.3, 1.75),
            ];
            for (x, z, h) in poles {
                m1.tube([x, -0.6, z], [x, h + 0.12, z], 0.05, 0.042, 7, GREY_WOOD);
                let out = [x * 1.55, -0.02, z * 1.5];
                m1.tube([x, h, z], out, 0.012, 0.012, 4, ROPE);
                m1.tube(
                    add(out, [0.0, -0.2, 0.0]),
                    add(out, [0.0, 0.16, 0.0]),
                    0.03,
                    0.02,
                    5,
                    WOOD,
                );
            }
            m1.mat = MAT_FABRIC;
            const W: usize = 10;
            const D: usize = 5;
            let at = |i: usize, j: usize| {
                let (u, v) = (i as f32 / W as f32, j as f32 / D as f32);
                let sag = 0.3 * (4.0 * u * (1.0 - u)) * 0.6 + 0.12 * (4.0 * v * (1.0 - v));
                [-1.8 + 3.6 * u, 2.3 - 0.5 * v - sag, -1.42 + 2.84 * v]
            };
            for i in 0..W {
                let c = if i % 2 == 0 {
                    [0.62, 0.55, 0.42]
                } else {
                    [0.5, 0.13, 0.05]
                };
                for j in 0..D {
                    let q = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
                    sheet(m1, q, [0.0, 0.015, 0.0], c, scale(c, 0.7));
                }
                let (a, b) = (at(i, 0), at(i + 1, 0));
                let mid = scale(add(a, b), 0.5);
                let tip = add(mid, [0.0, -0.26, -0.02]);
                m1.tri(a, b, tip, c);
                m1.tri(b, a, tip, scale(c, 0.8));
            }
            // A rug, and cushions.
            m1.cuboid([-1.35, -0.1, -0.7], [1.35, 0.035, 1.05], [0.3, 0.06, 0.05]);
            m1.cuboid([-1.2, -0.05, -0.56], [1.2, 0.045, 0.91], [0.42, 0.28, 0.12]);
            for (k, (x, z)) in [(-0.8, 0.5), (0.1, 0.7), (0.9, 0.4), (-0.3, -0.2f32)]
                .into_iter()
                .enumerate()
            {
                let c = [
                    [0.05, 0.2, 0.3],
                    [0.5, 0.2, 0.04],
                    [0.32, 0.05, 0.09],
                    [0.48, 0.38, 0.2],
                ][k];
                blob(m1, [x, 0.13, z], [0.32, 0.13, 0.27], c);
            }
            m1.mat = MAT_MATT;
            for (k, (x, z, s)) in [(1.45, 0.95, 0.8f32), (1.2, 1.2, 0.6), (-1.5, 1.0, 0.7)]
                .into_iter()
                .enumerate()
            {
                let line = [
                    (0.0, 0.1),
                    (0.3, 0.26),
                    (0.6, 0.24),
                    (0.82, 0.1),
                    (0.95, 0.13),
                ];
                for w in line.windows(2) {
                    m1.tube(
                        [x, w[0].0 * s, z],
                        [x, w[1].0 * s, z],
                        w[0].1 * s,
                        w[1].1 * s,
                        12,
                        shade(CLAY, k * 6),
                    );
                }
            }
        }
        5 => {
            // A tent of hides on poles, its door open to the fire.
            const N: usize = 14;
            let foot = |k: usize| round((k as f32 + 0.5) / N as f32 - 0.25, 2.1, -0.1);
            let top = |k: usize| round((k as f32 + 0.5) / N as f32 - 0.25, 0.26, 3.05);
            m1.mat = MAT_FABRIC;
            for k in 0..N {
                // (The door is where the first two would be.)
                let c = shade([0.36, 0.27, 0.17], k * 3 + 1);
                let (mut a, b) = (foot(k), foot(k + 1));
                if k == N - 1 {
                    a = foot(k);
                }
                if k == 0 || k == N - 1 {
                    // Drawn back to either side.
                    let s = if k == 0 { 1.0 } else { -1.0 };
                    let (low, high) = if k == 0 { (b, top(k + 1)) } else { (a, top(k)) };
                    let fold = add(low, [-0.5 * s, 0.0, -0.32]);
                    let q = if k == 0 {
                        [low, high, add(high, [-0.05, -0.2, -0.05]), fold]
                    } else {
                        [fold, add(high, [0.05, -0.2, -0.05]), high, low]
                    };
                    sheet(m1, q, [0.0, 0.0, -0.02], c, scale(c, 0.6));
                    continue;
                }
                let q = [a, top(k), top(k + 1), b];
                let inward = scale(norm([a[0] + b[0], 0.0, a[2] + b[2]]), 0.03);
                sheet(m1, q, inward, c, scale(c, 0.55));
                // A band of red about it.
                let up =
                    |p: V3, q: V3, t: f32| add(add(p, scale(sub(q, p), t)), scale(inward, 0.6));
                m1.quad(
                    up(a, top(k), 0.3),
                    up(a, top(k), 0.36),
                    up(b, top(k + 1), 0.36),
                    up(b, top(k + 1), 0.3),
                    RED,
                );
            }
            m1.mat = MAT_MATT;
            for k in 0..7 {
                let a = k as f32 / 7.0 + 0.04;
                m1.tube(
                    round(a, 2.0, -0.1),
                    round(a + 0.5, 0.42, 3.75),
                    0.04,
                    0.028,
                    5,
                    GREY_WOOD,
                );
            }
            for k in 2..N - 1 {
                let p = foot(k);
                blob(m1, scale(p, 1.03), [0.5, 0.2, 0.42], SNOW);
            }
            // Furs within.
            blob(m1, [0.0, 0.05, 0.6], [1.3, 0.13, 0.8], [0.3, 0.25, 0.2]);
            blob(
                m1,
                [-0.7, 0.14, 0.2],
                [0.55, 0.12, 0.45],
                [0.46, 0.42, 0.36],
            );
        }
        _ => {
            // Three walls and a roof: logs by the lakes, stone on the pass.
            let stone = land == 2;
            let (mat, c) = if stone {
                (MAT_RUBBLE, [0.36, 0.345, 0.32])
            } else {
                (MAT_LOGS, shade(WOOD, 4))
            };
            m1.mat = mat;
            let t = if stone { 0.42 } else { 0.26 };
            m1.cuboid([-1.9, -0.7, 1.4 - t], [1.9, 1.85, 1.4], c);
            for s in [-1.0f32, 1.0] {
                let (a, b) = (1.9 * s, (1.9 - t) * s);
                m1.cuboid([a.min(b), -0.7, -1.0], [a.max(b), 1.85, 1.4], c);
                // The ends, up to the ridge.
                let x = 1.9 * s;
                let (p, q, r) = ([x, 1.84, -1.0], [x, 1.84, 1.4], [x, 2.84, 0.2]);
                let y = (1.9 - t) * s;
                let (p2, q2, r2) = ([y, 1.84, -1.0], [y, 1.84, 1.4], [y, 2.84, 0.2]);
                if s > 0.0 {
                    m1.tri(p, r, q, c);
                    m1.tri(p2, q2, r2, scale(c, 0.8));
                } else {
                    m1.tri(p, q, r, c);
                    m1.tri(p2, r2, q2, scale(c, 0.8));
                }
            }
            m1.mat = MAT_MATT;
            beam(m1, [-1.95, 1.86, -0.95], [1.95, 1.86, -0.95], 0.16, WOOD);
            // Slabs or shingles, in courses.
            let roof = if stone { SLATE } else { [0.16, 0.12, 0.085] };
            for s in [-1.0f32, 1.0] {
                for row in 0..5 {
                    let (a, b) = (row as f32 / 5.0, (row as f32 + 1.15) / 5.0);
                    let at =
                        |x: f32, u: f32, up: f32| [x, 2.98 - 1.22 * u + up, 0.2 + s * 1.62 * u];
                    for k in 0..9 {
                        let x = |k: usize| -2.15 + 4.3 * k as f32 / 9.0;
                        let c = shade(roof, row * 11 + k * 5);
                        let mut q = [
                            at(x(k), a, 0.0),
                            at(x(k), b, 0.06),
                            at(x(k + 1) - 0.02, b, 0.06),
                            at(x(k + 1) - 0.02, a, 0.0),
                        ];
                        if s < 0.0 {
                            q.reverse();
                        }
                        m1.quad(q[0], q[1], q[2], q[3], c);
                    }
                }
                let at = |x: f32, u: f32| [x, 2.9 - 1.22 * u, 0.2 + s * 1.6 * u];
                let mut q = [at(-2.1, 0.0), at(2.1, 0.0), at(2.1, 1.0), at(-2.1, 1.0)];
                if s < 0.0 {
                    q.reverse();
                }
                m1.quad(q[0], q[1], q[2], q[3], scale(WOOD, 0.45));
            }
            beam(m1, [-2.18, 3.0, 0.2], [2.18, 3.0, 0.2], 0.1, WOOD);
            // A shelf to sleep on, and a blanket left for whoever is next.
            m1.cuboid([-1.6, 0.38, 0.35], [1.6, 0.46, 1.1], GREY_WOOD);
            for x in [-1.4, 0.0, 1.4] {
                beam(m1, [x, -0.3, 0.42], [x, 0.4, 0.42], 0.09, WOOD);
            }
            m1.mat = MAT_FABRIC;
            let c = if stone { RED } else { [0.05, 0.13, 0.12] };
            m1.cuboid([0.75, 0.46, 0.45], [1.45, 0.62, 1.0], c);
            m1.cuboid([0.75, 0.52, 0.44], [1.45, 0.55, 1.01], [0.52, 0.46, 0.34]);
            m1.mat = MAT_MATT;
            // Firewood along the back.
            for k in 0..14 {
                let (x, y) = (-1.45 + 0.19 * (k % 7) as f32, 0.02 + 0.17 * (k / 7) as f32);
                m1.tube(
                    [x, y, 0.55],
                    [x, y, 1.05],
                    0.085,
                    0.085,
                    7,
                    shade(WOOD, k * 3),
                );
            }
            // A light left burning.
            light(m1, [-1.1, 1.52, -0.8], 0.8, BRASS, true);
            m1.tube([-1.1, 1.78, -0.8], [-1.1, 1.84, -0.9], 0.01, 0.01, 4, IRON);
        }
    }
    m
}

/// A fire in a ring of stones, and a log on either side to sit on.
pub fn fireside(land: usize, burns: bool) -> Mesh {
    let mut m = of(MAT_MATT);
    let m1 = &mut m;
    let c = scale(if land == 5 { SLATE } else { STONE }, 0.6);
    for k in 0..10 {
        let p = round(k as f32 / 10.0, 0.62, 0.06);
        blob(m1, p, [0.18, 0.15 + 0.05 * own(k), 0.17], shade(c, k * 3));
    }
    m1.disc([0.0, 0.05, 0.0], 0.58, UP, 12, [0.025, 0.02, 0.018]);
    for k in 0..5 {
        let a = k as f32 / 5.0 + 0.03;
        m1.tube(
            round(a, 0.44, 0.08),
            round(a + 0.5, 0.05, 0.5),
            0.06,
            0.045,
            6,
            scale(WOOD, 0.45),
        );
    }
    // (Coals, or what is left of the last ones.)
    let coal = if burns {
        m1.mat = MAT_LAMP;
        [0.75, 0.13, 0.03]
    } else {
        [0.05, 0.047, 0.045]
    };
    for k in 0..7 {
        blob(
            m1,
            round(own(k), 0.32 * own(k + 11), 0.09),
            [0.08, 0.04, 0.08],
            coal,
        );
    }
    m1.mat = MAT_MATT;
    for s in [-1.0f32, 1.0] {
        let x = 1.62 * s;
        let bark = shade([0.13, 0.085, 0.055], 4);
        m1.tube(
            [x, 0.24, -0.85],
            [x + 0.05, 0.24, 0.8],
            0.25,
            0.235,
            10,
            bark,
        );
        m1.disc(
            [x, 0.24, -0.852],
            0.24,
            [0.0, 0.0, -1.0],
            10,
            [0.34, 0.23, 0.12],
        );
        m1.disc(
            [x + 0.05, 0.24, 0.802],
            0.225,
            [0.0, 0.0, 1.0],
            10,
            [0.34, 0.23, 0.12],
        );
        if land == 5 {
            m1.mat = MAT_FABRIC;
            blob(m1, [x, 0.45, 0.0], [0.27, 0.07, 0.45], [0.42, 0.37, 0.3]);
            m1.mat = MAT_MATT;
        }
    }
    m
}
