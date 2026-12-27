//! The people of the lands and what belongs to their quests: the clothes
//! they wear over the app's figure, what they hold, the things they have
//! lost, the lamps along the road and the First Lamp.

use super::super::mesh::{Joints, Mesh, MAT_GLOSS, MAT_LAMP, MAT_MATT, MAT_PAPER, VERTEX_STRIDE};
use super::super::{countryside, japanese, winter};
use super::math::*;
use super::{character, hair, props, sparks, Someone};
use crate::folk::{Own, HAIRS};
use crate::parts::quests::story::{Dress, Hat, Thing};
use std::f32::consts::{PI, TAU};

const UPRIGHT: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const WOOD: V3 = [0.20, 0.10, 0.045];
const BRASS: V3 = [0.46, 0.27, 0.07];
const GOLD: V3 = [1.0, 0.62, 0.20];
const IRON: V3 = [0.07, 0.07, 0.08];
const UP: V3 = [0.0, 1.0, 0.0];
const PALE: V3 = [0.45, 0.62, 0.72];

/// Something held in the right hand.
#[derive(Clone, Copy, PartialEq)]
pub enum Held {
    Nothing,
    Lantern,
    Broom,
    Crook,
    Hammer,
    Brush,
    Pail,
    /// In both hands: what is in it, by its colour.
    Basket(V3),
}

/// The figure under someone's clothes, standing at `at` (east, up, north).
pub fn figure(at: [f64; 3], joints: Joints, d: &Dress, own: &Own) -> Someone {
    let under = super::colour(d.sleeves);
    // (Those who work in an apron do it in their shirt sleeves.)
    let shirt = match d.apron {
        Some(_) => under,
        None => scale(d.coat, 0.94),
    };
    let mut wears = character::Dress::default();
    own.wear(&mut wears);
    Someone {
        at,
        joints,
        dress: character::Dress {
            tunic: d.coat,
            trim: d.trim,
            shirt,
            trousers: scale(under, 0.6),
            scarf: d.shawl.is_none().then_some(d.trim),
            gloves: None,
            ..wears
        },
        tall: d.tall,
    }
}

/// Add `from`, `size` times as large, turned by `turn` and moved to `by`.
pub(super) fn set(m: &mut Mesh, from: &Mesh, by: V3, turn: f32, size: f32) {
    let (s, c) = turn.sin_cos();
    let spin = |v: &[f32]| [v[0] * c + v[2] * s, v[1], v[2] * c - v[0] * s];
    for v in from.v.chunks_exact(VERTEX_STRIDE) {
        m.mat = v[9];
        m.push(
            add(scale(spin(&v[0..3]), size), by),
            spin(&v[3..6]),
            [v[6], v[7], v[8]],
        );
    }
    sparks::copy(m, from, |p| add(scale(spin(&p), size), by), size);
    m.mat = MAT_MATT;
}

/// `rows` rings of `n` points drawn into a skin; `lined` if its inside is
/// seen too.
fn skin(
    m: &mut Mesh,
    (n, rows): (usize, usize),
    lined: bool,
    at: impl Fn(usize, usize) -> V3,
    col: impl Fn(usize) -> V3,
) {
    // (Each point is asked for a dozen times over, and is slow to work out.)
    let table = |f: &dyn Fn(usize, usize) -> V3| -> Vec<V3> {
        let row = |k: usize| (0..n).map(move |i| f(i, k));
        (0..=rows).flat_map(row).collect()
    };
    let points = table(&at);
    let at = |i: usize, k: usize| points[k * n + i];
    let normal = |i: usize, k: usize| {
        let across = sub(at((i + 1) % n, k), at((i + n - 1) % n, k));
        let down = sub(at(i, (k + 1).min(rows)), at(i, k.max(1) - 1));
        norm(cross(across, down))
    };
    let mid = (0..n).fold([0.0; 3], |s, i| {
        add(s, scale(at(i, rows / 2), 1.0 / n as f32))
    });
    let sign = if dot(normal(0, rows / 2), sub(at(0, rows / 2), mid)) > 0.0 {
        1.0
    } else {
        -1.0
    };
    let normals = table(&normal);
    let normal = |i: usize, k: usize| normals[k * n + i];
    for i in 0..n {
        let j = (i + 1) % n;
        for k in 0..rows {
            let mut q = [(i, k), (j, k), (j, k + 1), (i, k), (j, k + 1), (i, k + 1)];
            if sign < 0.0 {
                q.reverse();
            }
            for (i, k) in q {
                m.push(at(i, k), scale(normal(i, k), sign), col(k));
            }
            if !lined {
                continue;
            }
            for &(i, k) in q.iter().rev() {
                let n = scale(normal(i, k), sign);
                m.push(
                    sub(at(i, k), scale(n, 0.006)),
                    scale(n, -1.0),
                    scale(col(k), 0.5),
                );
            }
        }
    }
}

/// Dress a figure, about its feet; `time` moves what hangs. From `afar` it
/// is made of less.
pub fn dress(m: &mut Mesh, j: &Joints, d: &Dress, own: &Own, held: Held, time: f32, afar: bool) {
    let from = m.v.len();
    let round = if afar { 12 } else { 22 };
    m.mat = MAT_MATT;
    let spine = norm(sub(j.shoulders, j.hips));
    let right = j.body.right;
    let fwd = norm(cross(spine, right));
    let fwd = if dot(fwd, j.body.fwd) < 0.0 {
        scale(fwd, -1.0)
    } else {
        fwd
    };

    // The coat's skirts, in folds, to `long` of the way to the ground.
    let drop = 0.16 + 0.70 * d.long;
    // (Cut wider for a stout one.)
    let girth = if own.face == character::STOUT {
        1.13
    } else {
        1.0
    };
    let n = round;
    const ROWS: usize = 5;
    // Someone sitting: over their thighs, and down from the knees.
    let knees = lerp(j.knee[0], j.knee[1], 0.5);
    let ankles = lerp(j.ankle[0], j.ankle[1], 0.5);
    // (And out over whichever knee is forward, as they walk.)
    let stride = (0..2)
        .map(|k| dot(sub(j.knee[k], j.hips), fwd))
        .fold(0.0, f32::max)
        .min(0.3);
    let kick = |v: f32, c: f32| {
        0.75 * stride * smoothstep(0.0, 0.45, v * (0.13 + drop)) * c.max(0.0).sqrt()
    };
    let sits = smoothstep(0.35, 0.7, dot(norm(sub(knees, j.hips)), fwd));
    let skirt = |i: usize, k: usize| -> V3 {
        let v = k as f32 / ROWS as f32;
        let a = i as f32 / n as f32 * TAU;
        let (s, c) = a.sin_cos();
        let fold = 1.0 + 0.055 * v * (a * 7.0 + 0.4 * (time * 0.9 + v).sin()).sin();
        let sway = 0.012 * v * d.long * (time * 1.1 + a).sin();
        let wide = (0.172 * girth + (0.075 + 0.08 * d.long) * v.powf(0.6)) * fold;
        let deep = (0.142 * girth + (0.07 + 0.09 * d.long) * v.powf(0.6)) * fold;
        let stands = add(
            add(j.hips, [0.0, 0.13 - (0.13 + drop) * v, 0.0]),
            add(
                scale(right, s * wide + sway),
                scale(fwd, 0.012 + c * deep + kick(v, c)),
            ),
        );
        if sits <= 0.0 || k == 0 {
            return stands;
        }
        // Along the legs, as far as it is long.
        let thigh = sub(knees, j.hips);
        let far = (drop * v) / len(thigh);
        let (at, along) = if far < 1.0 {
            (add(j.hips, scale(thigh, far)), thigh)
        } else {
            let shin = sub(ankles, knees);
            let on = (far - 1.0) * len(thigh) / len(shin);
            (add(knees, scale(shin, on)), lerp(thigh, shin, 0.85))
        };
        let out = norm(cross(right, norm(along)));
        let out = if dot(out, add(fwd, UP)) < 0.0 {
            scale(out, -1.0)
        } else {
            out
        };
        let (wide, deep) = (0.185 + 0.03 * v, 0.095);
        let lies = add(
            at,
            add(scale(right, s * wide), scale(out, 0.015 + c * deep)),
        );
        lerp(stands, lies, sits)
    };
    skin(m, (n, ROWS), true, skirt, |k| {
        if k == ROWS {
            d.trim
        } else {
            scale(d.coat, 1.05 - 0.05 * k as f32)
        }
    });
    // A belt.
    for i in 0..n {
        let p = |i: usize| {
            add(
                skirt(i % n, 0),
                scale(sub(skirt(i % n, 0), add(j.hips, [0.0, 0.13, 0.0])), 0.03),
            )
        };
        m.tube(p(i), p(i + 1), 0.02, 0.02, 5, scale(d.trim, 0.55));
    }
    if let Some(c) = d.apron {
        // Hung in front, from the chest to the shins: over the coat's own
        // surface.
        let p = |i: usize, k: usize| -> V3 {
            let x = i as f32 / 8.0 * 2.0 - 1.0;
            let v = k as f32 / 10.0 * 1.25 - 0.32;
            let half = if v < 0.0 { 0.095 } else { 0.135 + 0.05 * v };
            let (wide, deep, y) = if v < 0.0 {
                (0.174 * girth, 0.150 * girth - 0.125 * v, 0.13 - v * 0.75)
            } else {
                let g = v.powf(0.6);
                let wide = 0.172 * girth + (0.075 + 0.08 * d.long) * g;
                let deep = 0.142 * girth + (0.07 + 0.09 * d.long) * g;
                (wide * 1.05, deep * 1.05, 0.13 - (0.13 + drop) * v)
            };
            let s = (x * half / wide).clamp(-1.0, 1.0);
            let c = (1.0 - s * s).sqrt();
            let out = 0.026 + deep * c * 1.03 + kick(v, c);
            let up = if v < 0.0 {
                scale(spine, y)
            } else {
                [0.0, y, 0.0]
            };
            add(
                add(j.hips, up),
                add(scale(right, x * half), scale(fwd, out)),
            )
        };
        let sheet: [[V3; 11]; 9] = std::array::from_fn(|i| std::array::from_fn(|k| p(i, k)));
        let p = |i: usize, k: usize| sheet[i][k];
        for i in 0..8 {
            for k in 0..10 {
                let q = [
                    (i, k),
                    (i, k + 1),
                    (i + 1, k + 1),
                    (i, k),
                    (i + 1, k + 1),
                    (i + 1, k),
                ];
                let n = |i: usize, k: usize| {
                    let a = sub(p((i + 1).min(8), k), p(i.max(1) - 1, k));
                    let b = sub(p(i, (k + 1).min(10)), p(i, k.max(1) - 1));
                    let n = norm(cross(a, b));
                    if dot(n, fwd) < 0.0 {
                        scale(n, -1.0)
                    } else {
                        n
                    }
                };
                let edge = |k: usize| if k == 10 { scale(c, 0.8) } else { c };
                for (i, k) in q {
                    m.push(p(i, k), n(i, k), edge(k));
                }
                for &(i, k) in q.iter().rev() {
                    m.push(p(i, k), n(i, k), edge(k));
                }
            }
        }
    }
    // A shawl over the shoulders: close round the neck, over the points of
    // the shoulders and hanging in folds, to a point before and behind.
    const FALL: usize = 8;
    let wrap = |i: usize, k: usize| -> V3 {
        let v = k as f32 / FALL as f32;
        let (s, c) = (i as f32 / n as f32 * TAU).sin_cos();
        // Out along the shoulder, then down.
        let out = (v * 1.9).min(1.0);
        let out = (out * PI * 0.5).sin();
        let down = ((v - 0.30) / 0.70).max(0.0);
        let point = c.abs().powi(3);
        let fold = 1.0 + 0.055 * down * (s * 11.0 + 0.6 * c).sin();
        let wide = (0.068 + 0.168 * out + 0.030 * down) * fold;
        let deep = (0.080 + (0.074 + 0.022 * c.max(0.0)) * out + 0.042 * down) * fold * girth;
        let low = 0.100 - 0.075 * out * s.abs() - 0.055 * out - (0.11 + 0.17 * point) * down;
        add(
            add(j.shoulders, scale(spine, low)),
            add(scale(right, s * wide), scale(fwd, 0.006 + c * deep)),
        )
    };
    if let Some(c) = d.shawl {
        skin(m, (n, FALL), true, wrap, |k| {
            if k == FALL {
                d.trim
            } else {
                scale(c, 1.0 - 0.025 * k as f32)
            }
        });
    }

    hat(m, j, d, round);
    hair::paint(m, j, own.worn, super::colour(HAIRS[own.hair]));
    hold(m, j, held, time);
    // All of it as tall as they are.
    if d.tall != 1.0 {
        for v in m.v[from..].chunks_exact_mut(VERTEX_STRIDE) {
            for x in &mut v[0..3] {
                *x *= d.tall;
            }
        }
    }
    m.mat = MAT_MATT;
}

fn hat(m: &mut Mesh, j: &Joints, d: &Dress, round: usize) {
    let [f, u, r] = j.head_axes;
    let c = d.hat_colour;
    let tilt = match d.hat {
        Hat::Brim(_) => 0.012,
        Hat::Cone => 0.004,
        _ => 0.03,
    };
    // Rings about the head: height, radius, and how far forward.
    let turned = |m: &mut Mesh, rings: &[(f32, f32, f32, V3)]| {
        let at = |i: usize, k: usize| {
            let (up, wide, ahead, _) = rings[k];
            let (s, co) = (i as f32 / round as f32 * TAU).sin_cos();
            // (Higher at the brow than behind.)
            let up = up + tilt * co * (wide / 0.12);
            add(
                j.head,
                add(
                    scale(u, up),
                    add(scale(f, ahead + co * wide * 1.06), scale(r, s * wide)),
                ),
            )
        };
        skin(m, (round, rings.len() - 1), true, at, |k| rings[k].3);
    };
    let dark = scale(c, 0.8);
    match d.hat {
        Hat::Brim(crown) => turned(
            m,
            &[
                (0.030, 0.235, -0.016, dark),
                (0.048, 0.18, -0.016, c),
                (0.056, 0.124, -0.018, c),
                (0.058, 0.121, -0.018, scale(d.trim, 0.8)),
                (0.092, 0.118, -0.019, scale(d.trim, 0.9)),
                (0.094, 0.115, -0.019, c),
                (0.10 + crown * 0.6, 0.106, -0.022, c),
                (0.10 + crown * 0.9, 0.085, -0.024, scale(c, 1.05)),
                (0.10 + crown, 0.05, -0.024, scale(c, 1.1)),
                (0.095 + crown, 0.003, -0.024, scale(c, 1.12)),
            ],
        ),
        Hat::Cone => turned(
            m,
            &[
                (0.012, 0.265, -0.016, dark),
                (0.066, 0.195, -0.016, c),
                (0.118, 0.125, -0.018, scale(c, 1.08)),
                (0.166, 0.055, -0.018, scale(c, 1.15)),
                (0.188, 0.003, -0.018, scale(c, 1.2)),
            ],
        ),
        Hat::Cap | Hat::Bobble | Hat::Scarf => {
            let low = match d.hat {
                Hat::Scarf => 0.012,
                Hat::Bobble => 0.03,
                _ => 0.045,
            };
            let band = if d.hat == Hat::Scarf { c } else { d.trim };
            turned(
                m,
                &[
                    (low, 0.112, -0.022, scale(band, 0.85)),
                    (low + 0.012, 0.121, -0.022, band),
                    (low + 0.04, 0.122, -0.022, band),
                    (low + 0.043, 0.118, -0.022, c),
                    (0.104, 0.116, -0.024, c),
                    (0.136, 0.099, -0.026, scale(c, 1.03)),
                    (0.158, 0.068, -0.028, scale(c, 1.06)),
                    (0.168, 0.034, -0.028, scale(c, 1.1)),
                    (0.171, 0.002, -0.028, scale(c, 1.12)),
                ],
            );
            match d.hat {
                Hat::Bobble => {
                    let top = add(j.head, add(scale(u, 0.185), scale(f, -0.028)));
                    m.ellipsoid_in(top, [r, u, f], [0.036; 3], 6, 10, d.trim);
                }
                Hat::Cap => {
                    // Its peak: out of the foot of the band, as thick as
                    // leather is, longest in front.
                    const HALF: f32 = 1.15;
                    let p = |i: usize, k: usize| {
                        let a = HALF * (i as f32 / 6.0 - 1.0);
                        let (s, co) = a.sin_cos();
                        let far = 0.075 * (a / HALF * PI / 2.0).cos().max(0.0).powf(0.7);
                        // Over its top, round the edge and back beneath.
                        let (out, up) = [(0.0, 0.004), (0.55, 0.0), (1.0, -0.014)]
                            [if k < 3 { k } else { 5 - k }];
                        let under = if k < 3 { 0.0 } else { 0.007 };
                        let wide = 0.119 + far * out;
                        add(
                            j.head,
                            add(
                                scale(u, low + 0.013 + tilt * co + up - under),
                                add(scale(f, -0.022 + co * wide * 1.06), scale(r, s * wide)),
                            ),
                        )
                    };
                    for i in 0..12 {
                        for k in 0..5 {
                            let q = [p(i, k), p(i, k + 1), p(i + 1, k + 1), p(i + 1, k)];
                            // (Quads face one way: up on top, down beneath.)
                            let n = cross(sub(q[2], q[0]), sub(q[3], q[1]));
                            let out = match k {
                                0 | 1 => u,
                                2 => f,
                                _ => scale(u, -1.0),
                            };
                            if dot(n, out) > 0.0 {
                                m.quad(q[0], q[1], q[2], q[3], dark);
                            } else {
                                m.quad(q[3], q[2], q[1], q[0], dark);
                            }
                        }
                    }
                    // The post's badge: a small brass flame.
                    let at = add(j.head, add(scale(u, 0.105), scale(f, 0.095)));
                    m.mat = MAT_GLOSS;
                    m.ellipsoid_in(at, [r, u, f], [0.013, 0.021, 0.008], 5, 8, BRASS);
                    m.mat = MAT_MATT;
                }
                _ => {
                    // Tied behind, its ends hanging.
                    let knot = add(j.head, add(scale(u, 0.0), scale(f, -0.142)));
                    m.ellipsoid_in(knot, [r, u, f], [0.03, 0.024, 0.024], 5, 8, dark);
                    for side in [-1.0f32, 1.0] {
                        let end = add(
                            knot,
                            add(
                                scale(u, -0.13),
                                add(scale(r, side * 0.045), scale(f, -0.03)),
                            ),
                        );
                        m.tube(knot, end, 0.014, 0.03, 6, c);
                    }
                }
            }
        }
        Hat::Hood => {
            // Over the crown and down on to the shoulders, cut away at the
            // face: its edge runs further round the lower it comes.
            const K: usize = 9;
            let p = |i: usize, k: usize| {
                let v = k as f32 / K as f32;
                let open = 0.95 * smoothstep(0.12, 0.45, v);
                let a = open + (TAU - 2.0 * open) * i as f32 / round as f32;
                let th = 0.02 + v * 2.25;
                let (wide, up) = if th < 1.5 {
                    (0.140 * th.sin(), 0.024 + 0.146 * th.cos())
                } else {
                    (0.140 + 0.05 * (th - 1.5), 0.034 - 0.26 * (th - 1.5))
                };
                let (s, co) = a.sin_cos();
                add(
                    j.head,
                    add(
                        scale(u, up),
                        add(scale(f, -0.026 + co * wide * 1.08), scale(r, s * wide)),
                    ),
                )
            };
            // (Not joined where it opens, so not a ring as the rest are.)
            for i in 0..round {
                for k in 0..K {
                    let normal = |i: usize, k: usize| {
                        let a = sub(p((i + 1).min(round), k), p(i.max(1) - 1, k));
                        let b = sub(p(i, (k + 1).min(K)), p(i, k.max(1) - 1));
                        let n = norm(cross(a, b));
                        let out = sub(p(i, k), add(j.head, scale(u, 0.01)));
                        if dot(n, out) < 0.0 {
                            scale(n, -1.0)
                        } else {
                            n
                        }
                    };
                    let q = [
                        (i, k),
                        (i + 1, k),
                        (i + 1, k + 1),
                        (i, k),
                        (i + 1, k + 1),
                        (i, k + 1),
                    ];
                    let shade = |k: usize| scale(c, 1.05 - 0.03 * k as f32);
                    for (i, k) in q {
                        m.push(p(i, k), normal(i, k), shade(k));
                    }
                    for &(i, k) in q.iter().rev() {
                        let n = normal(i, k);
                        m.push(
                            sub(p(i, k), scale(n, 0.005)),
                            scale(n, -1.0),
                            scale(c, 0.45),
                        );
                    }
                }
            }
            for i in [0, round] {
                for k in 1..K {
                    m.tube(p(i, k), p(i, k + 1), 0.009, 0.009, 5, scale(c, 1.5));
                }
            }
        }
    }
}

fn hold(m: &mut Mesh, j: &Joints, held: Held, time: f32) {
    let g = j.grip[0];
    let stick = |m: &mut Mesh, below: f32, above: f32, r: f32| {
        let lean = scale(j.body.fwd, 0.1);
        let foot = add(g, sub([0.0, -below, 0.0], scale(lean, below * 0.6)));
        let top = add(g, add([0.0, above, 0.0], scale(lean, above * 0.6)));
        m.tube(foot, top, r, r * 0.9, 7, WOOD);
        (foot, top)
    };
    m.mat = MAT_MATT;
    match held {
        Held::Nothing => {}
        Held::Lantern => {
            let sway = [0.02 * (time * 1.2).sin(), 0.0, 0.0];
            character::lantern(m, g, sway, 0.8, &character::Dress::default());
        }
        Held::Broom => {
            // (In both hands, along the line between them.)
            let to = sub(g, j.grip[1]);
            let both = to[1] < -0.12 && len(to) < 0.6;
            let foot = if both {
                let far = (g[1] - 0.26) / -to[1];
                let foot = add(g, scale(to, far));
                m.tube(foot, sub(j.grip[1], scale(to, 0.7)), 0.014, 0.013, 7, WOOD);
                foot
            } else {
                stick(m, g[1] - 0.28, 0.55, 0.014).0
            };
            let twig = [0.33, 0.21, 0.08];
            for k in 0..12 {
                let a = k as f32 / 12.0 * TAU;
                let r = if k % 2 == 0 { 0.09 } else { 0.05 };
                let end = add(foot, [a.cos() * r, 0.03 - foot[1], a.sin() * r]);
                m.tube(
                    add(foot, [a.cos() * 0.012, 0.05, a.sin() * 0.012]),
                    end,
                    0.012,
                    0.016,
                    4,
                    twig,
                );
            }
            m.tube(
                add(foot, [0.0, 0.0, 0.0]),
                add(foot, [0.0, 0.05, 0.0]),
                0.03,
                0.022,
                7,
                scale(twig, 0.6),
            );
        }
        Held::Crook => {
            let (_, top) = stick(m, g[1] - 0.02, 0.62, 0.015);
            let r = 0.075;
            let p = |k: usize| {
                let a = PI * (k as f32 / 8.0) * 1.35;
                add(
                    top,
                    add(scale(j.body.fwd, r - r * a.cos()), [0.0, r * a.sin(), 0.0]),
                )
            };
            for k in 0..8 {
                m.tube(p(k), p(k + 1), 0.014, 0.013, 6, WOOD);
            }
        }
        Held::Hammer => {
            let (_, top) = stick(m, 0.12, 0.2, 0.014);
            m.mat = MAT_GLOSS;
            let half = scale(j.body.right, 0.065);
            m.tube(
                sub(top, half),
                add(top, half),
                0.03,
                0.03,
                8,
                [0.10, 0.10, 0.11],
            );
            for (at, n) in [(sub(top, half), -1.0), (add(top, half), 1.0)] {
                m.disc(at, 0.03, scale(j.body.right, n), 8, [0.12, 0.12, 0.13]);
            }
        }
        Held::Pail => {
            let f = j.body.fwd;
            let top = add(g, [0.0, -0.20, 0.0]);
            let low = add(top, [0.0, -0.24, 0.0]);
            m.tube(low, top, 0.105, 0.135, 12, scale(WOOD, 1.5));
            m.disc(
                add(low, [0.0, 0.012, 0.0]),
                0.104,
                [0.0, -1.0, 0.0],
                12,
                WOOD,
            );
            m.disc(
                add(top, [0.0, -0.03, 0.0]),
                0.128,
                UP,
                12,
                [0.10, 0.19, 0.24],
            );
            m.mat = MAT_GLOSS;
            for y in [0.05, 0.19] {
                let k = 0.105 + 0.03 * y / 0.24;
                let at = |y: f32| add(low, [0.0, y, 0.0]);
                m.tube(at(y - 0.010), at(y + 0.010), k + 0.003, k + 0.005, 12, IRON);
            }
            // Its handle, from side to side through the hand.
            let p = |i: usize| {
                let (s, c) = (PI * i as f32 / 8.0).sin_cos();
                add(add(top, scale(f, 0.135 * c)), [0.0, 0.20 * s, 0.0])
            };
            for i in 0..8 {
                m.tube(p(i), p(i + 1), 0.006, 0.006, 5, IRON);
            }
        }
        Held::Basket(full) => {
            let mid = scale(add(g, j.grip[1]), 0.5);
            let at = |y: f32| add(add(mid, scale(j.body.fwd, 0.04)), [0.0, y, 0.0]);
            let straw = [0.36, 0.23, 0.095];
            let rings = [
                (-0.13, 0.115),
                (-0.08, 0.145),
                (-0.02, 0.165),
                (0.04, 0.175),
            ];
            for (k, w) in rings.windows(2).enumerate() {
                let c = scale(straw, 0.8 + 0.12 * k as f32);
                m.tube(at(w[0].0), at(w[1].0), w[0].1, w[1].1, 12, c);
            }
            m.disc(at(-0.13), 0.115, [0.0, -1.0, 0.0], 12, scale(straw, 0.6));
            m.tube(at(0.035), at(0.055), 0.182, 0.182, 12, scale(straw, 1.2));
            for k in 0..9 {
                let a = k as f32 * 2.4;
                let r = 0.125 * (k as f32 / 9.0).sqrt();
                let by = add(
                    scale(j.body.fwd, r * a.cos()),
                    scale(j.body.right, r * a.sin()),
                );
                let c = scale(full, 0.8 + 0.4 * ((k * 7 % 5) as f32 / 4.0));
                m.ellipsoid_in(add(at(0.045), by), UPRIGHT, [0.05, 0.042, 0.05], 4, 7, c);
            }
        }
        Held::Brush => {
            let (_, top) = stick(m, 0.05, 0.13, 0.008);
            m.tube(
                top,
                add(top, [0.0, 0.05, 0.0]),
                0.013,
                0.002,
                6,
                [0.05, 0.26, 0.42],
            );
        }
    }
}

/// A light over someone with something to say: warm where the story goes on,
/// pale for anything else.
pub fn beckon(m: &mut Mesh, p: V3, main: bool, t: f32) {
    let at = add(p, [0.0, 0.05 * (t * 1.9).sin(), 0.0]);
    let c = if main { GOLD } else { PALE };
    m.mat = MAT_LAMP;
    let k = 1.0 + 0.12 * (t * 3.0).sin();
    let r = if main { 0.075 } else { 0.055 };
    let turn = t * 1.2;
    let side = |a: f32| [(a + turn).cos() * r, 0.0, (a + turn).sin() * r];
    for i in 0..4 {
        let (a, b) = (side(i as f32 * PI / 2.0), side((i + 1) as f32 * PI / 2.0));
        let (top, foot) = ([0.0, r * 1.9, 0.0], [0.0, -r * 1.9, 0.0]);
        let shade = scale(c, k * (0.8 + 0.2 * (i % 2) as f32));
        m.tri(add(at, a), add(at, top), add(at, b), shade);
        m.tri(add(at, b), add(at, foot), add(at, a), scale(shade, 0.75));
    }
    m.mat = MAT_MATT;
}

/// A ring of light on the ground where something is to be done, and a thread
/// of light over it to be seen from afar.
pub fn here(m: &mut Mesh, p: V3, r: f32, away: f32, t: f32) {
    m.mat = MAT_LAMP;
    let up = [0.0, 1.0, 0.0];
    let at = add(p, [0.0, 0.12, 0.0]);
    let k = 0.65 + 0.2 * (t * 2.2).sin();
    m.torus(at, up, r, 0.035, 36, 4, scale(GOLD, k));
    m.torus(
        at,
        up,
        r * (0.55 + 0.35 * (t * 0.35).fract()),
        0.018,
        32,
        4,
        scale(GOLD, 0.45 * (1.0 - (t * 0.35).fract())),
    );
    if away > 18.0 {
        let thin = (away / 900.0).clamp(0.05, 0.3);
        m.tube(
            add(p, [0.0, 5.0, 0.0]),
            add(p, [0.0, 120.0, 0.0]),
            thin,
            thin * 0.3,
            5,
            scale(GOLD, 0.45 * k),
        );
    }
    m.mat = MAT_MATT;
}

/// A small light over something looked for, larger the further off it is.
pub fn glint(m: &mut Mesh, p: V3, away: f32, t: f32) {
    m.mat = MAT_LAMP;
    let r = (0.05 + away * 0.0011).min(0.32) * (0.85 + 0.15 * (t * 2.6).sin());
    let p = add(p, [0.0, r * 3.0, 0.0]);
    m.ellipsoid_in(p, UPRIGHT, [r, r * 1.5, r], 4, 6, scale(GOLD, 0.9));
    m.mat = MAT_MATT;
}

/// A mote that turns about a thing, so that it is seen in the dark.
fn motes(m: &mut Mesh, p: V3, r: f32, seed: f32, t: f32, c: V3) {
    m.mat = MAT_LAMP;
    for k in 0..3 {
        let a = t * 1.7 + seed + k as f32 * TAU / 3.0;
        let at = add(p, [a.cos() * r, 0.12 * (a * 1.7).sin(), a.sin() * r]);
        m.ellipsoid_in(at, UPRIGHT, [0.022; 3], 3, 5, c);
    }
    m.mat = MAT_MATT;
}

fn cog(m: &mut Mesh, p: V3, turn: f32, r: f32) {
    let axis = [turn.cos(), 0.0, turn.sin()];
    let side = [-turn.sin(), 0.0, turn.cos()];
    m.mat = MAT_GLOSS;
    m.torus(p, axis, r, r * 0.17, 20, 6, BRASS);
    m.tube(
        add(p, scale(axis, -0.05)),
        add(p, scale(axis, 0.05)),
        r * 0.24,
        r * 0.24,
        8,
        BRASS,
    );
    for k in 0..10 {
        let (s, c) = (k as f32 / 10.0 * TAU).sin_cos();
        let d = add(scale(side, c), [0.0, s, 0.0]);
        m.tube(
            add(p, scale(d, r * 1.05)),
            add(p, scale(d, r * 1.36)),
            r * 0.13,
            r * 0.1,
            4,
            BRASS,
        );
        if k % 2 == 0 {
            m.tube(
                p,
                add(p, scale(d, r * 0.95)),
                r * 0.08,
                r * 0.08,
                4,
                scale(BRASS, 0.8),
            );
        }
    }
    m.mat = MAT_MATT;
}

/// Something lost, at `p`, turning where it lies.
pub fn thing(m: &mut Mesh, what: Thing, p: V3, seed: f32, t: f32) {
    let turn = t * 0.8 + seed;
    let (s, c) = turn.sin_cos();
    let (f, r) = ([s, 0.0, -c], [c, 0.0, s]);
    let bob = 0.05 * (t * 1.6 + seed).sin();
    let at =
        |x: f32, y: f32, z: f32| add(p, add(add(scale(f, x), scale(r, z)), [0.0, y + bob, 0.0]));
    let two = |m: &mut Mesh, q: [V3; 4], c: V3| {
        m.quad(q[0], q[1], q[2], q[3], c);
        m.quad(q[3], q[2], q[1], q[0], scale(c, 0.8));
    };
    let mut shine = GOLD;
    m.mat = MAT_MATT;
    match what {
        Thing::Cog => cog(m, at(0.0, 0.55, 0.0), turn, 0.24),
        Thing::Glass => {
            // A pane in its wooden case, riding the water.
            for z in [-0.42, 0.42] {
                m.tube(at(-0.42, 0.06, z), at(0.42, 0.06, z), 0.05, 0.05, 6, WOOD);
                m.tube(at(z, 0.06, -0.42), at(z, 0.06, 0.42), 0.05, 0.05, 6, WOOD);
                m.tube(at(0.0, 0.1, z), at(0.0, 0.92, z), 0.03, 0.03, 5, WOOD);
            }
            m.mat = MAT_LAMP;
            let q = [
                at(0.0, 0.14, -0.36),
                at(0.0, 0.14, 0.36),
                at(0.0, 0.86, 0.36),
                at(0.0, 0.86, -0.36),
            ];
            two(m, q, [0.13, 0.42, 0.44]);
            shine = [0.4, 0.8, 0.8];
        }
        Thing::Bell => {
            m.mat = MAT_GLOSS;
            let rings = [
                (0.78, 0.02),
                (0.76, 0.09),
                (0.62, 0.13),
                (0.46, 0.17),
                (0.36, 0.235),
            ];
            for w in rings.windows(2) {
                m.tube(
                    at(0.0, w[1].0, 0.0),
                    at(0.0, w[0].0, 0.0),
                    w[1].1,
                    w[0].1,
                    14,
                    BRASS,
                );
            }
            m.torus(at(0.0, 0.84, 0.0), f, 0.05, 0.014, 10, 5, BRASS);
            m.ellipsoid_in(
                at(0.0, 0.33, 0.03 * (t * 4.0).sin()),
                UPRIGHT,
                [0.045; 3],
                5,
                8,
                scale(BRASS, 0.6),
            );
        }
        Thing::Lens => {
            m.mat = MAT_LAMP;
            let c = [0.30, 0.62, 0.72];
            for k in 0..3 {
                let a = seed + k as f32 * 2.1;
                let tip = at(0.13 * a.cos(), 0.85 - 0.12 * k as f32, 0.13 * a.sin());
                let foot = [
                    at(-0.1, 0.32, 0.0),
                    at(0.08, 0.32, 0.1),
                    at(0.08, 0.32, -0.1),
                ];
                for i in 0..3 {
                    m.tri(
                        foot[i],
                        tip,
                        foot[(i + 1) % 3],
                        scale(c, 0.55 + 0.2 * i as f32),
                    );
                    m.tri(foot[(i + 1) % 3], tip, foot[i], scale(c, 0.4));
                }
            }
            shine = [0.55, 0.85, 0.95];
        }
        Thing::Cocoon => {
            m.mat = MAT_PAPER;
            let y = 1.15;
            m.ellipsoid_in(
                at(0.0, y, 0.0),
                UPRIGHT,
                [0.1, 0.19, 0.1],
                8,
                10,
                [0.85, 0.80, 0.66],
            );
            m.mat = MAT_MATT;
            m.tube(
                at(0.0, y + 0.18, 0.0),
                at(0.0, y + 0.5, 0.0),
                0.006,
                0.002,
                4,
                [0.7, 0.66, 0.56],
            );
            shine = [0.95, 0.75, 0.6];
        }
        Thing::Spark => {
            props::flame(m, at(0.0, 0.3, 0.0), 0.32, t + seed);
        }
        Thing::Letter | Thing::Parcel if what == Thing::Letter => {
            let tilt = 0.18 * (t * 1.1 + seed).sin();
            let q = [
                at(0.0, 0.42 - tilt, -0.21),
                at(0.0, 0.42 + tilt, 0.21),
                at(0.0, 0.70 + tilt, 0.21),
                at(0.0, 0.70 - tilt, -0.21),
            ];
            m.mat = MAT_PAPER;
            two(m, q, [0.80, 0.72, 0.55]);
            m.mat = MAT_MATT;
            m.ellipsoid_in(
                lerp(q[0], q[2], 0.5),
                [f, [0.0, 1.0, 0.0], r],
                [0.014, 0.035, 0.035],
                5,
                8,
                [0.55, 0.05, 0.03],
            );
            for (a, b) in [(3, 1), (2, 0)] {
                m.tube(
                    q[a],
                    lerp(q[a], q[b], 0.5),
                    0.005,
                    0.005,
                    3,
                    [0.45, 0.36, 0.24],
                );
            }
        }
        Thing::Parcel | Thing::Crate | Thing::Letter => {
            let (h, y) = if what == Thing::Crate {
                (0.34, 0.12)
            } else {
                (0.2, 0.5)
            };
            let c = if what == Thing::Crate {
                [0.30, 0.18, 0.08]
            } else {
                [0.46, 0.32, 0.17]
            };
            let corner = |k: usize| {
                let x = if k & 1 == 0 { -h } else { h };
                let z = if k & 2 == 0 { -h } else { h };
                at(x, y + if k & 4 == 0 { -h * 0.8 } else { h * 0.8 }, z)
            };
            for (k, q) in [
                [0, 1, 3, 2],
                [4, 6, 7, 5],
                [0, 4, 5, 1],
                [2, 3, 7, 6],
                [0, 2, 6, 4],
                [1, 5, 7, 3],
            ]
            .iter()
            .enumerate()
            {
                let q = q.map(corner);
                let mid = lerp(q[0], q[2], 0.5);
                let out = sub(mid, at(0.0, y, 0.0));
                let n = cross(sub(q[1], q[0]), sub(q[3], q[0]));
                let q = if dot(n, out) > 0.0 {
                    q
                } else {
                    [q[3], q[2], q[1], q[0]]
                };
                m.quad(q[0], q[1], q[2], q[3], scale(c, 0.85 + 0.06 * k as f32));
            }
            for (a, b) in [
                (0, 1),
                (1, 3),
                (3, 2),
                (2, 0),
                (4, 5),
                (5, 7),
                (7, 6),
                (6, 4),
                (0, 4),
                (1, 5),
                (2, 6),
                (3, 7),
            ] {
                m.tube(corner(a), corner(b), h * 0.09, h * 0.09, 4, scale(c, 0.6));
            }
        }
        Thing::Glider => {
            m.mat = MAT_PAPER;
            let paper = [0.85, 0.80, 0.68];
            let bank = 0.1 * (t * 1.3 + seed).sin();
            let nose = at(0.62, 0.0, 0.0);
            let keel = at(-0.42, -0.12, 0.0);
            for side in [-1.0f32, 1.0] {
                let wing = at(-0.42, 0.1 + bank * side, side * 0.42);
                let fold = at(-0.42, 0.06, side * 0.05);
                for tri in [[nose, wing, fold], [nose, fold, keel]] {
                    m.tri(tri[0], tri[1], tri[2], paper);
                    m.tri(tri[0], tri[2], tri[1], scale(paper, 0.85));
                }
            }
            shine = [1.0, 0.8, 0.45];
        }
        Thing::Shell => {
            m.mat = MAT_LAMP;
            let blue = [0.03, 0.20, 0.50];
            for k in 0..9 {
                let a = (k as f32 - 4.0) * 0.27;
                let b = a + 0.27;
                let foot = at(0.0, 0.12, 0.0);
                let rim = |a: f32| at(0.06, 0.12 + 0.3 * a.cos(), 0.3 * a.sin());
                let c = scale(blue, if k % 2 == 0 { 1.3 } else { 0.8 });
                m.tri(foot, rim(a), rim(b), c);
                m.tri(foot, rim(b), rim(a), c);
            }
            shine = [0.25, 0.6, 1.0];
        }
        Thing::Petal => {
            m.mat = MAT_LAMP;
            let c = [0.85, 0.36, 0.46];
            for k in 0..5 {
                let a = k as f32 / 5.0 * TAU;
                let d = |a: f32, r: f32, y: f32| at(a.cos() * r, y, a.sin() * r);
                let (l, tip, rr) = (
                    d(a - 0.42, 0.13, 0.05),
                    d(a, 0.21, 0.08),
                    d(a + 0.42, 0.13, 0.05),
                );
                let mid = d(a, 0.02, 0.0);
                for tri in [[mid, l, tip], [mid, tip, rr]] {
                    m.tri(tri[0], tri[1], tri[2], scale(c, 0.6));
                    m.tri(tri[0], tri[2], tri[1], scale(c, 0.6));
                }
            }
            shine = [1.0, 0.55, 0.65];
        }
    }
    let y = match what {
        Thing::Cocoon => 1.15,
        Thing::Glider | Thing::Petal => 0.0,
        _ => 0.6,
    };
    motes(m, at(0.0, y, 0.0), 0.42, seed, t, shine);
}

/// A lamp to be lit, as each land has them: of stone at Sakura Lake, on an
/// iron post elsewhere.
pub fn lamp(m: &mut Mesh, p: V3, land: usize, lit: f32, t: f32) {
    let flame = |m: &mut Mesh, y: f32, r: f32| {
        m.mat = MAT_LAMP;
        let k = 0.9 + 0.1 * (t * 6.0 + p[0]).sin();
        let c = lerp([0.05, 0.14, 0.19], scale([1.0, 0.5, 0.13], 1.2 * k), lit);
        m.ellipsoid_in(add(p, [0.0, y, 0.0]), UPRIGHT, [r, r * 1.35, r], 6, 9, c);
        m.mat = MAT_MATT;
    };
    if land == 4 {
        thread_local! { static STONE: Mesh = japanese::toro(); }
        STONE.with(|s| set(m, s, p, 0.0, 1.0));
        flame(m, 1.62, 0.1);
        return;
    }
    let iron = [0.035, 0.035, 0.04];
    m.mat = MAT_MATT;
    m.tube(
        add(p, [0.0, -0.6, 0.0]),
        add(p, [0.0, 0.3, 0.0]),
        0.1,
        0.075,
        8,
        iron,
    );
    m.tube(
        add(p, [0.0, 0.3, 0.0]),
        add(p, [0.0, 2.35, 0.0]),
        0.038,
        0.032,
        7,
        iron,
    );
    m.tube(
        add(p, [0.0, 2.35, 0.0]),
        add(p, [0.0, 2.42, 0.0]),
        0.05,
        0.14,
        6,
        iron,
    );
    for k in 0..6 {
        let (s, c) = (k as f32 / 6.0 * TAU).sin_cos();
        m.tube(
            add(p, [c * 0.14, 2.42, s * 0.14]),
            add(p, [c * 0.18, 2.80, s * 0.18]),
            0.01,
            0.01,
            4,
            iron,
        );
    }
    m.tube(
        add(p, [0.0, 2.80, 0.0]),
        add(p, [0.0, 2.98, 0.0]),
        0.22,
        0.04,
        6,
        iron,
    );
    m.ellipsoid_in(add(p, [0.0, 3.02, 0.0]), UPRIGHT, [0.035; 3], 4, 6, iron);
    flame(m, 2.6, 0.085);
}

/// How much greater the First Lamp is than any other beacon.
pub const FIRST: f64 = 2.3;
const STONES: usize = 6;

/// Where the stones about the First Lamp stand, when it is at `p`.
pub fn ring(p: [f64; 3]) -> [[f64; 3]; STONES] {
    std::array::from_fn(|k| {
        let a = (k as f64 + 0.5) / STONES as f64 * std::f64::consts::TAU;
        [p[0] + 11.0 * a.cos(), p[1], p[2] - 11.0 * a.sin()]
    })
}

/// The First Lamp: a beacon grown great, in a ring of standing stones, the
/// Great Lantern hung over its bowl once it is `whole`.
pub fn first_lamp(m: &mut Mesh, p: V3, whole: f32, lit: f32, t: f32) {
    let mut b = Mesh::default();
    props::beacon(&mut b, [0.0; 3], false);
    props::bowl(&mut b, [0.0; 3], 0.0, t);
    set(m, &b, p, 0.0, FIRST as f32);
    for k in 0..STONES {
        let (s, c) = ((k as f32 + 0.5) / STONES as f32 * TAU).sin_cos();
        let foot = add(p, [c * 11.0, -1.5, s * 11.0]);
        let top = add(p, [c * 10.6, 3.4 + 0.4 * (k as f32 * 2.3).sin(), s * 10.6]);
        m.mat = MAT_MATT;
        m.tube(foot, top, 0.72, 0.42, 6, [0.13, 0.12, 0.16]);
        m.disc(top, 0.42, [0.0, 1.0, 0.0], 6, [0.18, 0.17, 0.21]);
        // One light for each land.
        m.mat = MAT_LAMP;
        let glow = 0.25 + 0.75 * lit;
        m.ellipsoid_in(
            add(top, [0.0, 0.5 + 0.08 * (t * 1.3 + k as f32).sin(), 0.0]),
            UPRIGHT,
            [0.14, 0.2, 0.14],
            6,
            8,
            scale(GOLD, glow),
        );
    }
    if whole > 0.01 {
        // Its frame, glass and quiet bell, larger than anyone remembers.
        let y = 7.0;
        let at = |a: f32, r: f32, h: f32| add(p, [a.cos() * r * whole, h, a.sin() * r * whole]);
        m.mat = MAT_GLOSS;
        for k in 0..6 {
            let a = k as f32 / 6.0 * TAU;
            m.tube(
                at(a, 2.1, y - 0.2),
                at(a, 2.5, y + 5.0),
                0.09,
                0.09,
                6,
                BRASS,
            );
        }
        for (r, h) in [(2.1, y - 0.2), (2.5, y + 5.0)] {
            m.torus(
                add(p, [0.0, h, 0.0]),
                [0.0, 1.0, 0.0],
                r * whole,
                0.13,
                30,
                6,
                BRASS,
            );
        }
        let cap = [(5.0, 2.7), (5.7, 1.9), (6.6, 0.8), (7.3, 0.12)];
        for w in cap.windows(2) {
            let up = |h: f32| add(p, [0.0, y + h, 0.0]);
            m.tube(
                up(w[0].0),
                up(w[1].0),
                w[0].1 * whole,
                w[1].1 * whole,
                24,
                BRASS,
            );
        }
        m.mat = MAT_MATT;
    }
    if lit > 0.01 {
        props::flame(m, add(p, [0.0, 6.6, 0.0]), 2.1 * lit, t * 0.8);
        m.mat = MAT_LAMP;
        m.tube(
            add(p, [0.0, 15.0, 0.0]),
            add(p, [0.0, 420.0, 0.0]),
            0.5 * lit,
            0.12,
            7,
            scale(GOLD, 0.7 * lit),
        );
    }
    m.mat = MAT_MATT;
}

/// One of a land's herd, `gait` through its step.
pub fn stray(m: &mut Mesh, p: V3, land: usize, heading: f32, gait: f32) {
    thread_local! {
        static SHEEP: Mesh = countryside::sheep();
        static REINDEER: Mesh = {
            // (Its colours wait for a coat, grey-brown, by being below nought.)
            const COAT: V3 = [0.21, 0.165, 0.13];
            let mut deer = winter::reindeer_watching();
            for v in deer.v.chunks_exact_mut(VERTEX_STRIDE) {
                for (c, coat) in v[6..9].iter_mut().zip(COAT) {
                    if *c < 0.0 {
                        *c *= -coat;
                    }
                }
            }
            deer
        };
    }
    let hop = [0.0, 0.05 * (gait * TAU).sin().abs(), 0.0];
    // (The model faces +x; heading grows from north towards east.)
    let kind = if land == 5 { &REINDEER } else { &SHEEP };
    kind.with(|s| set(m, s, add(p, hop), PI / 2.0 - heading, 1.0));
}
