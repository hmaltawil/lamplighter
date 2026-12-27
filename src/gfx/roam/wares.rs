//! What the traders sell, as it looks: dyes for the cape, hats, flames,
//! sails for the glider, what is fitted to the boat; and the traders'
//! wagon itself; and what the horse wears.

use super::super::mesh::{
    Joints, Mesh, MAT_BOARDS, MAT_FABRIC, MAT_GLOSS, MAT_LAMP, MAT_MATT, MAT_WINDOW,
};
use super::math::*;
use std::f32::consts::{PI, TAU};

/// What the lamplighter wears and carries, each a number in its own list
/// below, and how far each thing they own has been bettered (0 to 3).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Looks {
    pub hat: usize,
    pub lamp: usize,
    pub flame: usize,
    pub sail: usize,
    pub lantern: u8,
    pub glider: u8,
    pub boat: u8,
    pub tack: u8,
    /// Seconds, for what moves by itself.
    pub time: f32,
}

/// A cape's cloth, its hem and collar, and its lining; and whether it has
/// stars in it.
pub struct Dye {
    pub cloth: V3,
    pub trim: V3,
    pub lining: V3,
    pub stars: bool,
}

const fn dye(cloth: V3, trim: V3, lining: V3) -> Dye {
    Dye {
        cloth,
        trim,
        lining,
        stars: false,
    }
}

/// Saffron, moss, lake, snow, harbour, blossom, nightfall.
pub const DYES: [Dye; 7] = [
    dye([0.80, 0.27, 0.035], [0.86, 0.56, 0.12], [0.32, 0.08, 0.05]),
    dye([0.16, 0.25, 0.06], [0.62, 0.50, 0.22], [0.26, 0.15, 0.05]),
    dye([0.02, 0.26, 0.27], [0.66, 0.34, 0.14], [0.03, 0.08, 0.12]),
    dye([0.66, 0.68, 0.70], [0.10, 0.24, 0.46], [0.30, 0.34, 0.42]),
    dye([0.03, 0.08, 0.27], [0.80, 0.76, 0.64], [0.45, 0.07, 0.05]),
    dye([0.78, 0.29, 0.38], [0.86, 0.72, 0.56], [0.36, 0.05, 0.14]),
    Dye {
        cloth: [0.060, 0.032, 0.17],
        trim: [0.42, 0.34, 0.74],
        lining: [0.02, 0.10, 0.17],
        stars: true,
    },
];

/// The horse's saddle cloths and their edges: its own, harvest, edelweiss,
/// plum, midwinter. (As `horse.rs` has its colours.)
pub const CLOTHS: [[[u8; 3]; 2]; 5] = [
    [[24, 66, 72], [214, 140, 48]],
    [[196, 146, 58], [122, 46, 30]],
    [[222, 216, 202], [62, 96, 74]],
    [[92, 34, 78], [222, 178, 96]],
    [[150, 40, 32], [236, 228, 210]],
];

/// Its leather, as good as the tack is.
pub const LEATHERS: [[u8; 3]; 4] = [[104, 57, 29], [132, 66, 28], [74, 34, 22], [40, 30, 34]];

/// The light of a lantern's flame, as it burns and as it falls on things.
pub struct Flame {
    pub burns: V3,
    pub falls: V3,
}

/// Ember, honey, jade, moonlight, rose, violet.
pub const FLAMES: [Flame; 6] = [
    Flame {
        burns: [1.0, 0.52, 0.13],
        falls: [1.5, 0.85, 0.36],
    },
    Flame {
        burns: [1.0, 0.74, 0.26],
        falls: [1.5, 1.08, 0.42],
    },
    Flame {
        burns: [0.24, 0.95, 0.42],
        falls: [0.55, 1.45, 0.72],
    },
    Flame {
        burns: [0.38, 0.74, 1.0],
        falls: [0.66, 1.05, 1.62],
    },
    Flame {
        burns: [1.0, 0.36, 0.48],
        falls: [1.6, 0.68, 0.82],
    },
    Flame {
        burns: [0.64, 0.36, 1.0],
        falls: [1.06, 0.70, 1.72],
    },
];

/// A colour to know each hat by.
pub const HATS: [V3; 7] = [
    [0.56, 0.40, 0.17],
    [0.085, 0.15, 0.05],
    [0.60, 0.57, 0.50],
    [0.72, 0.46, 0.05],
    [0.86, 0.42, 0.52],
    [0.80, 0.76, 0.68],
    [0.23, 0.12, 0.055],
];

const SAFFRON: V3 = [0.80, 0.27, 0.035];
const CREAM: V3 = [0.78, 0.68, 0.48];
const GILT: V3 = [0.86, 0.56, 0.12];
const NAVY: V3 = [0.025, 0.07, 0.22];
const RED: V3 = [0.62, 0.07, 0.04];

/// The colour of a glider's sail `u` across (-1 to 1) and `v` from its
/// front edge to its back.
pub fn sail_colour(kind: usize, u: f32, v: f32) -> V3 {
    let strip = ((u + 1.0) * 7.0).floor();
    let mid = u.abs() < 0.145;
    match kind {
        // Saffron, in strips.
        0 if mid => CREAM,
        0 if (strip as i32) % 4 == 1 => GILT,
        0 => SAFFRON,
        // Swallow: dark over the back, a red throat, pale at the edge.
        1 if mid && v < 0.4 => RED,
        1 if v > 0.78 => CREAM,
        1 => scale(NAVY, 1.0 + 0.5 * (1.0 - u.abs())),
        // Meadow: greens, with a daisy chain across.
        2 if (v - 0.5).abs() < 0.11 => [0.80, 0.74, 0.42],
        2 if (strip as i32) % 2 == 0 => [0.12, 0.30, 0.06],
        2 => [0.20, 0.42, 0.10],
        // Koi: white, with red clouds.
        3 => {
            let k = (u * 7.3 + 1.1).sin() * (v * 5.1 + u * 3.0).cos()
                + 0.55 * (u * 13.0 - v * 7.0).sin();
            if k > 0.42 {
                [0.72, 0.10, 0.035]
            } else {
                [0.80, 0.76, 0.68]
            }
        }
        // First light: rose at the middle to gold at the tips.
        4 => {
            let t = (u.abs() * 0.8 + v * 0.35).min(1.0);
            lerp([0.74, 0.18, 0.30], [0.95, 0.62, 0.18], t)
        }
        // Aurora: green to violet, in curtains.
        _ => {
            let t = 0.5 + 0.5 * (u * 5.0 + v * 2.4).sin();
            lerp([0.05, 0.50, 0.36], [0.30, 0.10, 0.58], t)
        }
    }
}

fn ribbon(m: &mut Mesh, line: &[V3], wide: V3, col: impl Fn(f32) -> V3) {
    let n = line.len() - 1;
    for k in 0..n {
        let w = |k: usize| scale(wide, 1.0 - 0.75 * k as f32 / n as f32);
        let (a, b) = (line[k], line[k + 1]);
        let q = [
            sub(a, w(k)),
            add(a, w(k)),
            add(b, w(k + 1)),
            sub(b, w(k + 1)),
        ];
        let c = col(k as f32 / n as f32);
        m.quad(q[0], q[1], q[2], q[3], c);
        let down = norm(cross(sub(q[1], q[0]), sub(q[3], q[0])));
        let q = q.map(|p| add(p, scale(down, -0.006)));
        m.quad(q[3], q[2], q[1], q[0], scale(c, 0.8));
    }
}

/// A streamer behind the glider from `from`: `axes` are the glider's right
/// and up, and back along the wind.
pub fn streamer(m: &mut Mesh, from: V3, axes: [V3; 3], long: f32, t: f32, c: V3) {
    let [right, up, back] = axes;
    let line: [V3; 9] = std::array::from_fn(|k| {
        let s = k as f32 / 8.0;
        let wave = 0.22 * s * (t * 8.0 - s * 7.5 + from[0]).sin();
        let fall = -0.25 * s * s;
        add(from, add(scale(back, long * s), scale(up, wave + fall)))
    });
    ribbon(m, &line, scale(right, 0.07), |s| scale(c, 1.0 - 0.35 * s));
}

// --- hats ------------------------------------------------------------------

/// A shape turned about the head's own upright: rings of (up, radius,
/// colour), each strip in the colour of its upper ring.
fn turned(m: &mut Mesh, j: &Joints, rings: &[(f32, f32, V3)], n: usize, tip: f32) {
    let [f, u, r] = j.head_axes;
    let at = |up: f32, radius: f32, k: usize| {
        let a = k as f32 / n as f32 * TAU;
        // (`tip` pushes it back or forward, further the higher it is.)
        let c = add(j.head, add(scale(u, up), scale(f, -0.012 + tip * up)));
        add(
            c,
            add(scale(f, a.cos() * radius), scale(r, a.sin() * radius)),
        )
    };
    for w in rings.windows(2) {
        let ((y0, r0, _), (y1, r1, c)) = (w[0], w[1]);
        for k in 0..n {
            let (a, b) = (at(y0, r0, k), at(y0, r0, k + 1));
            let (d, e) = (at(y1, r1, k), at(y1, r1, k + 1));
            m.tri(a, e, b, c);
            m.tri(a, d, e, c);
        }
    }
}

/// The underside of a brim, from its rim in to the head.
fn under(m: &mut Mesh, j: &Joints, rim: (f32, f32), inner: (f32, f32), n: usize, c: V3) {
    let [f, u, r] = j.head_axes;
    let at = |(up, radius): (f32, f32), k: usize| {
        let a = k as f32 / n as f32 * TAU;
        let c = add(j.head, add(scale(u, up - 0.007), scale(f, -0.012)));
        add(
            c,
            add(scale(f, a.cos() * radius), scale(r, a.sin() * radius)),
        )
    };
    for k in 0..n {
        m.quad(
            at(rim, k),
            at(rim, k + 1),
            at(inner, k + 1),
            at(inner, k),
            c,
        );
    }
}

/// The hats a trader has besides the lamplighter's own straw one (which is
/// kind 0, and `character::hat`'s).
pub fn hat(m: &mut Mesh, j: &Joints, kind: usize) {
    let [f, u, r] = j.head_axes;
    let at = |x: f32, y: f32, z: f32| add(j.head, add(scale(f, x), add(scale(u, y), scale(r, z))));
    m.mat = MAT_MATT;
    match kind {
        // The miller's felt: green, a band, and a feather.
        1 => {
            let felt = [0.085, 0.15, 0.05];
            turned(
                m,
                j,
                &[
                    (0.060, 0.225, felt),
                    (0.072, 0.222, felt),
                    (0.062, 0.135, scale(felt, 1.15)),
                    (0.100, 0.130, [0.42, 0.20, 0.06]),
                    (0.190, 0.112, felt),
                    (0.225, 0.075, scale(felt, 1.2)),
                    (0.215, 0.004, scale(felt, 1.1)),
                ],
                20,
                -0.10,
            );
            under(m, j, (0.060, 0.225), (0.055, 0.10), 20, scale(felt, 0.6));
            let line: [V3; 6] = std::array::from_fn(|k| {
                let s = k as f32 / 5.0;
                at(
                    0.03 - 0.20 * s,
                    0.09 + 0.22 * s - 0.05 * s * s,
                    0.128 + 0.015 * s,
                )
            });
            ribbon(m, &line, scale(f, 0.022), |s| {
                if s > 0.7 {
                    [0.62, 0.10, 0.05]
                } else {
                    [0.74, 0.68, 0.52]
                }
            });
        }
        // Mountain wool: a knitted cap, its bobble, and flaps for the ears.
        2 => {
            let wool = [0.60, 0.57, 0.50];
            let band = [0.50, 0.07, 0.05];
            turned(
                m,
                j,
                &[
                    (0.020, 0.108, band),
                    (0.022, 0.132, band),
                    (0.062, 0.136, band),
                    (0.080, 0.130, wool),
                    (0.110, 0.126, [0.08, 0.16, 0.30]),
                    (0.130, 0.120, wool),
                    (0.180, 0.088, wool),
                    (0.212, 0.004, wool),
                ],
                18,
                -0.05,
            );
            m.ellipsoid_in(at(-0.02, 0.235, 0.0), [f, u, r], [0.047; 3], 6, 9, wool);
            for s in [-1.0f32, 1.0] {
                m.ellipsoid_in(
                    at(-0.01, -0.03, 0.105 * s),
                    [f, u, r],
                    [0.052, 0.075, 0.018],
                    6,
                    8,
                    band,
                );
                m.tube(
                    at(-0.005, -0.09, 0.105 * s),
                    at(0.03, -0.23, 0.10 * s),
                    0.008,
                    0.006,
                    4,
                    wool,
                );
            }
        }
        // The harbour's oilskin: a sou'wester, long at the back.
        3 => {
            let oil = [0.72, 0.46, 0.05];
            const N: usize = 20;
            let brim = |k: usize, y: f32| {
                let a = k as f32 / N as f32 * TAU;
                let back = (0.5 - 0.5 * a.cos()).powi(2);
                let radius = 0.172 + 0.115 * back;
                at(
                    -0.012 + a.cos() * radius,
                    y - 0.095 * back + 0.02 * a.cos().max(0.0),
                    a.sin() * (0.178 + 0.01 * back),
                )
            };
            let ring = |k: usize, y: f32, radius: f32| {
                let a = k as f32 / N as f32 * TAU;
                at(-0.012 + a.cos() * radius, y, a.sin() * radius)
            };
            m.mat = MAT_GLOSS;
            for k in 0..N {
                let (a, b) = (brim(k, 0.035), brim(k + 1, 0.035));
                let (c, d) = (ring(k + 1, 0.07, 0.133), ring(k, 0.07, 0.133));
                m.quad(a, d, c, b, oil);
                m.quad(
                    brim(k + 1, 0.027),
                    ring(k + 1, 0.06, 0.12),
                    ring(k, 0.06, 0.12),
                    brim(k, 0.027),
                    scale(oil, 0.45),
                );
            }
            turned(
                m,
                j,
                &[
                    (0.070, 0.133, oil),
                    (0.135, 0.120, oil),
                    (0.185, 0.082, scale(oil, 1.08)),
                    (0.205, 0.004, scale(oil, 1.1)),
                ],
                12,
                -0.04,
            );
        }
        // A crown of blossom.
        4 => {
            const N: usize = 13;
            m.torus(
                at(-0.012, 0.072, 0.0),
                u,
                0.122,
                0.012,
                20,
                5,
                [0.09, 0.15, 0.04],
            );
            for k in 0..N {
                let a = k as f32 / N as f32 * TAU;
                let y = 0.075 + 0.012 * (k as f32 * 2.4).sin();
                let (s, c) = a.sin_cos();
                let mid = at(-0.012 + c * 0.128, y, s * 0.128);
                let out = norm(add(scale(f, c), add(scale(r, s), scale(u, 0.55))));
                let side = norm(cross(out, u));
                let top = cross(side, out);
                let big = 0.034 + 0.012 * (k as f32 * 1.7).cos();
                let pink = lerp([0.86, 0.42, 0.52], [0.90, 0.74, 0.74], (k % 3) as f32 / 2.0);
                for p in 0..5 {
                    let b = p as f32 / 5.0 * TAU + k as f32;
                    let dir = |b: f32| add(scale(side, b.cos()), scale(top, b.sin()));
                    let tip = add(mid, add(scale(dir(b), big), scale(out, 0.012)));
                    let l = add(mid, scale(dir(b - 0.5), big * 0.72));
                    let q = add(mid, scale(dir(b + 0.5), big * 0.72));
                    m.tri(mid, l, tip, pink);
                    m.tri(mid, tip, q, scale(pink, 0.93));
                    m.tri(mid, tip, l, scale(pink, 0.6));
                    m.tri(mid, q, tip, scale(pink, 0.6));
                }
                m.ellipsoid_in(
                    add(mid, scale(out, 0.01)),
                    [f, u, r],
                    [0.009; 3],
                    4,
                    5,
                    GILT,
                );
            }
        }
        // A fox's mask, pushed up on the brow, and a hood behind it.
        5 => {
            let hood = [0.16, 0.05, 0.03];
            turned(
                m,
                j,
                &[
                    (0.045, 0.126, hood),
                    (0.115, 0.128, hood),
                    (0.170, 0.094, hood),
                    (0.200, 0.004, hood),
                ],
                16,
                -0.12,
            );
            let white = [0.80, 0.76, 0.68];
            let mask = |y: f32, z: f32| {
                let round = 0.145 - 1.6 * z * z;
                at(
                    round + 0.03 * (0.10 - (y - 0.10).abs()).max(0.0),
                    y + 0.012,
                    z,
                )
            };
            let nose = at(0.205, 0.052, 0.0);
            let rim = [
                mask(0.175, 0.0),
                mask(0.165, 0.055),
                mask(0.115, 0.082),
                mask(0.060, 0.050),
                mask(0.035, 0.0),
                mask(0.060, -0.050),
                mask(0.115, -0.082),
                mask(0.165, -0.055),
            ];
            for k in 0..8 {
                let (a, b) = (rim[k], rim[(k + 1) % 8]);
                m.tri(nose, b, a, scale(white, 1.0 - 0.04 * (k % 3) as f32));
                m.tri(nose, a, b, scale(white, 0.5));
            }
            for s in [-1.0f32, 1.0] {
                let (a, b) = (mask(0.150, 0.030 * s), mask(0.125, 0.082 * s));
                let tip = at(0.10, 0.268, 0.075 * s);
                let back = at(0.075, 0.150, 0.060 * s);
                for (p, q, w) in [(a, b, tip), (b, back, tip), (back, a, tip)] {
                    m.tri(p, q, w, white);
                    m.tri(p, w, q, RED);
                }
                // Eyes and whisker marks, painted.
                let e = |x: f32, y: f32| at(0.178 + x, y, 0.036 * s);
                m.tube(
                    e(-0.012, 0.128),
                    e(0.004, 0.105),
                    0.004,
                    0.009,
                    4,
                    [0.03; 3],
                );
                m.tube(
                    at(0.168, 0.078, 0.036 * s),
                    at(0.142, 0.078, 0.062 * s),
                    0.005,
                    0.002,
                    4,
                    RED,
                );
            }
            m.ellipsoid_in(nose, [f, u, r], [0.010; 3], 4, 6, [0.03; 3]);
        }
        // The north's hood: hide, with a ruff of pale fur round the face.
        6 => {
            let hide = [0.23, 0.12, 0.055];
            turned(
                m,
                j,
                &[
                    (-0.150, 0.150, scale(hide, 0.8)),
                    (-0.060, 0.138, hide),
                    (0.060, 0.140, hide),
                    (0.135, 0.120, hide),
                    (0.190, 0.080, scale(hide, 1.1)),
                    (0.215, 0.004, scale(hide, 1.15)),
                ],
                18,
                -0.10,
            );
            const N: usize = 16;
            for k in 0..N {
                let a = k as f32 / N as f32 * TAU;
                let big = 0.036 + 0.007 * (k as f32 * 2.7).sin();
                let p = at(
                    0.085 - 0.03 * a.cos(),
                    0.022 + 0.142 * a.cos(),
                    0.122 * a.sin(),
                );
                let fur = scale([0.72, 0.66, 0.55], 0.88 + 0.12 * (k as f32 * 1.9).cos());
                m.ellipsoid_in(p, [f, u, r], [big * 0.9, big, big], 5, 7, fur);
            }
            // Its cords, with a bead each.
            for s in [-1.0f32, 1.0] {
                let (a, b) = (at(0.12, -0.12, 0.035 * s), at(0.13, -0.22, 0.045 * s));
                m.tube(a, b, 0.005, 0.005, 4, scale(hide, 0.5));
                m.ellipsoid_in(b, [f, u, r], [0.012; 3], 4, 6, RED);
            }
        }
        _ => {}
    }
    m.mat = MAT_MATT;
}

/// A star of six points.
fn star(m: &mut Mesh, p: V3, r: f32, axes: [V3; 3], c: V3) {
    let ends: [V3; 6] =
        std::array::from_fn(|k| scale(axes[k / 2], if k % 2 == 0 { r } else { -r }));
    let thin = 0.3;
    for k in 0..6 {
        let tip = add(p, scale(ends[k], 1.5));
        let others: Vec<V3> = [(k / 2 + 1) % 3, (k / 2 + 2) % 3]
            .iter()
            .flat_map(|a| [scale(axes[*a], r * thin), scale(axes[*a], -r * thin)])
            .collect();
        let round = [others[0], others[2], others[1], others[3]];
        for i in 0..4 {
            let (a, b) = (add(p, round[i]), add(p, round[(i + 1) % 4]));
            m.tri(a, b, tip, c);
            m.tri(b, a, tip, c);
        }
    }
}

// --- the lantern -----------------------------------------------------------

/// The main colour of each lantern, for the page: brass, gourd, glass float,
/// larch, ship's brass, paper, horn.
pub const LAMPS: [V3; 7] = [
    [0.42, 0.25, 0.07],
    [0.62, 0.22, 0.03],
    [0.16, 0.42, 0.40],
    [0.30, 0.15, 0.06],
    [0.52, 0.33, 0.10],
    [0.80, 0.64, 0.42],
    [0.62, 0.50, 0.34],
];

const UPRIGHT: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// The lantern itself, of the kind they carry: `at` goes down from where it
/// hangs, its flame at 0.235. `glow` is its flame's light.
pub fn lamp(m: &mut Mesh, at: impl Fn(f32) -> V3, kind: usize, glow: V3) {
    let up = UPRIGHT[1];
    let body = LAMPS[kind.min(LAMPS.len() - 1)];
    let iron = [0.045, 0.040, 0.042];
    let round = |k: usize, n: usize, r: f32| {
        let a = k as f32 / n as f32 * TAU + 0.4;
        [a.cos() * r, 0.0, a.sin() * r]
    };
    m.mat = MAT_GLOSS;
    let ring = if kind == 0 || kind == 4 { body } else { iron };
    m.torus(at(0.05), [1.0, 0.0, 0.0], 0.05, 0.007, 10, 4, ring);
    let flame = |m: &mut Mesh, r: V3| {
        m.mat = MAT_LAMP;
        m.ellipsoid_in(at(0.235), UPRIGHT, r, 6, 8, glow);
    };
    match kind {
        // A gourd, light showing through its skin and out of holes in it.
        1 => {
            m.mat = MAT_MATT;
            m.tube(at(0.09), at(0.155), 0.012, 0.022, 6, [0.12, 0.16, 0.04]);
            m.mat = MAT_LAMP;
            let skin = [body[0] * glow[0], body[1] * glow[1], body[2] * glow[2]];
            for k in 0..7 {
                let c = add(at(0.24), round(k, 7, 0.036));
                m.ellipsoid_in(c, UPRIGHT, [0.052, 0.092, 0.052], 6, 7, scale(skin, 0.07));
            }
            for k in 0..7 {
                for (d, r) in [(0.205, 0.081), (0.265, 0.084)] {
                    let c = add(at(d), round(k, 7, r));
                    m.ellipsoid_in(c, UPRIGHT, [0.013; 3], 4, 5, glow);
                }
            }
        }
        // A ball of green glass in its net.
        2 => {
            m.mat = MAT_LAMP;
            let glass = [0.55 * glow[0], 0.95 * glow[1], 0.55 * glow[2] + 0.10];
            m.ellipsoid_in(at(0.235), UPRIGHT, [0.088; 3], 9, 12, scale(glass, 0.06));
            m.mat = MAT_MATT;
            let rope = [0.46, 0.34, 0.18];
            m.tube(at(0.09), at(0.15), 0.008, 0.012, 5, rope);
            for k in 0..4 {
                let a = k as f32 / 4.0 * PI;
                m.torus(
                    at(0.235),
                    [a.cos(), 0.0, a.sin()],
                    0.091,
                    0.0055,
                    16,
                    4,
                    rope,
                );
            }
            for (d, r) in [(0.19, 0.081), (0.235, 0.092), (0.28, 0.081)] {
                m.torus(at(d), up, r, 0.0055, 14, 4, rope);
            }
            m.tube(at(0.32), at(0.40), 0.014, 0.004, 5, rope);
        }
        // Larch boards, and a roof.
        3 => {
            flame(m, [0.040, 0.066, 0.040]);
            m.mat = MAT_BOARDS;
            let corner = |d: f32, x: f32, z: f32| add(at(d), [x, 0.0, z]);
            for (x, z) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                let (x, z) = (x * 0.066, z * 0.066);
                m.tube(
                    corner(0.145, x, z),
                    corner(0.335, x, z),
                    0.012,
                    0.012,
                    4,
                    body,
                );
            }
            let slab = |m: &mut Mesh, d: f32, r: f32, h: f32| {
                let c = at(d);
                m.cuboid(
                    [c[0] - r, c[1] - h, c[2] - r],
                    [c[0] + r, c[1] + h, c[2] + r],
                    body,
                );
            };
            slab(m, 0.335, 0.086, 0.010);
            slab(m, 0.150, 0.078, 0.007);
            // Both sides of the roof, over the front and the back.
            let dark = scale(body, 0.6);
            for s in [-1.0f32, 1.0] {
                let ridge = [corner(0.088, 0.0, -0.105), corner(0.088, 0.0, 0.105)];
                let eave = [
                    corner(0.160, s * 0.108, -0.105),
                    corner(0.160, s * 0.108, 0.105),
                ];
                m.quad(ridge[0], eave[0], eave[1], ridge[1], dark);
                m.quad(ridge[1], eave[1], eave[0], ridge[0], dark);
            }
        }
        // Rings of thick glass between brass caps.
        4 => {
            m.mat = MAT_LAMP;
            for k in 0..5 {
                let off = (k as f32 - 2.0) * 0.027;
                let r = 0.070 - 7.0 * off * off;
                m.torus(at(0.235 + off), up, r, 0.014, 14, 6, scale(glow, 0.3));
            }
            m.mat = MAT_GLOSS;
            m.tube(at(0.085), at(0.125), 0.022, 0.050, 10, body);
            m.tube(at(0.125), at(0.160), 0.090, 0.082, 12, body);
            m.disc(at(0.125), 0.090, up, 12, body);
            m.tube(at(0.310), at(0.345), 0.082, 0.092, 12, body);
            for k in 0..3 {
                let o = round(k, 3, 0.092);
                m.tube(add(at(0.150), o), add(at(0.330), o), 0.006, 0.006, 4, body);
            }
        }
        // Paper on hoops, a tassel under it.
        5 => {
            m.mat = MAT_LAMP;
            let paper = [glow[0], glow[1] * 0.92 + 0.04, glow[2] * 0.85 + 0.08];
            m.ellipsoid_in(
                at(0.24),
                UPRIGHT,
                [0.090, 0.118, 0.090],
                8,
                12,
                scale(paper, 0.16),
            );
            m.mat = MAT_MATT;
            for k in 0..5 {
                let off = (k as f32 - 2.0) * 0.040;
                let r = 0.091 * (1.0 - (off / 0.118).powi(2)).sqrt();
                m.torus(at(0.24 + off), up, r, 0.0028, 14, 3, scale(body, 0.45));
            }
            m.tube(at(0.115), at(0.140), 0.044, 0.050, 10, iron);
            m.tube(at(0.340), at(0.365), 0.050, 0.044, 10, iron);
            m.tube(at(0.365), at(0.470), 0.007, 0.016, 6, [0.45, 0.05, 0.04]);
        }
        // Panes of horn in iron, two tines over them.
        6 => {
            m.mat = MAT_LAMP;
            let horn = [glow[0] * 0.95, glow[1] * 0.80, glow[2] * 0.70];
            m.tube(at(0.155), at(0.325), 0.058, 0.076, 8, scale(horn, 0.16));
            m.mat = MAT_GLOSS;
            m.tube(at(0.095), at(0.158), 0.016, 0.070, 8, iron);
            m.tube(at(0.322), at(0.342), 0.084, 0.078, 8, iron);
            for k in 0..4 {
                let (a, b) = (round(k, 4, 0.062), round(k, 4, 0.080));
                m.tube(add(at(0.155), a), add(at(0.325), b), 0.006, 0.006, 4, iron);
            }
            m.mat = MAT_MATT;
            for s in [-1.0f32, 1.0] {
                let p = |x: f32, d: f32| add(at(d), [s * x, 0.0, 0.0]);
                m.tube(p(0.030, 0.125), p(0.100, 0.095), 0.011, 0.009, 5, body);
                m.tube(p(0.100, 0.095), p(0.125, 0.020), 0.009, 0.003, 5, body);
                m.tube(p(0.080, 0.103), p(0.075, 0.045), 0.007, 0.002, 5, body);
            }
        }
        // The brass one: a cage about a flame.
        _ => {
            m.tube(at(0.1), at(0.15), 0.02, 0.085, 8, body);
            m.tube(at(0.31), at(0.335), 0.08, 0.075, 8, body);
            m.disc(at(0.335), 0.075, [0.0, -1.0, 0.0], 8, body);
            for k in 0..4 {
                let o = round(k, 4, 0.068);
                m.tube(add(at(0.15), o), add(at(0.31), o), 0.006, 0.006, 4, body);
            }
            flame(m, [0.042, 0.07, 0.042]);
        }
    }
    m.mat = MAT_MATT;
}

/// What a bettered lantern has besides: a hood of glass, a crown, and last
/// a ring of sparks that go round it. `at` is a place down from its hook.
pub fn lantern_fittings(m: &mut Mesh, at: impl Fn(f32) -> V3, level: u8, burns: V3, t: f32) {
    let up = [0.0, 1.0, 0.0];
    let brass = [0.50, 0.31, 0.08];
    if level >= 1 {
        m.mat = MAT_GLOSS;
        m.torus(at(0.15), up, 0.092, 0.010, 14, 5, brass);
        m.torus(at(0.315), up, 0.090, 0.010, 14, 5, brass);
    }
    if level >= 2 {
        m.mat = MAT_GLOSS;
        for k in 0..6 {
            let a = k as f32 / 6.0 * TAU;
            let o = [a.cos() * 0.095, 0.0, a.sin() * 0.095];
            let out = [a.cos() * 0.145, 0.0, a.sin() * 0.145];
            m.tube(
                add(at(0.15), o),
                add(at(0.075), out),
                0.010,
                0.002,
                4,
                brass,
            );
        }
    }
    if level >= 3 {
        m.mat = MAT_LAMP;
        for k in 0..5 {
            let a = k as f32 / 5.0 * TAU + t * 1.6;
            let p = add(
                at(0.235),
                [0.20 * a.cos(), 0.05 * (a * 2.0 + t).sin(), 0.20 * a.sin()],
            );
            star(
                m,
                p,
                0.016,
                [[1.0, 0.0, 0.0], up, [0.0, 0.0, 1.0]],
                scale(burns, 0.9),
            );
        }
    }
    m.mat = MAT_MATT;
}

// --- the boat --------------------------------------------------------------

/// What better tack puts round the horse's neck: a collar and a bell, then
/// three, then a small lamp at its chest. `at` gives a place on its neck.
pub fn horse_fittings(m: &mut Mesh, at: impl Fn(V3) -> V3, level: u8, burns: V3) {
    if level == 0 {
        return;
    }
    let leather = super::colour(LEATHERS[level.min(3) as usize]);
    let metal = if level >= 3 {
        [0.62, 0.64, 0.68]
    } else {
        [0.62, 0.38, 0.10]
    };
    // Round the neck where it meets the chest, lower in front.
    let ring = |a: f32| {
        let (s, c) = a.sin_cos();
        at([0.53 - 0.20 * c, 1.42 + 0.235 * c, 0.165 * s])
    };
    const N: usize = 20;
    let a = |k: usize| k as f32 / N as f32 * TAU;
    for k in 0..N {
        m.mat = MAT_FABRIC;
        m.tube(ring(a(k)), ring(a(k + 1)), 0.017, 0.017, 6, leather);
        if level >= 2 && k % 2 == 0 {
            m.mat = MAT_GLOSS;
            let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
            m.ellipsoid_in(ring(a(k)), axes, [0.022; 3], 4, 6, metal);
        }
    }
    let mut bell = |p: V3, r: f32| {
        m.mat = MAT_GLOSS;
        let down = |y: f32| [p[0], p[1] - y * r, p[2]];
        m.tube(down(0.2), down(1.0), r * 0.45, r * 0.7, 9, metal);
        m.tube(down(1.0), down(2.0), r * 0.7, r, 9, metal);
        m.ellipsoid_in(
            down(2.05),
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [r * 0.3; 3],
            4,
            6,
            leather,
        );
    };
    if level < 3 {
        bell(ring(PI), 0.045);
    }
    if level >= 2 {
        bell(ring(PI - 0.6), 0.034);
        bell(ring(PI + 0.6), 0.034);
    }
    if level >= 3 {
        hung(m, ring(PI), 0.052, burns, true);
    }
}

/// What is fitted to the boat: copper along her hull, then a mast and a
/// sail, then a kite's rig and lights along it. In the boat's own terms:
/// x forward, y up, z right.
pub fn boat_fittings(level: u8, sail: usize) -> Mesh {
    let mut m = Mesh::default();
    let wood = [0.2, 0.1, 0.045];
    if level >= 1 {
        m.mat = MAT_GLOSS;
        let copper = [0.52, 0.20, 0.09];
        for s in [-1.0f32, 1.0] {
            let side = |t: f32| {
                let wide = if t < 0.0 {
                    1.0 - 0.38 * t * t
                } else {
                    (1.0 - t.powf(2.3)).max(0.02)
                };
                let h = 0.42 * (1.0 + 0.45 * t.max(0.0).powi(2) + 0.12 * t * t);
                [2.3 * t, h * 0.72, s * (0.72 * wide * 0.93 + 0.02)]
            };
            for k in 0..12 {
                let t = |k: usize| -1.0 + 2.0 * k as f32 / 12.0;
                m.tube(side(t(k)), side(t(k + 1)), 0.035, 0.035, 5, copper);
            }
        }
    }
    if level >= 2 {
        m.mat = MAT_MATT;
        let tall = if level >= 3 { 5.2 } else { 4.3 };
        m.tube([0.75, 0.1, 0.0], [0.75, tall, 0.0], 0.05, 0.03, 7, wood);
        m.tube([0.75, 1.55, 0.0], [-1.75, 1.6, 0.45], 0.035, 0.028, 6, wood);
        // The sail, in the glider's own cloth.
        let p = |i: usize, k: usize| {
            let (u, v) = (i as f32 / 6.0, k as f32 / 8.0);
            let foot = lerp([0.70, 1.62, 0.0], [-1.72, 1.66, 0.45], u);
            let head = [0.72, tall - 0.12, 0.0];
            let q = lerp(foot, head, v);
            let belly = 0.42 * (PI * u).sin() * (1.0 - v) * (0.5 + v);
            add(q, [0.0, 0.0, belly])
        };
        m.mat = MAT_FABRIC;
        for i in 0..6 {
            for k in 0..8 {
                let q = [p(i, k), p(i + 1, k), p(i + 1, k + 1), p(i, k + 1)];
                let c = sail_colour(
                    sail,
                    (i as f32 + 0.5) / 6.0 * 1.6 - 0.6,
                    (k as f32 + 0.5) / 8.0,
                );
                m.quad(q[0], q[1], q[2], q[3], c);
                let q = q.map(|a| add(a, [0.0, 0.0, 0.012]));
                m.quad(q[3], q[2], q[1], q[0], c);
            }
        }
        m.mat = MAT_MATT;
    }
    if level >= 3 {
        // Lights up the forestay.
        let (a, b) = ([0.75, 5.1, 0.0], [2.0, 1.5, 0.0]);
        m.tube(a, b, 0.008, 0.008, 3, wood);
        for k in 1..6 {
            let q = lerp(a, b, k as f32 / 6.0);
            m.mat = MAT_LAMP;
            m.ellipsoid_in(
                add(q, [0.0, -0.10, 0.0]),
                [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                [0.055, 0.075, 0.055],
                5,
                7,
                [1.0, 0.50, 0.14],
            );
            m.mat = MAT_MATT;
        }
    }
    m
}

// --- the traders' wagon ----------------------------------------------------

/// The wagon, its side let down as a counter towards +z, facing the road:
/// about 5 m long. `trade` is the land's own (its colours, and what hangs
/// from the eaves); from beyond some 50 m it is made of less (`near`).
pub fn wagon(trade: usize, near: bool) -> Mesh {
    let mut m = Mesh::default();
    let d = |close: usize, far: usize| if near { close } else { far };
    let wood = [0.22, 0.105, 0.045];
    let north = trade % 6 == 5;
    let dark = if north {
        [0.024, 0.015, 0.011]
    } else {
        [0.12, 0.055, 0.028]
    };
    let body = [
        [0.10, 0.20, 0.07],
        [0.02, 0.17, 0.19],
        [0.36, 0.06, 0.04],
        [0.04, 0.10, 0.26],
        [0.45, 0.10, 0.12],
        [0.27, 0.028, 0.016],
    ][trade % 6];
    let trim = if north { CREAM } else { [0.70, 0.46, 0.13] };
    let (long, deep) = (2.15f32, 1.0f32);
    let (floor, eaves) = (0.95f32, 2.85f32);

    // Wheels, their spokes and hubs.
    if north {
        runners(&mut m, long, deep, dark, trim);
    }
    for x in [-1.35f32, 1.35].into_iter().filter(|_| !north) {
        for z in [-deep - 0.10, deep + 0.10] {
            let c = [x, 0.58, z];
            m.mat = MAT_MATT;
            m.torus(c, [0.0, 0.0, 1.0], 0.56, 0.055, d(18, 9), d(5, 3), dark);
            if near {
                m.torus(c, [0.0, 0.0, 1.0], 0.47, 0.022, 18, 3, trim);
            }
            for k in 0..8 {
                let a = k as f32 / 8.0 * TAU;
                m.tube(
                    c,
                    add(c, [a.cos() * 0.54, a.sin() * 0.54, 0.0]),
                    0.035,
                    0.026,
                    d(4, 3),
                    trim,
                );
            }
            m.ellipsoid_in(
                c,
                [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                [0.11, 0.11, 0.10],
                d(5, 3),
                d(8, 5),
                wood,
            );
        }
        m.tube([x, 0.58, -deep], [x, 0.58, deep], 0.05, 0.05, 6, dark);
    }
    // The bed, and the shafts resting on the ground ahead.
    m.mat = MAT_BOARDS;
    m.cuboid([-long, floor - 0.16, -deep], [long, floor, deep], wood);
    m.mat = MAT_MATT;
    for z in [-0.45f32, 0.45] {
        m.tube(
            [long, floor - 0.08, z],
            [long + 1.75, 0.10, z * 0.85],
            0.045,
            0.035,
            6,
            wood,
        );
    }
    // Back and ends, boarded; the front open above the counter.
    m.mat = MAT_BOARDS;
    m.cuboid([-long, floor, -deep], [long, eaves, -deep + 0.07], body);
    for s in [-1.0f32, 1.0] {
        let x = s * long;
        let (a, b) = (x.min(x - s * 0.07), x.max(x - s * 0.07));
        m.cuboid([a, floor, -deep], [b, eaves, deep], body);
        m.mat = MAT_WINDOW;
        let out = x + s * 0.012;
        m.cuboid(
            [out.min(x), 1.75, -0.32],
            [out.max(x), 2.35, 0.32],
            [0.95, 0.58, 0.22],
        );
        m.mat = MAT_MATT;
        for (lo, hi) in [
            ([1.69, -0.38], [1.75, 0.38]),
            ([2.35, -0.38], [2.41, 0.38]),
            ([1.69, -0.38], [2.41, -0.32]),
            ([1.69, 0.32], [2.41, 0.38]),
            ([1.75, -0.02], [2.35, 0.02]),
        ] {
            let far = x + s * 0.03;
            m.cuboid([far.min(x), lo[0], lo[1]], [far.max(x), hi[0], hi[1]], trim);
        }
        m.mat = MAT_BOARDS;
    }
    m.cuboid([-long, floor, deep - 0.07], [long, 1.55, deep], body);
    m.mat = MAT_MATT;
    // Corner posts and rails, gilt.
    for x in [-long, long] {
        for z in [-deep, deep] {
            m.tube(
                [x, floor - 0.1, z],
                [x, eaves + 0.05, z],
                0.055,
                0.055,
                7,
                trim,
            );
        }
    }
    for z in [-deep, deep] {
        m.tube([-long, eaves, z], [long, eaves, z], 0.045, 0.045, 6, trim);
        m.tube([-long, floor, z], [long, floor, z], 0.035, 0.035, 6, trim);
    }
    // The counter, on its brackets, and what is laid out on it.
    m.mat = MAT_BOARDS;
    m.cuboid(
        [-long + 0.12, 1.53, deep - 0.05],
        [long - 0.12, 1.59, deep + 0.62],
        [0.36, 0.20, 0.09],
    );
    m.mat = MAT_MATT;
    for x in [-1.6f32, 0.0, 1.6] {
        m.tube(
            [x, 1.12, deep],
            [x, 1.52, deep + 0.5],
            0.028,
            0.028,
            5,
            wood,
        );
    }
    if near {
        goods(&mut m, trade, 1.59, deep + 0.28);
    }
    // Shelves of jars behind, lit from within.
    let ids = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for (y, n) in [(1.85f32, 9), (2.32, 8)] {
        m.mat = MAT_MATT;
        m.cuboid([-1.9, y - 0.03, -deep + 0.08], [1.9, y, -deep + 0.36], wood);
        for k in 0..n {
            let x = -1.7 + 3.4 * k as f32 / (n - 1) as f32;
            let h = 0.10 + 0.03 * ((k * 7 + n) % 3) as f32;
            let glow = FLAMES[(k * 5 + trade + n) % 6].burns;
            m.mat = MAT_LAMP;
            m.ellipsoid_in(
                [x, y + h, -deep + 0.22],
                ids,
                [0.075, h, 0.075],
                d(5, 2),
                d(7, 4),
                scale(glow, 0.55),
            );
            if !near {
                continue;
            }
            m.mat = MAT_MATT;
            m.tube(
                [x, y + 2.0 * h - 0.03, -deep + 0.22],
                [x, y + 2.0 * h + 0.03, -deep + 0.22],
                0.05,
                0.05,
                6,
                dark,
            );
        }
    }
    // A bowed canvas roof, striped, and its awning over the counter.
    m.mat = MAT_FABRIC;
    let n = d(12, 6);
    let bow = |k: usize| {
        let a = PI * k as f32 / n as f32;
        [eaves + 0.72 * a.sin(), -(deep + 0.16) * a.cos()]
    };
    let strips = 12;
    for i in 0..strips {
        let x = |i: usize| -long - 0.14 + (2.0 * long + 0.28) * i as f32 / strips as f32;
        let c = if i % 2 == 0 {
            scale(body, if north { 1.3 } else { 1.9 })
        } else {
            CREAM
        };
        for k in 0..n {
            let ([y0, z0], [y1, z1]) = (bow(k), bow(k + 1));
            let q = [
                [x(i), y0, z0],
                [x(i), y1, z1],
                [x(i + 1), y1, z1],
                [x(i + 1), y0, z0],
            ];
            m.quad(q[0], q[1], q[2], q[3], c);
            let q = q.map(|p| [p[0], p[1] - 0.014, p[2] * 0.985]);
            m.quad(q[3], q[2], q[1], q[0], scale(c, 0.7));
        }
        // The awning, its hem cut in scallops.
        let (y0, z0) = (eaves - 0.02, deep + 0.10);
        let (y1, z1) = (2.50, deep + 1.15);
        let q = [
            [x(i), y0, z0],
            [x(i), y1, z1],
            [x(i + 1), y1, z1],
            [x(i + 1), y0, z0],
        ];
        m.quad(q[0], q[1], q[2], q[3], c);
        let low = q.map(|p| [p[0], p[1] - 0.014, p[2]]);
        m.quad(low[3], low[2], low[1], low[0], scale(c, 0.7));
        let mid = (x(i) + x(i + 1)) / 2.0;
        for (a, b) in [(x(i), mid), (mid, x(i + 1))] {
            let drop =
                |x: f32| y1 - 0.10 - 0.09 * (1.0 - ((x - mid) / (mid - q[0][0])).powi(2)).max(0.0);
            let p = [[a, y1, z1], [a, drop(a), z1], [b, drop(b), z1], [b, y1, z1]];
            m.quad(p[0], p[1], p[2], p[3], c);
            let p = p.map(|v| [v[0], v[1], v[2] - 0.012]);
            m.quad(p[3], p[2], p[1], p[0], scale(c, 0.7));
        }
    }
    if north {
        snow(&mut m, long, eaves, deep);
    }
    // The ends of the roof.
    for s in [-1.0f32, 1.0] {
        let x = s * (long + 0.02);
        m.mat = MAT_BOARDS;
        for k in 0..n {
            let ([y0, z0], [y1, z1]) = (bow(k), bow(k + 1));
            let mid = [x, eaves - 0.05, 0.0];
            let (a, b) = ([x, y0, z0 * 0.98], [x, y1, z1 * 0.98]);
            if s > 0.0 {
                m.tri(mid, a, b, body);
            } else {
                m.tri(mid, b, a, body);
            }
        }
    }
    m.mat = MAT_MATT;
    for x in [-long + 0.2, long - 0.2] {
        m.tube(
            [x, 1.0, deep + 1.12],
            [x, 2.52, deep + 1.12],
            0.028,
            0.028,
            6,
            wood,
        );
        m.tube(
            [x, -0.6, deep + 1.12],
            [x, 1.0, deep + 1.12],
            0.028,
            0.028,
            6,
            wood,
        );
    }
    // Lanterns along the awning, and one on a tall crook to be seen from
    // far down the road.
    for k in 0..5 {
        let x = -1.7 + 3.4 * k as f32 / 4.0;
        hung(&mut m, [x, 2.38, deep + 1.05], 0.10, FLAMES[0].burns, near);
    }
    m.tube(
        [-long - 0.25, -0.6, deep + 0.5],
        [-long - 0.25, 4.6, deep + 0.5],
        0.05,
        0.035,
        7,
        wood,
    );
    m.tube(
        [-long - 0.25, 4.6, deep + 0.5],
        [-long - 0.25, 4.85, deep + 0.95],
        0.035,
        0.028,
        6,
        wood,
    );
    m.tube(
        [-long - 0.25, 4.85, deep + 0.95],
        [-long - 0.25, 4.7, deep + 1.3],
        0.028,
        0.022,
        6,
        wood,
    );
    hung(
        &mut m,
        [-long - 0.25, 4.62, deep + 1.3],
        0.24,
        FLAMES[0].burns,
        near,
    );
    m
}

/// A sledge's runners, turned up in front, and their struts.
fn runners(m: &mut Mesh, long: f32, deep: f32, wood: V3, iron: V3) {
    for z in [-deep + 0.05, deep - 0.05] {
        let line = |k: usize| {
            let t = k as f32 / 12.0;
            let x = -long - 0.1 + (2.0 * long + 0.9) * t;
            [x, 0.10 + 0.75 * ((t - 0.78).max(0.0) / 0.22).powi(2), z]
        };
        for k in 0..12 {
            m.tube(line(k), line(k + 1), 0.07, 0.07, 7, wood);
        }
        m.tube(line(12), [long, 0.88, z], 0.05, 0.05, 6, wood);
        for x in [-1.7f32, -0.6, 0.6, 1.6] {
            m.tube([x, 0.10, z], [x, 0.85, z * 0.9], 0.055, 0.05, 6, wood);
            m.tube([x + 0.5, 0.10, z], [x, 0.80, z * 0.9], 0.03, 0.03, 5, iron);
        }
    }
    for x in [-1.7f32, 0.6, 1.6] {
        m.tube([x, 0.45, -deep], [x, 0.45, deep], 0.04, 0.04, 6, wood);
    }
}

/// Snow lying along the roof, thickest at its ridge.
fn snow(m: &mut Mesh, long: f32, eaves: f32, deep: f32) {
    const N: usize = 10;
    const K: usize = 16;
    m.mat = MAT_MATT;
    let at = |i: usize, k: usize| {
        let (u, v) = (i as f32 / K as f32, k as f32 / N as f32);
        let x = (long + 0.16) * (2.0 * u - 1.0);
        let edge = 0.40 + 0.05 * (x * 3.1).sin() + 0.03 * (x * 7.7).cos();
        let a = PI * (0.5 + edge * (2.0 * v - 1.0));
        let thick = 0.10 * (PI * v).sin().sqrt() * (1.0 + 0.25 * (x * 4.3 + v * 5.0).sin());
        let r = 1.0 + 0.01;
        [
            x,
            eaves + (0.72 * r + thick) * a.sin(),
            -(deep + 0.16) * r * a.cos(),
        ]
    };
    for i in 0..K {
        for k in 0..N {
            let q = [at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)];
            m.quad(q[0], q[1], q[2], q[3], [0.72, 0.77, 0.84]);
        }
    }
}

// --- the old lamps ---------------------------------------------------------

const COLD: V3 = [0.10, 0.42, 0.62];

/// An old lamp as tall as a person, its foot at `p`: cold, or `lit`.
fn old_lamp(m: &mut Mesh, p: V3, lit: f32, t: f32) {
    let up = |y: f32| [p[0], p[1] + y, p[2]];
    let brass = [0.40, 0.25, 0.08];
    m.mat = MAT_GLOSS;
    m.tube(up(0.0), up(0.18), 0.52, 0.40, 10, brass);
    m.tube(up(1.42), up(1.80), 0.50, 0.08, 10, brass);
    m.torus(
        up(1.42),
        [0.0, 1.0, 0.0],
        0.50,
        0.035,
        16,
        5,
        scale(brass, 1.3),
    );
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let o = [a.cos() * 0.42, 0.0, a.sin() * 0.42];
        m.tube(add(up(0.18), o), add(up(1.42), o), 0.026, 0.026, 5, brass);
    }
    if lit > 0.01 {
        super::props::flame(m, up(0.2), 0.42 * lit, t);
    } else {
        m.mat = MAT_LAMP;
        let c = scale(COLD, 0.55 + 0.3 * (t * 1.7).sin());
        let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        m.ellipsoid_in(up(0.75), axes, [0.17, 0.24, 0.17], 6, 8, c);
    }
    m.mat = MAT_MATT;
}

/// A lamp slung beneath a moored balloon: the lamp's foot at `p`, the
/// ground `down` below it. It leans and turns a little with the wind.
pub fn moored(m: &mut Mesh, p: V3, down: f32, lit: f32, t: f32, colours: usize) {
    old_lamp(m, p, lit, t);
    let rope = [0.36, 0.28, 0.16];
    let sway = [0.9 * (t * 0.23).sin(), 0.0, 0.9 * (t * 0.31).cos()];
    let basket = add(p, add([0.0, 4.6, 0.0], sway));
    m.tube(add(p, [0.0, 1.8, 0.0]), basket, 0.03, 0.03, 4, rope);
    super::super::countryside::balloon(m, basket, 0.62, t * 0.03, colours);
    // Down to a stake, with pennants to show the wind.
    let foot = add(p, [0.0, -down, 0.0]);
    let line = |s: f32| add(lerp(p, foot, s), scale(sway, 0.8 * (PI * s).sin()));
    for k in 0..8 {
        m.tube(
            line(k as f32 / 8.0),
            line((k + 1) as f32 / 8.0),
            0.028,
            0.028,
            4,
            rope,
        );
    }
    for k in 1..8 {
        let a = line(k as f32 / 8.0);
        let c = DYES[(k + colours) % 6].cloth;
        let wave = 0.25 * (t * 4.0 + k as f32).sin();
        let tip = add(a, [0.95, -0.22 + wave, 0.35]);
        let b = add(a, [0.0, -0.45, 0.0]);
        m.tri(a, b, tip, c);
        m.tri(b, a, tip, scale(c, 0.8));
    }
    m.tube(
        add(foot, [0.0, -0.5, 0.0]),
        add(foot, [0.0, 0.7, 0.0]),
        0.09,
        0.07,
        7,
        [0.2, 0.1, 0.045],
    );
}

/// A lamp on a mooring post out in the water.
pub fn sea_lamp(m: &mut Mesh, p: V3, lit: f32, t: f32) {
    let wood = [0.16, 0.10, 0.06];
    for k in 0..5 {
        let a = k as f32 / 5.0 * TAU;
        let o = [a.cos() * 0.75, 0.0, a.sin() * 0.75];
        let top = scale(o, 0.62);
        m.tube(
            add(add(p, o), [0.0, -5.0, 0.0]),
            add(add(p, top), [0.0, 2.1, 0.0]),
            0.15,
            0.13,
            7,
            wood,
        );
    }
    m.tube(
        add(p, [0.0, 1.95, 0.0]),
        add(p, [0.0, 2.15, 0.0]),
        0.85,
        0.85,
        12,
        scale(wood, 1.3),
    );
    m.disc(
        add(p, [0.0, 2.15, 0.0]),
        0.85,
        [0.0, 1.0, 0.0],
        12,
        scale(wood, 1.5),
    );
    old_lamp(m, add(p, [0.0, 2.15, 0.0]), lit, t);
}

/// A streak of foam on the water from `a` to `b`, `wide` across.
pub fn foam(m: &mut Mesh, a: V3, b: V3, wide: f32, bright: f32) {
    let along = norm(sub(b, a));
    let side = scale([-along[2], 0.0, along[0]], wide / 2.0);
    let mid = lerp(a, b, 0.45);
    let c = scale([0.34, 0.46, 0.52], bright);
    let up = [0.0, 1.0, 0.0];
    for q in [
        [a, add(mid, side), sub(mid, side)],
        [b, sub(mid, side), add(mid, side)],
    ] {
        let flat = cross(sub(q[1], q[0]), sub(q[2], q[0]))[1];
        let q = if flat < 0.0 { [q[0], q[2], q[1]] } else { q };
        for p in q {
            m.push(p, up, c);
        }
    }
}

/// What a horse throws up that gallops over water at `speed`: drops about
/// its hooves, and foam left behind it. `at` takes metres back from it, out
/// to its right and up.
pub fn spray(m: &mut Mesh, at: impl Fn(f64, f64, f64) -> V3, speed: f64, t: f64) {
    m.mat = MAT_MATT;
    let odd = |n: i32, k: f64| ((f64::from(n) * k).sin() * 43.7).rem_euclid(1.0);
    for n in 0..110 {
        let age = (t * 0.95 + odd(n, 1.7)).fract();
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        let back = speed * age - 0.9;
        let out = side * (0.12 + (0.25 + 0.95 * odd(n, 2.9)) * (0.3 + 1.6 * age));
        let long = 0.3 + 0.6 * odd(n, 4.3);
        let left = (1.0 - age) * (age * 12.0).min(1.0);
        let turn = side * (0.12 + 0.2 * odd(n, 5.1));
        let (a, b) = (at(back, out, 0.0), at(back + long, out + turn, 0.0));
        let wide = (0.03 + 0.07 * odd(n, 3.7)) * left;
        foam(m, a, b, wide as f32, 0.35 + 0.45 * left as f32);
    }
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for n in 0..36 {
        let age = (t * 2.3 + odd(n, 2.3)).fract();
        // Up and down again, from the fore hooves and the hind ones.
        let from = if n % 3 == 0 { -0.8 } else { 0.55 };
        let up = (1.6 + 1.7 * odd(n, 3.1)) * age - 3.2 * age * age;
        if up <= 0.0 {
            continue;
        }
        let out = (odd(n, 4.7) - 0.5) * (0.4 + 2.2 * age);
        let p = at(from + (0.6 + 1.4 * odd(n, 5.9)) * age, out, up);
        let r = 0.012 + 0.016 * odd(n, 6.1) as f32;
        m.ellipsoid_in(p, axes, [r, 1.5 * r, r], 3, 4, [0.42, 0.55, 0.62]);
    }
}

/// A paper lantern hung from `p`.
fn hung(m: &mut Mesh, p: V3, r: f32, glow: V3, near: bool) {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let c = [p[0], p[1] - 1.5 * r, p[2]];
    let black = [0.03, 0.022, 0.018];
    m.mat = MAT_LAMP;
    let (rings, segs) = if near { (5, 9) } else { (4, 5) };
    m.ellipsoid_in(c, axes, [r, r * 1.15, r], rings, segs, scale(glow, 0.85));
    m.mat = MAT_MATT;
    if !near {
        return;
    }
    m.tube(p, [p[0], c[1] + r, p[2]], 0.012, 0.012, 4, black);
    for s in [-1.0f32, 1.0] {
        let y = c[1] + s * r * 1.08;
        m.tube(
            [c[0], y - 0.05 * r, c[2]],
            [c[0], y + 0.2 * r, c[2]],
            r * 0.5,
            r * 0.5,
            6,
            black,
        );
    }
}

/// What lies on the counter: each land's own trade.
fn goods(m: &mut Mesh, trade: usize, y: f32, z: f32) {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let brass = [0.46, 0.27, 0.07];
    // Bolts of dyed cloth, at one end of every counter.
    for (k, d) in [(0usize, trade + 1), (1, trade + 3), (2, trade + 5)] {
        let c = DYES[d % 7].cloth;
        let (x, up) = ([-1.75, -1.53, -1.64][k], [0.08, 0.08, 0.22][k]);
        m.mat = MAT_FABRIC;
        m.tube(
            [x, y + up, z - 0.24],
            [x, y + up, z + 0.24],
            0.08,
            0.08,
            10,
            c,
        );
        for s in [-1.0f32, 1.0] {
            m.disc(
                [x, y + up, z + 0.24 * s],
                0.08,
                [0.0, 0.0, s],
                10,
                scale(c, 0.8),
            );
        }
    }
    m.mat = MAT_MATT;
    match trade % 6 {
        // Horseshoes and a saddler's straps; the boatwright's rope and
        // blocks; the sailmaker's needles and reels; lamps; hats; and a
        // stone that has not made its mind up.
        0 => {
            for k in 0..3 {
                let c = [-0.7 + 0.45 * k as f32, y + 0.025, z];
                for i in 0..9 {
                    let a = |i: usize| 0.7 + 4.9 * i as f32 / 9.0;
                    let p = |i: usize| add(c, [a(i).sin() * 0.11, 0.0, a(i).cos() * 0.13]);
                    m.tube(p(i), p(i + 1), 0.022, 0.022, 5, [0.20, 0.20, 0.22]);
                }
            }
        }
        1 => {
            for k in 0..4 {
                m.torus(
                    [-0.6, y + 0.03 + 0.045 * k as f32, z],
                    [0.0, 1.0, 0.0],
                    0.19 - 0.012 * k as f32,
                    0.028,
                    16,
                    5,
                    [0.52, 0.40, 0.22],
                );
            }
            for x in [0.1f32, 0.4] {
                m.ellipsoid_in(
                    [x, y + 0.09, z],
                    axes,
                    [0.09, 0.09, 0.05],
                    6,
                    10,
                    [0.30, 0.15, 0.06],
                );
            }
        }
        2 => {
            for k in 0..5 {
                let x = -0.8 + 0.28 * k as f32;
                m.tube([x, y, z], [x, y + 0.17, z], 0.055, 0.055, 9, DYES[k].cloth);
                m.tube(
                    [x, y + 0.17, z],
                    [x, y + 0.20, z],
                    0.075,
                    0.075,
                    9,
                    [0.40, 0.24, 0.11],
                );
            }
        }
        3 => {
            for k in 0..3 {
                let x = -0.75 + 0.5 * k as f32;
                m.mat = MAT_GLOSS;
                m.tube([x, y, z], [x, y + 0.06, z], 0.10, 0.08, 9, brass);
                m.tube([x, y + 0.24, z], [x, y + 0.32, z], 0.09, 0.02, 9, brass);
                m.mat = MAT_LAMP;
                m.ellipsoid_in(
                    [x, y + 0.15, z],
                    axes,
                    [0.05, 0.09, 0.05],
                    6,
                    8,
                    scale(FLAMES[k * 2 % 6].burns, 0.8),
                );
                m.mat = MAT_MATT;
            }
        }
        4 => {
            for k in 0..3 {
                let x = -0.75 + 0.5 * k as f32;
                let c = [[0.56, 0.40, 0.17], [0.085, 0.15, 0.05], [0.45, 0.10, 0.12]][k];
                m.tube([x, y, z], [x, y + 0.05, z], 0.21, 0.13, 14, c);
                m.tube(
                    [x, y + 0.05, z],
                    [x, y + 0.17, z],
                    0.11,
                    0.06,
                    12,
                    scale(c, 1.1),
                );
                m.disc([x, y + 0.17, z], 0.06, [0.0, 1.0, 0.0], 12, c);
            }
        }
        _ => {
            m.mat = MAT_LAMP;
            for (x, h) in [(-0.8f32, 0.16f32), (-0.5, 0.26), (-0.2, 0.12), (0.1, 0.20)] {
                m.tube(
                    [x, y, z],
                    [x + 0.03, y + h, z],
                    0.06,
                    0.004,
                    5,
                    [0.22, 0.40, 0.70],
                );
            }
            m.mat = MAT_MATT;
        }
    }
    // Scales, for weighing coins.
    m.mat = MAT_GLOSS;
    m.tube([1.15, y, z], [1.15, y + 0.42, z], 0.02, 0.014, 6, brass);
    m.tube(
        [0.85, y + 0.40, z],
        [1.45, y + 0.36, z],
        0.011,
        0.011,
        5,
        brass,
    );
    for (x, h) in [(0.85f32, 0.40f32), (1.45, 0.36)] {
        m.tube([x, y + h, z], [x, y + h - 0.24, z], 0.004, 0.004, 3, brass);
        m.tube(
            [x, y + h - 0.27, z],
            [x, y + h - 0.24, z],
            0.03,
            0.10,
            10,
            brass,
        );
    }
    m.mat = MAT_MATT;
}
