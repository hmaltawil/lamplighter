//! What gives each village a look and a trade of its own: its hop poles and
//! hives, nets and boats, its bell tower, its salt. Each is modelled in
//! metres about its foot, its front to +z; `ways_table::OWN` says which
//! village has what.

use super::super::mesh::{
    Mesh, MAT_FABRIC, MAT_FLAME, MAT_GLOSS, MAT_LAMP, MAT_LEAF, MAT_MATT, MAT_RUBBLE, MAT_THATCH,
};
use super::crafts::{beam, lantern, shade, GLOW, GREY_WOOD, IRON, STONE, UP, UPRIGHT, WOOD};
use super::math::*;
use std::f32::consts::TAU;

const STRAW: V3 = [0.44, 0.32, 0.12];
const WAX: V3 = [0.72, 0.62, 0.42];
const WATER: V3 = [0.02, 0.035, 0.045];
const BRONZE: V3 = [0.3, 0.17, 0.055];
/// Painted by the set's own tint (`OBJECT_VS`).
const TINTED: V3 = [-1.0, -1.0, -1.0];

fn of(mat: f32) -> Mesh {
    Mesh {
        mat,
        ..Default::default()
    }
}

/// A place `r` out and `y` up, `a` of a turn round.
fn round(a: f32, r: f32, y: f32) -> V3 {
    let (s, c) = (a * TAU).sin_cos();
    [r * c, y, r * s]
}

/// A number from 0 to 1 of `k`'s own.
fn own(k: usize) -> f32 {
    let s = (k as f32 * 12.9898 + 4.1).sin() * 43_758.547;
    s - s.floor()
}

fn blob(m: &mut Mesh, p: V3, r: V3, c: V3) {
    m.ellipsoid_in(p, UPRIGHT, r, 5, 8, c);
}

/// A flame `h` tall standing on `p`. Its colour tells `OBJECT_VS` how it
/// moves: red how tall it is, blue how far up it a corner is.
fn flame(m: &mut Mesh, p: V3, h: f32) {
    let was = std::mem::replace(&mut m.mat, MAT_FLAME);
    let from = m.v.len();
    let up = |y: f32| add(p, [0.0, y * h, 0.0]);
    m.tube(p, up(0.28), 0.1 * h, 0.2 * h, 6, GLOW);
    m.tube(up(0.28), up(0.62), 0.2 * h, 0.13 * h, 6, GLOW);
    m.tube(up(0.62), up(1.0), 0.13 * h, 0.0, 6, GLOW);
    for v in m.v[from..].chunks_exact_mut(10) {
        let t = (v[1] - p[1]) / h;
        (v[6], v[7], v[8]) = (h, 0.62 - 0.26 * t, t);
    }
    m.mat = was;
}

fn candle(m: &mut Mesh, p: V3, h: f32, r: f32) {
    let top = add(p, [0.0, h, 0.0]);
    m.tube(p, top, r * 1.08, r, 8, WAX);
    m.disc(top, r, UP, 8, scale(WAX, 1.15));
    for k in 0..3 {
        let at = add(top, round(own(k) + k as f32 / 3.0, r * 0.98, 0.0));
        let to = add(at, [0.0, -h * (0.25 + 0.4 * own(k + 7)), 0.0]);
        m.tube(at, to, r * 0.2, r * 0.12, 4, WAX);
    }
    flame(m, top, 0.16 + r);
}

/// A round step of worked stone.
fn step(m: &mut Mesh, y0: f32, y1: f32, r: f32, c: V3) {
    m.mat = MAT_RUBBLE;
    m.tube([0.0, y0, 0.0], [0.0, y1, 0.0], r, r, 16, c);
    m.mat = MAT_MATT;
    m.disc([0.0, y1, 0.0], r, UP, 16, scale(c, 1.15));
}

/// Hoops of candles on an iron stem, where a chandler shows what they make.
pub fn candles() -> Mesh {
    let mut m = Mesh::default();
    step(&mut m, -0.5, 0.26, 1.7, STONE);
    step(&mut m, 0.2, 0.52, 1.15, shade(STONE, 5));
    m.mat = MAT_MATT;
    m.tube([0.0, 0.5, 0.0], [0.0, 3.2, 0.0], 0.07, 0.045, 8, IRON);
    for (y, r, n) in [(1.45f32, 0.95f32, 9), (2.3, 0.6, 6)] {
        m.torus([0.0, y, 0.0], UP, r, 0.028, 24, 5, IRON);
        for k in 0..n {
            let a = k as f32 / n as f32;
            let at = round(a, r, y);
            if k % 3 == 0 {
                m.tube([0.0, y - 0.32, 0.0], at, 0.02, 0.02, 5, IRON);
            }
            m.tube(at, add(at, [0.0, 0.05, 0.0]), 0.05, 0.1, 7, IRON);
            let h = 0.24 + 0.16 * own(k * 3 + n);
            candle(&mut m, add(at, [0.0, 0.05, 0.0]), h, 0.05);
        }
    }
    candle(&mut m, [0.0, 3.2, 0.0], 0.45, 0.085);
    for k in 0..7 {
        let p = round(k as f32 / 7.0 + 0.04, 1.4 - 0.12 * own(k), 0.26);
        candle(&mut m, p, 0.2 + 0.35 * own(k + 3), 0.07);
    }
    m
}

/// Three rows of hop poles, the bines grown to the wires.
pub fn hops() -> Mesh {
    let mut m = Mesh::default();
    for row in 0..3 {
        let z = -2.6 + 2.6 * row as f32;
        for k in 0..4 {
            let x = -4.2 + 2.8 * k as f32;
            let n = row * 4 + k;
            m.mat = MAT_MATT;
            m.tube(
                [x, -0.4, z],
                [x + 0.1, 4.0, z],
                0.06,
                0.04,
                6,
                shade(GREY_WOOD, n),
            );
            m.mat = MAT_LEAF;
            for i in 0..64 {
                let t = i as f32 / 63.0;
                let a = 0.31 * i as f32 + own(n);
                let r = 0.05 + 0.2 * (t * 3.0).min(1.0) * (0.5 + 0.9 * own(i + 40 * n));
                let p = add([x + 0.1 * t, 0.25 + 3.8 * t, z], round(a, r, 0.0));
                leaf(&mut m, p, a, 0.13 + 0.08 * own(i), i + n);
            }
        }
        // Along the wire, hanging.
        for i in 0..70 {
            let t = i as f32 / 69.0;
            let x = -4.1 + 8.4 * t;
            let hang = 0.5 * own(i * 3 + row);
            leaf(&mut m, [x, 4.0 - hang, z], 0.37 * i as f32, 0.15, i);
        }
        m.mat = MAT_MATT;
        m.tube([-4.1, 3.98, z], [4.3, 3.98, z], 0.012, 0.012, 3, GREY_WOOD);
    }
    m
}

fn leaf(m: &mut Mesh, p: V3, a: f32, s: f32, k: usize) {
    let out = norm(round(a, 1.0, -0.7));
    let side = [-out[2], 0.0, out[0]];
    let up = norm(cross(side, out));
    let c = shade([0.1, 0.17, 0.045], k);
    let q = [
        add(p, scale(out, -s)),
        add(p, scale(side, s * 0.62)),
        add(p, scale(out, s)),
        add(p, scale(side, -s * 0.62)),
    ];
    let n = norm(add(out, up));
    for i in [0, 1, 2, 0, 2, 3] {
        m.push(q[i], n, c);
    }
}

/// A round dovecote, its owners asleep along the ledge.
pub fn dovecote() -> Mesh {
    let mut m = of(MAT_RUBBLE);
    let wall = [0.46, 0.42, 0.34];
    m.tube([0.0, -0.6, 0.0], [0.0, 4.4, 0.0], 1.85, 1.62, 18, wall);
    m.mat = MAT_THATCH;
    m.tube(
        [0.0, 4.2, 0.0],
        [0.0, 6.5, 0.0],
        2.15,
        0.16,
        18,
        [0.36, 0.28, 0.16],
    );
    m.mat = MAT_MATT;
    m.disc(
        [0.0, 4.2, 0.0],
        2.14,
        [0.0, -1.0, 0.0],
        18,
        [0.1, 0.075, 0.05],
    );
    blob(&mut m, [0.0, 6.55, 0.0], [0.17, 0.2, 0.17], BRONZE);
    for (y, r, n) in [(2.5f32, 1.71f32, 10), (3.45, 1.665, 10)] {
        let ledge = y - 0.2;
        m.torus([0.0, ledge, 0.0], UP, r + 0.08, 0.055, 20, 4, WOOD);
        for k in 0..n {
            let a = (k as f32 + 0.5 * (y > 3.0) as u8 as f32) / n as f32;
            let out = round(a, 1.0, 0.0);
            m.disc(
                add(scale(out, r + 0.015), [0.0, y, 0.0]),
                0.13,
                out,
                8,
                [0.012, 0.01, 0.01],
            );
            if own(k + n * y as usize) > 0.55 {
                let p = add(scale(out, r + 0.1), [0.0, ledge + 0.15, 0.0]);
                let c = shade([0.62, 0.6, 0.57], k * 3);
                m.ellipsoid_in(
                    p,
                    [out, UP, [-out[2], 0.0, out[0]]],
                    [0.14, 0.085, 0.085],
                    5,
                    7,
                    c,
                );
                blob(
                    &mut m,
                    add(p, add(scale(out, 0.11), [0.0, 0.09, 0.0])),
                    [0.05; 3],
                    c,
                );
            }
        }
    }
    m.cuboid([-0.42, -0.4, 1.6], [0.42, 1.5, 1.86], shade(WOOD, 2));
    m
}

/// A round rick on staddle stones (thatched the set's own colour).
pub fn rick() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..6 {
        let p = round(k as f32 / 6.0, 1.35, -0.3);
        m.tube(p, add(p, [0.0, 0.7, 0.0]), 0.17, 0.11, 6, STONE);
        blob(&mut m, add(p, [0.0, 0.74, 0.0]), [0.27, 0.09, 0.27], STONE);
    }
    m.mat = MAT_THATCH;
    let at = |y: f32| [0.0, y, 0.0];
    m.tube(at(0.5), at(2.3), 1.6, 1.98, 14, TINTED);
    m.tube(at(2.15), at(4.1), 2.2, 0.12, 14, scale(TINTED, 0.8));
    m.mat = MAT_MATT;
    m.disc(at(0.5), 1.6, [0.0, -1.0, 0.0], 14, scale(STRAW, 0.35));
    m.disc(at(2.15), 2.2, [0.0, -1.0, 0.0], 14, scale(STRAW, 0.3));
    m.tube(at(3.9), at(4.5), 0.1, 0.03, 5, scale(STRAW, 0.8));
    // A rope over it, weighed down.
    for k in 0..6 {
        let a = k as f32 / 6.0 + 0.05;
        let (p, q) = (round(a, 0.16, 4.08), round(a, 2.23, 2.16));
        m.tube(p, q, 0.022, 0.022, 4, [0.3, 0.22, 0.1]);
        blob(&mut m, add(q, [0.0, -0.2, 0.0]), [0.1, 0.13, 0.1], STONE);
    }
    m
}

/// Straw hives on a bench.
pub fn hives() -> Mesh {
    let mut m = Mesh::default();
    for z in [-0.17f32, 0.17] {
        m.cuboid(
            [-1.9, 0.46, z - 0.15],
            [1.9, 0.52, z + 0.15],
            shade(WOOD, 4),
        );
    }
    for x in [-1.6f32, 0.0, 1.6] {
        m.cuboid([x - 0.06, -0.3, -0.26], [x + 0.06, 0.46, 0.26], WOOD);
    }
    for k in 0..4 {
        let x = -1.38 + 0.92 * k as f32;
        for ring in 0..8 {
            let t = ring as f32 / 8.0;
            let r = 0.3 * (1.0 - t * t * t).sqrt();
            let c = shade(STRAW, ring * 5 + k);
            m.torus(
                [x, 0.57 + 0.075 * ring as f32, 0.0],
                UP,
                r - 0.03,
                0.045,
                14,
                5,
                c,
            );
        }
        blob(&mut m, [x, 1.13, 0.0], [0.2, 0.07, 0.2], STRAW);
        m.disc([x, 0.6, 0.325], 0.045, [0.0, 0.0, 1.0], 7, [0.012; 3]);
    }
    m
}

/// A kitchen garden behind woven hurdles, and who minds it.
pub fn garden() -> Mesh {
    let mut m = Mesh::default();
    let (w, d) = (3.2f32, 2.3f32);
    let soil = [0.075, 0.05, 0.03];
    for row in 0..4 {
        let z = -1.65 + 1.1 * row as f32;
        let at = |x: f32, y: f32, o: f32| [x, y, z + o];
        for (a, b, ya, yb) in [
            (-0.36, -0.12, -0.1, 0.2),
            (-0.12, 0.12, 0.2, 0.2),
            (0.12, 0.36, 0.2, -0.1),
        ] {
            m.quad(
                at(-2.8, yb, b),
                at(2.8, yb, b),
                at(2.8, ya, a),
                at(-2.8, ya, a),
                shade(soil, row),
            );
        }
        for k in 0..9 {
            let n = row * 9 + k;
            if own(n) < 0.12 || (row == 1 && k == 4) {
                continue;
            }
            let p = at(-2.6 + 0.65 * k as f32, 0.27, 0.05 * own(n + 3));
            match row {
                0 | 2 => {
                    let c = shade([0.12, 0.2, 0.09], n);
                    for i in 0..5 {
                        let out = round(i as f32 / 5.0 + own(n), 1.0, 0.0);
                        let side = [-out[2], 0.0, out[0]];
                        m.ellipsoid_in(
                            add(p, scale(out, 0.12)),
                            [norm(add(out, UP)), norm(sub(UP, out)), side],
                            [0.15, 0.03, 0.12],
                            4,
                            6,
                            c,
                        );
                    }
                    blob(&mut m, p, [0.12; 3], scale(c, 1.4));
                }
                1 => {
                    let c = shade([0.45, 0.19, 0.03], n);
                    blob(&mut m, add(p, [0.0, 0.02, 0.0]), [0.19, 0.14, 0.19], c);
                }
                _ => {
                    for i in 0..6 {
                        let to = add(p, round(i as f32 / 6.0 + own(n), 0.16, 0.36));
                        m.tube(p, to, 0.025, 0.004, 3, shade([0.13, 0.22, 0.07], i + n));
                    }
                }
            }
        }
    }
    // Hurdles, with a gap at the front.
    let mut hurdle = |a: V3, b: V3| {
        let n = (len(sub(b, a)) / 0.55).round().max(1.0) as usize;
        let at = |t: f32, y: f32| add(add(a, scale(sub(b, a), t)), [0.0, y, 0.0]);
        for k in 0..=n {
            let t = k as f32 / n as f32;
            m.tube(at(t, -0.3), at(t, 0.8), 0.03, 0.022, 5, shade(GREY_WOOD, k));
        }
        for row in 0..5 {
            let y = 0.12 + 0.135 * row as f32;
            m.tube(
                at(0.0, y),
                at(1.0, y + 0.02),
                0.042,
                0.042,
                4,
                shade(WOOD, row * 3),
            );
        }
    };
    hurdle([-w, 0.0, -d], [w, 0.0, -d]);
    hurdle([-w, 0.0, -d], [-w, 0.0, d]);
    hurdle([w, 0.0, -d], [w, 0.0, d]);
    hurdle([-w, 0.0, d], [-0.6, 0.0, d]);
    hurdle([0.6, 0.0, d], [w, 0.0, d]);
    // The scarecrow.
    let z = -0.55;
    m.tube([0.0, -0.2, z], [0.0, 1.75, z], 0.035, 0.03, 5, GREY_WOOD);
    m.tube([-0.75, 1.38, z], [0.75, 1.33, z], 0.03, 0.03, 5, GREY_WOOD);
    m.mat = MAT_FABRIC;
    let coat = [0.16, 0.12, 0.1];
    m.tube([0.0, 0.72, z], [0.0, 1.45, z], 0.3, 0.17, 8, coat);
    for s in [-1.0f32, 1.0] {
        m.tube(
            [0.12 * s, 1.38, z],
            [0.62 * s, 1.34, z],
            0.11,
            0.09,
            7,
            coat,
        );
        for k in 0..5 {
            let to = [
                0.84 * s,
                1.34 - 0.05 * k as f32,
                z + 0.06 * (k as f32 - 2.0),
            ];
            m.tube([0.6 * s, 1.34, z], to, 0.012, 0.004, 3, STRAW);
        }
    }
    blob(&mut m, [0.0, 1.62, z], [0.14, 0.16, 0.14], [0.4, 0.32, 0.2]);
    m.tube(
        [0.0, 1.7, z],
        [0.0, 1.73, z],
        0.32,
        0.3,
        10,
        shade(STRAW, 3),
    );
    m.tube(
        [0.0, 1.72, z],
        [0.0, 1.95, z],
        0.16,
        0.1,
        9,
        shade(STRAW, 3),
    );
    m
}

/// A cord sagging by `sag` from `a` to `b`, in eight pieces; where it hangs
/// at `t`.
fn cord(a: V3, b: V3, sag: f32) -> impl Fn(f32) -> V3 {
    move |t| {
        add(
            add(a, scale(sub(b, a), t)),
            [0.0, -4.0 * sag * t * (1.0 - t), 0.0],
        )
    }
}

fn strung(m: &mut Mesh, at: &impl Fn(f32) -> V3, r: f32) {
    for k in 0..8 {
        m.tube(
            at(k as f32 / 8.0),
            at((k + 1) as f32 / 8.0),
            r,
            r,
            4,
            [0.2, 0.15, 0.09],
        );
    }
}

/// Cloth hanging from `a` to `b`, `h` long, stirred a little.
fn hung(m: &mut Mesh, a: V3, b: V3, h: f32, c: V3) {
    let was = std::mem::replace(&mut m.mat, MAT_FABRIC);
    let out = norm(cross(sub(b, a), UP));
    let at = |i: usize, j: usize| {
        let (u, v) = (i as f32 / 5.0, j as f32 / 4.0);
        let fold = 0.09 * v * (u * 9.0 + a[0]).sin() + 0.12 * v * v;
        add(
            add(a, scale(sub(b, a), u)),
            add([0.0, -h * v, 0.0], scale(out, fold)),
        )
    };
    for i in 0..5 {
        for j in 0..4 {
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let gap = scale(out, 0.008);
            m.quad(q[3], q[2], q[1], q[0], c);
            let b = q.map(|p| sub(p, gap));
            m.quad(b[0], b[1], b[2], b[3], c);
        }
    }
    m.mat = was;
}

/// A line of washing.
pub fn washing() -> Mesh {
    let mut m = Mesh::default();
    let (a, b) = ([-3.2f32, 2.15, 0.0], [3.2f32, 2.2, 0.0]);
    for p in [a, b] {
        m.tube(
            [p[0], -0.4, 0.0],
            add(p, [0.0, 0.1, 0.0]),
            0.06,
            0.05,
            6,
            GREY_WOOD,
        );
        beam(
            &mut m,
            [p[0], 1.98, -0.3],
            [p[0], 1.98, 0.3],
            0.05,
            GREY_WOOD,
        );
    }
    let at = cord(a, b, 0.2);
    strung(&mut m, &at, 0.012);
    for (t0, t1, h, c) in [
        (0.06, 0.25, 1.15, [0.62, 0.58, 0.49]),
        (0.28, 0.36, 0.7, [0.34, 0.09, 0.06]),
        (0.39, 0.5, 0.95, [0.12, 0.2, 0.3]),
        (0.54, 0.75, 1.2, [0.66, 0.6, 0.48]),
        (0.78, 0.84, 0.5, [0.5, 0.34, 0.12]),
        (0.86, 0.93, 0.62, [0.56, 0.53, 0.46]),
    ] {
        hung(&mut m, at(t0), at(t1), h, c);
    }
    // The basket.
    m.tube([1.0, 0.0, 0.7], [1.0, 0.3, 0.7], 0.24, 0.32, 10, STRAW);
    m.disc([1.0, 0.26, 0.7], 0.3, UP, 10, [0.6, 0.55, 0.46]);
    m
}

const SPAN: f32 = 5.4;

/// Two tall poles either side of a street, a cord between them.
fn slung(m: &mut Mesh, c: V3) -> impl Fn(f32) -> V3 {
    let (a, b) = ([-SPAN, 5.0, 0.0], [SPAN, 5.0, 0.0]);
    for p in [a, b] {
        let s = p[0].signum();
        m.tube([p[0], -0.6, 0.0], [p[0], 5.15, 0.0], 0.09, 0.06, 7, c);
        m.tube(
            [p[0], 4.7, 0.0],
            [p[0] + 0.9 * s, -0.1, 0.0],
            0.015,
            0.015,
            3,
            [0.2, 0.15, 0.09],
        );
    }
    let at = cord(a, b, 0.55);
    strung(m, &at, 0.018);
    at
}

/// Lanterns strung across a street.
pub fn garland() -> Mesh {
    let mut m = Mesh::default();
    let at = slung(&mut m, shade(WOOD, 6));
    for k in 0..7 {
        lantern(&mut m, at((k as f32 + 0.8) / 7.6), 0.72 + 0.2 * own(k));
    }
    m
}

/// The same in paper, as they have them by the cherries.
pub fn paper_garland() -> Mesh {
    let mut m = Mesh::default();
    let at = slung(&mut m, [0.2, 0.16, 0.08]);
    for k in 0..8 {
        let p = add(at((k as f32 + 0.8) / 8.6), [0.0, -0.36, 0.0]);
        let c = [[0.95, 0.4, 0.16], [0.95, 0.62, 0.34], [0.95, 0.27, 0.12]][k % 3];
        m.mat = MAT_LAMP;
        m.ellipsoid_in(p, UPRIGHT, [0.19, 0.24, 0.19], 7, 10, scale(c, 0.55));
        m.mat = MAT_MATT;
        for y in [-0.25f32, 0.22] {
            let q = add(p, [0.0, y, 0.0]);
            m.tube(
                q,
                add(q, [0.0, 0.05, 0.0]),
                0.085,
                0.085,
                8,
                [0.03, 0.025, 0.02],
            );
        }
        m.tube(
            add(p, [0.0, 0.26, 0.0]),
            add(p, [0.0, 0.38, 0.0]),
            0.01,
            0.01,
            3,
            IRON,
        );
        m.tube(
            add(p, [0.0, -0.25, 0.0]),
            add(p, [0.0, -0.45, 0.0]),
            0.012,
            0.03,
            4,
            [0.4, 0.07, 0.04],
        );
    }
    m
}

/// Split logs under a lean-to, and the block they were split on.
pub fn woodpile() -> Mesh {
    let mut m = Mesh::default();
    for row in 0..7 {
        for k in 0..11 {
            let n = row * 11 + k;
            let r = 0.115 + 0.02 * own(n);
            let x = -1.32 + 0.25 * k as f32 + 0.12 * (row % 2) as f32;
            let y = 0.12 + 0.212 * row as f32;
            let z = 0.42 + 0.07 * own(n + 5);
            m.tube(
                [x, y, -0.45],
                [x, y, z],
                r,
                r,
                6,
                shade([0.17, 0.115, 0.07], n),
            );
            m.disc(
                [x, y, z],
                r,
                [0.0, 0.0, 1.0],
                6,
                shade([0.42, 0.29, 0.15], n * 3),
            );
        }
    }
    for x in [-1.62f32, 1.62] {
        beam(&mut m, [x, -0.3, 0.5], [x, 1.85, 0.5], 0.1, WOOD);
        beam(&mut m, [x, -0.3, -0.5], [x, 2.3, -0.5], 0.1, WOOD);
    }
    for k in 0..9 {
        let x = -1.95 + 0.433 * k as f32;
        let c = shade(scale(WOOD, 0.9), k * 5);
        m.quad(
            [x, 1.8, 0.85],
            [x + 0.42, 1.8, 0.85],
            [x + 0.42, 2.36, -0.75],
            [x, 2.36, -0.75],
            c,
        );
        m.quad(
            [x, 2.3, -0.75],
            [x + 0.42, 2.3, -0.75],
            [x + 0.42, 1.74, 0.85],
            [x, 1.74, 0.85],
            scale(c, 0.4),
        );
    }
    let block = [0.6, 0.0, 1.55];
    m.tube(
        add(block, [0.0, -0.2, 0.0]),
        add(block, [0.0, 0.5, 0.0]),
        0.29,
        0.26,
        10,
        [0.18, 0.12, 0.07],
    );
    m.disc(add(block, [0.0, 0.5, 0.0]), 0.26, UP, 10, [0.42, 0.3, 0.16]);
    m.tube(
        [0.62, 0.55, 1.55],
        [1.22, 0.98, 1.7],
        0.022,
        0.026,
        5,
        shade(WOOD, 9),
    );
    m.cuboid([0.5, 0.45, 1.52], [0.72, 0.62, 1.57], IRON);
    for k in 0..7 {
        let p = add(block, round(own(k), 0.45 + 0.4 * own(k + 9), 0.06));
        let to = add(p, round(own(k + 4), 0.36, 0.0));
        m.tube(p, to, 0.07, 0.06, 4, shade([0.4, 0.28, 0.15], k));
    }
    m
}

/// A boat turned over on trestles, its seams half tarred.
pub fn boat_up() -> Mesh {
    let mut m = Mesh::default();
    let (long, wide, deep) = (2.4f32, 0.78f32, 0.62f32);
    // Round the hull from one gunwale over the keel to the other.
    let at = |i: usize, j: usize, inner: f32| {
        let x = -1.0 + 2.0 * i as f32 / 12.0;
        let w = (1.0 - x.abs().powf(2.6)).max(0.0) * wide * inner;
        let a = std::f32::consts::PI * j as f32 / 8.0;
        let rise = 0.16 * x * x;
        [
            long * inner * x * (0.9 + 0.1 * a.sin()),
            0.72 - rise + (deep + rise) * a.sin().powf(0.75) * inner,
            -w * a.cos(),
        ]
    };
    for i in 0..12 {
        for j in 0..8 {
            let c = shade(TINTED, j * 3 + (i / 4) * 7);
            m.quad(
                at(i, j, 1.0),
                at(i, j + 1, 1.0),
                at(i + 1, j + 1, 1.0),
                at(i + 1, j, 1.0),
                c,
            );
            let dark = [0.07, 0.05, 0.035];
            m.quad(
                at(i + 1, j, 0.95),
                at(i + 1, j + 1, 0.95),
                at(i, j + 1, 0.95),
                at(i, j, 0.95),
                dark,
            );
        }
        let k = |i: usize| add(at(i, 4, 1.0), [0.0, 0.03, 0.0]);
        beam(&mut m, k(i), k(i + 1), 0.07, WOOD);
    }
    for x in [-1.25f32, 1.25] {
        beam(&mut m, [x, 0.66, -0.85], [x, 0.66, 0.85], 0.1, GREY_WOOD);
        for z in [-0.6f32, 0.6] {
            for o in [-0.25f32, 0.25] {
                beam(
                    &mut m,
                    [x, 0.66, z],
                    [x + o, -0.2, z * 1.15],
                    0.07,
                    GREY_WOOD,
                );
            }
        }
    }
    // Its oars, and the tar.
    for z in [1.0f32, 1.14] {
        m.tube(
            [-1.9, 0.06, z],
            [1.0, 0.1, z + 0.1],
            0.03,
            0.03,
            5,
            shade(GREY_WOOD, 7),
        );
        m.cuboid(
            [1.0, 0.04, z + 0.02],
            [1.65, 0.075, z + 0.2],
            shade(GREY_WOOD, 7),
        );
    }
    m.tube([1.9, 0.0, 1.0], [1.9, 0.3, 1.0], 0.15, 0.17, 9, IRON);
    m.disc([1.9, 0.26, 1.0], 0.16, UP, 9, [0.01, 0.009, 0.008]);
    m
}

/// Nets hung to dry, with their floats.
pub fn nets() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..4 {
        let x = -3.6 + 2.4 * k as f32;
        m.tube(
            [x, -0.5, 0.0],
            [x + 0.05, 2.5, 0.0],
            0.065,
            0.05,
            6,
            shade(GREY_WOOD, k),
        );
        m.tube(
            [x, 1.6, 0.0],
            [x, -0.1, -0.9],
            0.04,
            0.04,
            5,
            shade(GREY_WOOD, k + 4),
        );
    }
    m.tube(
        [-3.9, 2.4, 0.0],
        [3.95, 2.44, 0.0],
        0.045,
        0.045,
        6,
        GREY_WOOD,
    );
    let c = [0.1, 0.105, 0.085];
    for bay in 0..3 {
        let x = -3.5 + 2.4 * bay as f32;
        // Swags one over another, each knotted with floats.
        for s in 0..3 {
            let z = 0.07 + 0.05 * s as f32;
            let low = 0.75 + 0.45 * s as f32 + 0.2 * own(bay * 3 + s);
            let edge = cord([x, 2.38, z], [x + 2.25, 2.4, z], low);
            m.mat = MAT_FABRIC;
            for i in 0..8 {
                let (t0, t1) = (i as f32 / 8.0, (i + 1) as f32 / 8.0);
                let up = |t: f32| [x + 2.25 * t, 2.4, z];
                let (a, b) = (edge(t0), edge(t1));
                let c = shade(c, i + s * 5);
                m.quad(a, b, up(t1), up(t0), c);
                let back = |p: V3| add(p, [0.0, 0.0, -0.012]);
                m.quad(back(up(t0)), back(up(t1)), back(b), back(a), c);
            }
            m.mat = MAT_MATT;
            for i in 1..8 {
                let c = if (i + bay) % 4 == 0 {
                    [0.4, 0.09, 0.05]
                } else {
                    [0.4, 0.29, 0.16]
                };
                blob(&mut m, edge(i as f32 / 8.0), [0.07, 0.055, 0.055], c);
            }
        }
    }
    // Baskets, and a coil of rope.
    for (x, z, r) in [(-2.2f32, 1.0f32, 0.36f32), (-1.4, 1.25, 0.28)] {
        m.tube([x, 0.0, z], [x, 0.42, z], r * 0.8, r, 10, STRAW);
        m.disc([x, 0.36, z], r * 0.94, UP, 10, scale(STRAW, 0.2));
    }
    for k in 0..4 {
        m.torus(
            [1.8, 0.05 + 0.07 * k as f32, 1.0],
            UP,
            0.3 - 0.02 * k as f32,
            0.04,
            14,
            5,
            shade(STRAW, k),
        );
    }
    m
}

/// A seat all round a great tree, and lanterns on crooks about it.
pub fn tree_seat() -> Mesh {
    let mut m = Mesh::default();
    const N: usize = 10;
    let at = |k: usize, r: f32, y: f32| round(k as f32 / N as f32, r, y);
    for k in 0..N {
        for (i, (r0, r1)) in [(1.25f32, 1.46f32), (1.48, 1.72)].into_iter().enumerate() {
            let c = shade(scale(WOOD, 1.3), k * 3 + i);
            m.quad(
                at(k, r0, 0.47),
                at(k + 1, r0, 0.47),
                at(k + 1, r1, 0.47),
                at(k, r1, 0.47),
                c,
            );
            m.quad(
                at(k + 1, r1, 0.41),
                at(k, r1, 0.41),
                at(k, r1, 0.47),
                at(k + 1, r1, 0.47),
                scale(c, 0.8),
            );
        }
        beam(&mut m, at(k, 1.6, -0.2), at(k, 1.6, 0.42), 0.09, WOOD);
        beam(&mut m, at(k, 1.27, -0.2), at(k, 1.16, 1.0), 0.07, WOOD);
        let c = shade(scale(WOOD, 1.2), k * 7);
        m.quad(
            at(k, 1.2, 0.72),
            at(k, 1.17, 0.95),
            at(k + 1, 1.17, 0.95),
            at(k + 1, 1.2, 0.72),
            c,
        );
        m.quad(
            at(k + 1, 1.17, 0.72),
            at(k + 1, 1.14, 0.95),
            at(k, 1.14, 0.95),
            at(k, 1.17, 0.72),
            c,
        );
    }
    for k in 0..5 {
        let a = k as f32 / 5.0 + 0.05;
        let (foot, top) = (round(a, 2.7, -0.4), round(a, 2.7, 2.3));
        m.tube(foot, top, 0.045, 0.035, 6, IRON);
        let hook = round(a, 2.35, 2.5);
        m.tube(top, hook, 0.03, 0.025, 5, IRON);
        lantern(&mut m, hook, 0.85);
    }
    m
}

/// A stone basin with a bowl over it, brimming.
pub fn fountain() -> Mesh {
    let mut m = Mesh::default();
    let pale = [0.42, 0.4, 0.35];
    step(&mut m, -0.5, 0.16, 2.5, STONE);
    const N: usize = 8;
    let at = |k: usize, r: f32, y: f32| round((k as f32 + 0.5) / N as f32, r, y);
    for k in 0..N {
        let c = shade(pale, k * 3);
        m.mat = MAT_RUBBLE;
        m.quad(
            at(k + 1, 1.85, 0.1),
            at(k, 1.85, 0.1),
            at(k, 1.85, 0.72),
            at(k + 1, 1.85, 0.72),
            c,
        );
        m.mat = MAT_MATT;
        m.quad(
            at(k + 1, 1.95, 0.72),
            at(k, 1.95, 0.72),
            at(k, 1.95, 0.86),
            at(k + 1, 1.95, 0.86),
            c,
        );
        m.quad(
            at(k + 1, 1.95, 0.86),
            at(k, 1.95, 0.86),
            at(k, 1.55, 0.86),
            at(k + 1, 1.55, 0.86),
            scale(c, 1.15),
        );
        m.quad(
            at(k, 1.55, 0.2),
            at(k + 1, 1.55, 0.2),
            at(k + 1, 1.55, 0.86),
            at(k, 1.55, 0.86),
            scale(c, 0.6),
        );
    }
    m.mat = MAT_GLOSS;
    m.disc([0.0, 0.72, 0.0], 1.6, UP, 16, WATER);
    m.mat = MAT_MATT;
    let up = |y: f32| [0.0, y, 0.0];
    m.tube(up(0.3), up(0.95), 0.34, 0.2, 10, pale);
    m.tube(up(0.95), up(1.65), 0.2, 0.17, 10, pale);
    m.tube(up(1.65), up(1.95), 0.2, 0.82, 14, pale);
    m.torus(up(1.96), UP, 0.8, 0.055, 18, 5, shade(pale, 4));
    m.tube(up(1.9), up(2.5), 0.12, 0.09, 8, pale);
    blob(&mut m, up(2.58), [0.17, 0.19, 0.17], pale);
    m.mat = MAT_GLOSS;
    m.disc(up(1.95), 0.77, UP, 14, WATER);
    // Four falls from its lip.
    let fall = [0.3, 0.38, 0.44];
    for k in 0..4 {
        let a = k as f32 / 4.0 + 0.125;
        let mut from = round(a, 0.82, 2.0);
        for i in 1..=5 {
            let t = i as f32 / 5.0;
            let to = round(a, 0.82 + 0.2 * t.sqrt(), 2.0 - 1.28 * t * t);
            m.tube(from, to, 0.032, 0.028, 5, fall);
            from = to;
        }
        m.torus(add(from, [0.0, 0.012, 0.0]), UP, 0.13, 0.014, 12, 3, fall);
    }
    m
}

/// A timber bell tower, open below: the bell that calls them down.
pub fn belfry() -> Mesh {
    let mut m = of(MAT_RUBBLE);
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.mat = MAT_RUBBLE;
        let (a, b) = (1.75f32, 1.15f32);
        m.cuboid(
            [a * x - 0.34, -0.8, a * z - 0.34],
            [a * x + 0.34, 0.7, a * z + 0.34],
            STONE,
        );
        m.mat = MAT_MATT;
        beam(&mut m, [a * x, 0.6, a * z], [b * x, 7.4, b * z], 0.24, WOOD);
    }
    let r = |y: f32| 1.75 - 0.6 * (y - 0.6) / 6.8;
    let corner = |k: usize, y: f32| {
        let r = r(y);
        [[-r, y, -r], [r, y, -r], [r, y, r], [-r, y, r]][k % 4]
    };
    for k in 0..4 {
        for y in [2.7f32, 4.9, 7.3] {
            beam(&mut m, corner(k, y), corner(k + 1, y), 0.17, shade(WOOD, k));
        }
        beam(
            &mut m,
            corner(k, 2.8),
            corner(k + 1, 4.8),
            0.11,
            shade(WOOD, k + 3),
        );
        beam(
            &mut m,
            corner(k + 1, 2.8),
            corner(k, 4.8),
            0.11,
            shade(WOOD, k + 6),
        );
        // Shingles, in courses, out over the posts.
        for row in 0..7 {
            let (t0, t1) = (row as f32 / 7.0, (row as f32 + 1.2) / 7.0);
            let p = |t: f32, u: f32, up: f32| {
                let r = 0.05 + 1.95 * t;
                let y = 10.4 - 3.2 * t.powf(0.8) + up;
                let (a, b) = (
                    [[-r, y, -r], [r, y, -r], [r, y, r], [-r, y, r]][k],
                    [[r, y, -r], [r, y, r], [-r, y, r], [-r, y, -r]][k],
                );
                add(a, scale(sub(b, a), u))
            };
            let n = row + 2;
            for i in 0..n {
                let (u0, u1) = (i as f32 / n as f32, (i as f32 + 0.95) / n as f32);
                let c = shade([0.15, 0.11, 0.08], row * 7 + i * 5 + k);
                m.quad(
                    p(t0, u1, 0.0),
                    p(t0, u0, 0.0),
                    p(t1, u0, 0.06),
                    p(t1, u1, 0.06),
                    c,
                );
            }
        }
        let e = |k: usize| {
            [
                [-1.95f32, 7.22, -1.95f32],
                [1.95, 7.22, -1.95],
                [1.95, 7.22, 1.95],
                [-1.95, 7.22, 1.95],
            ][k % 4]
        };
        m.tri(e(k), e(k + 1), [0.0, 7.6, 0.0], [0.05, 0.035, 0.025]);
    }
    m.mat = MAT_GLOSS;
    m.tube([0.0, 10.3, 0.0], [0.0, 11.2, 0.0], 0.05, 0.01, 5, BRONZE);
    blob(&mut m, [0.0, 10.55, 0.0], [0.13; 3], BRONZE);
    // The bell, from its headstock.
    m.mat = MAT_MATT;
    beam(
        &mut m,
        [-1.3, 7.0, 0.0],
        [1.3, 7.0, 0.0],
        0.24,
        shade(WOOD, 4),
    );
    m.mat = MAT_GLOSS;
    let up = |y: f32| [0.0, y, 0.0];
    for (y0, y1, r0, r1) in [
        (6.9, 6.72, 0.12, 0.4),
        (6.72, 6.35, 0.4, 0.5),
        (6.35, 5.9, 0.5, 0.58),
        (5.9, 5.62, 0.58, 0.8),
    ] {
        m.tube(up(y0), up(y1), r0, r1, 16, BRONZE);
        m.tube(
            up(y1),
            up(y0),
            r1 * 0.94,
            r0 * 0.94,
            16,
            [0.03, 0.018, 0.01],
        );
    }
    m.torus(up(5.63), UP, 0.79, 0.035, 18, 5, shade(BRONZE, 6));
    m.tube(up(6.3), up(5.6), 0.03, 0.045, 5, IRON);
    blob(&mut m, up(5.52), [0.1; 3], IRON);
    m.mat = MAT_MATT;
    m.tube(up(5.45), up(1.1), 0.02, 0.02, 4, [0.4, 0.31, 0.18]);
    m.tube(up(1.45), up(1.1), 0.04, 0.045, 6, [0.4, 0.09, 0.05]);
    lantern(&mut m, [1.45, 2.62, 1.45], 1.2);
    lantern(&mut m, [-1.45, 2.62, -1.45], 1.2);
    m
}

/// A stone olive press, its wheel on edge, and jars for the oil.
pub fn press() -> Mesh {
    let mut m = Mesh::default();
    let pale = [0.4, 0.36, 0.28];
    m.mat = MAT_RUBBLE;
    m.tube([0.0, -0.5, 0.0], [0.0, 0.75, 0.0], 1.4, 1.35, 16, pale);
    m.mat = MAT_MATT;
    m.torus([0.0, 0.78, 0.0], UP, 1.25, 0.12, 20, 6, pale);
    m.disc([0.0, 0.76, 0.0], 1.25, UP, 16, [0.1, 0.09, 0.03]);
    m.tube([0.0, 0.7, 0.0], [0.0, 2.3, 0.0], 0.11, 0.09, 8, WOOD);
    // The millstone, rolling about the post, and its long arm.
    let (x0, x1, y) = (0.42f32, 0.8f32, 1.42f32);
    m.tube([x0, y, 0.0], [x1, y, 0.0], 0.66, 0.66, 20, shade(pale, 2));
    m.disc([x1, y, 0.0], 0.66, [1.0, 0.0, 0.0], 20, pale);
    m.disc([x0, y, 0.0], 0.66, [-1.0, 0.0, 0.0], 20, scale(pale, 0.8));
    m.tube(
        [-0.3, y, 0.0],
        [2.9, y - 0.12, 0.0],
        0.07,
        0.055,
        7,
        shade(WOOD, 5),
    );
    for k in 0..26 {
        let p = round(own(k), 0.3 + 0.8 * own(k + 30), 0.79);
        blob(&mut m, p, [0.05, 0.04, 0.04], shade([0.12, 0.13, 0.04], k));
    }
    let clay = [0.42, 0.2, 0.1];
    for (k, (x, z, s)) in [
        (-1.75f32, 0.9f32, 1.0f32),
        (-2.15, 0.3, 0.8),
        (-1.3, 1.55, 0.7),
    ]
    .into_iter()
    .enumerate()
    {
        let c = shade(clay, k * 6);
        let up = |y: f32| [x, y * s, z];
        for (y0, y1, r0, r1) in [
            (0.0, 0.42, 0.17, 0.33),
            (0.42, 0.72, 0.33, 0.27),
            (0.72, 0.9, 0.27, 0.12),
            (0.9, 1.02, 0.12, 0.15),
        ] {
            m.tube(up(y0), up(y1), r0 * s, r1 * s, 11, c);
        }
        m.disc(up(1.0), 0.13 * s, UP, 9, [0.02, 0.015, 0.01]);
        for side in [-1.0f32, 1.0] {
            let h = |x1: f32, y: f32| [x + side * x1 * s, y * s, z];
            m.tube(h(0.11, 0.94), h(0.3, 0.9), 0.025 * s, 0.025 * s, 5, c);
            m.tube(h(0.3, 0.9), h(0.29, 0.66), 0.025 * s, 0.025 * s, 5, c);
        }
    }
    m
}

/// A salt pan: still water in a stone kerb, the salt raked into cones.
pub fn salt() -> Mesh {
    let mut m = Mesh::default();
    let (w, d) = (3.4f32, 2.5f32);
    m.mat = MAT_RUBBLE;
    let kerb = [0.36, 0.33, 0.28];
    for (a, b) in [
        ([-w, -0.5, -d], [w, 0.24, -d + 0.25]),
        ([-w, -0.5, d - 0.25], [w, 0.24, d]),
        ([-w, -0.5, -d], [-w + 0.25, 0.24, d]),
        ([w - 0.25, -0.5, -d], [w, 0.24, d]),
        ([-0.1, -0.5, -d], [0.1, 0.2, d]),
    ] {
        m.cuboid(a, b, kerb);
    }
    m.mat = MAT_GLOSS;
    let (x, z, y) = (w - 0.2, d - 0.2, 0.13);
    m.quad(
        [-x, y, z],
        [x, y, z],
        [x, y, -z],
        [-x, y, -z],
        [0.07, 0.09, 0.1],
    );
    m.mat = MAT_MATT;
    let white = [0.78, 0.77, 0.74];
    for (k, (x, z, s)) in [
        (-2.3f32, -1.2f32, 1.0f32),
        (-1.0, -1.3, 0.85),
        (-2.2, 0.7, 0.75),
        (1.2, -1.2, 0.95),
        (2.4, -1.0, 0.8),
        (2.3, 1.0, 0.6),
    ]
    .into_iter()
    .enumerate()
    {
        let up = |y: f32| [x, y, z];
        m.tube(
            up(0.1),
            up(0.1 + 0.5 * s),
            0.78 * s,
            0.36 * s,
            12,
            shade(white, k),
        );
        m.tube(
            up(0.1 + 0.5 * s),
            up(0.1 + 0.98 * s),
            0.36 * s,
            0.03,
            12,
            shade(white, k + 1),
        );
    }
    // The rake, laid across.
    m.tube(
        [-1.4, 0.3, 1.9],
        [1.5, 0.34, 0.9],
        0.025,
        0.025,
        5,
        GREY_WOOD,
    );
    beam(
        &mut m,
        [1.35, 0.3, 0.45],
        [1.65, 0.3, 1.35],
        0.07,
        GREY_WOOD,
    );
    m
}

/// Tall cloths on bamboo, for a village where the wind lives (each the
/// set's own colour).
pub fn banners() -> Mesh {
    let mut m = Mesh::default();
    let cane = [0.26, 0.24, 0.1];
    for (k, x) in [-1.9f32, 0.0, 1.9].into_iter().enumerate() {
        let tall = 6.4 + 0.5 * (k % 2) as f32;
        m.tube([x, -0.6, 0.0], [x, tall + 0.3, 0.0], 0.05, 0.03, 6, cane);
        for i in 1..8 {
            m.torus(
                [x, i as f32 * 0.85, 0.0],
                UP,
                0.046,
                0.01,
                7,
                3,
                scale(cane, 0.7),
            );
        }
        m.tube(
            [x - 0.05, tall, 0.0],
            [x + 0.85, tall, 0.0],
            0.022,
            0.018,
            5,
            cane,
        );
        m.mat = MAT_FABRIC;
        let at = |i: usize, j: usize| {
            let (u, v) = (i as f32 / 4.0, j as f32 / 14.0);
            let bow = 0.11 * u * (v * 11.0 + k as f32 * 2.0).sin() + 0.05 * u;
            [x + 0.06 + 0.74 * u, tall - 0.04 - 4.9 * v, bow]
        };
        for i in 0..4 {
            for j in 0..14 {
                // A pale band at the head and the foot, and a round between.
                let (u, v) = ((i as f32 + 0.5) / 4.0 - 0.5, (j as f32 + 0.5) / 14.0);
                let sun = (u * 0.74).hypot((v - 0.24) * 4.9) < 0.36;
                let c = if j == 1 || j == 12 || sun {
                    [0.72, 0.64, 0.48]
                } else {
                    TINTED
                };
                let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                m.quad(q[3], q[2], q[1], q[0], c);
                let b = q.map(|p| add(p, [0.0, 0.0, -0.01]));
                m.quad(b[0], b[1], b[2], b[3], c);
            }
        }
        m.mat = MAT_MATT;
    }
    m
}

/// A frame for drying what the land gives, hung in rows (the set's own
/// colour): fish, or maize.
pub fn rack() -> Mesh {
    hung_rack(|n| [0.05, 0.17 + 0.05 * own(n + 6), 0.085])
}

/// The same hung with persimmons.
pub fn fruit_rack() -> Mesh {
    hung_rack(|n| [0.095 + 0.015 * own(n + 6), 0.085, 0.1])
}

/// The frame, what hangs `n`th on it so large.
fn hung_rack(size: impl Fn(usize) -> V3) -> Mesh {
    let mut m = Mesh::default();
    for x in [-2.0f32, 2.0] {
        for z in [-0.75f32, 0.75] {
            beam(
                &mut m,
                [x, -0.4, z],
                [x, 2.75, z * 0.12],
                0.09,
                shade(GREY_WOOD, (x + z) as usize),
            );
        }
        beam(&mut m, [x, 1.1, -0.55], [x, 1.1, 0.55], 0.07, GREY_WOOD);
    }
    beam(
        &mut m,
        [-2.35, 2.72, 0.0],
        [2.35, 2.72, 0.0],
        0.1,
        GREY_WOOD,
    );
    for (row, (y, z)) in [
        (2.62f32, 0.0f32),
        (1.92, 0.3),
        (1.92, -0.3),
        (1.2, 0.52),
        (1.2, -0.52),
    ]
    .into_iter()
    .enumerate()
    {
        if row > 0 {
            m.tube(
                [-2.2, y, z],
                [2.2, y, z],
                0.028,
                0.028,
                5,
                shade(GREY_WOOD, row),
            );
        }
        for k in 0..13 {
            let n = row * 13 + k;
            if own(n) < 0.08 {
                continue;
            }
            let x = -1.86 + 0.31 * k as f32 + 0.05 * own(n + 2);
            let size = size(n);
            let l = size[1];
            m.tube([x, y, z], [x, y - 0.1, z], 0.008, 0.008, 3, STRAW);
            let c = shade(TINTED, n);
            m.ellipsoid_in([x, y - 0.1 - l, z], UPRIGHT, size, 5, 7, c);
        }
    }
    m
}

/// A fire in a ring of stones, logs to sit on, and something in the pot.
pub fn hearth() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..12 {
        let p = round(k as f32 / 12.0, 1.0, 0.1);
        blob(
            &mut m,
            p,
            [0.27, 0.2 + 0.07 * own(k), 0.25],
            shade(STONE, k * 3),
        );
    }
    m.disc([0.0, 0.06, 0.0], 0.95, UP, 14, [0.025, 0.02, 0.018]);
    for k in 0..6 {
        let a = k as f32 / 6.0 + 0.03;
        let c = scale(WOOD, 0.45);
        m.tube(
            round(a, 0.72, 0.1),
            round(a + 0.5, 0.05, 0.72),
            0.085,
            0.06,
            7,
            c,
        );
    }
    m.mat = MAT_LAMP;
    for k in 0..9 {
        let p = round(own(k), 0.5 * own(k + 11), 0.12);
        blob(&mut m, p, [0.1, 0.05, 0.1], [0.75, 0.13, 0.03]);
    }
    for (k, h) in [1.25f32, 0.9, 0.8, 0.95, 0.7, 0.6].into_iter().enumerate() {
        let r = if k == 0 { 0.0 } else { 0.3 };
        flame(&mut m, round(k as f32 / 5.0, r, 0.18), h);
    }
    m.mat = MAT_MATT;
    // The tripod and its pot.
    for k in 0..3 {
        m.tube(
            round(k as f32 / 3.0 + 0.1, 1.35, -0.1),
            [0.0, 2.7, 0.0],
            0.035,
            0.025,
            5,
            IRON,
        );
    }
    m.tube([0.0, 2.68, 0.0], [0.0, 1.95, 0.0], 0.012, 0.012, 4, IRON);
    m.ellipsoid_in([0.0, 1.62, 0.0], UPRIGHT, [0.32, 0.27, 0.32], 7, 12, IRON);
    m.torus([0.0, 1.83, 0.0], UP, 0.24, 0.03, 14, 5, IRON);
    for k in 0..3 {
        let a = k as f32 / 3.0 + 0.27;
        let (mid, along) = (round(a, 2.5, 0.24), round(a + 0.25, 0.85, 0.0));
        let c = shade([0.17, 0.115, 0.07], k * 5);
        let (p, q) = (add(mid, along), sub(mid, along));
        m.tube(p, q, 0.25, 0.23, 9, c);
        m.disc(p, 0.25, norm(along), 9, [0.4, 0.28, 0.15]);
        m.disc(q, 0.23, scale(norm(along), -1.0), 9, [0.4, 0.28, 0.15]);
    }
    m
}
