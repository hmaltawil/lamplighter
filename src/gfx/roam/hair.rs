//! Hair worn long, and beards, over the figure's own short hair. All of it
//! is set out in the head's terms: forward, up and to its right.

use super::super::mesh::{Joints, Mesh, MAT_MATT};
use super::math::*;
use std::f32::consts::{PI, TAU};

/// How someone wears their hair.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hairdo {
    #[default]
    Short,
    Bun,
    Braids,
    /// Loose, to the shoulders.
    Loose,
    Beard,
    /// A beard to the chest.
    Long,
}

/// `worn`, in the colour `c`, on a head at `j.head`.
pub fn paint(m: &mut Mesh, j: &Joints, worn: Hairdo, c: V3) {
    m.mat = MAT_MATT;
    let h = Head(j);
    match worn {
        Hairdo::Short => {}
        Hairdo::Beard => beard(m, &h, 0.0, c),
        Hairdo::Long => beard(m, &h, 1.0, c),
        Hairdo::Bun => {
            combed(m, &h, c);
            // Coiled: a rope of it round and round.
            let round = |k: usize| {
                let (t, r) = (k as f32 / 26.0, k as f32 / 26.0 * TAU * 2.4);
                let wide = 0.034 * (1.0 - 0.75 * t);
                h.at(
                    -0.128 - 0.026 * t,
                    -0.040 + wide * r.cos(),
                    wide * 1.1 * r.sin(),
                )
            };
            for k in 0..26 {
                let c = scale(c, 0.86 + 0.24 * (k % 3) as f32 / 2.0);
                m.tube(round(k), round(k + 1), 0.0150, 0.0148, 7, c);
            }
        }
        Hairdo::Braids => {
            combed(m, &h, c);
            for side in [-1.0f32, 1.0] {
                braid(m, j, &h, side, c);
            }
        }
        Hairdo::Loose => {
            combed(m, &h, c);
            loose(m, j, &h, c);
        }
    }
}

struct Head<'a>(&'a Joints);

impl Head<'_> {
    fn at(&self, f: f32, u: f32, r: f32) -> V3 {
        let [a, b, c] = self.0.head_axes;
        add(self.0.head, add(scale(a, f), add(scale(b, u), scale(c, r))))
    }
}

/// Lighter and darker from lock to lock.
fn lock(c: V3, i: usize) -> V3 {
    let k = (i * 7 + i * i * 3) % 11;
    scale(c, 0.80 + 0.036 * k as f32)
}

/// A sheet of `n` by `rows` faces seen from the side `out` points to.
fn sheet(
    m: &mut Mesh,
    (n, rows): (usize, usize),
    at: impl Fn(usize, usize) -> V3,
    out: impl Fn(V3) -> V3,
    c: V3,
) {
    // (Each point is asked for many times over, and is slow to work out.)
    let table = |f: &dyn Fn(usize, usize) -> V3| -> Vec<V3> {
        let row = |k: usize| (0..=n).map(move |i| f(i, k));
        (0..=rows).flat_map(row).collect()
    };
    let points = table(&at);
    let at = |i: usize, k: usize| points[k * (n + 1) + i];
    let facing = |i: usize, k: usize| {
        let across = sub(at((i + 1).min(n), k), at(i.max(1) - 1, k));
        let down = sub(at(i, (k + 1).min(rows)), at(i, k.max(1) - 1));
        let v = norm(cross(across, down));
        if dot(v, out(at(i, k))) < 0.0 {
            scale(v, -1.0)
        } else {
            v
        }
    };
    let faces = table(&facing);
    let facing = |i: usize, k: usize| faces[k * (n + 1) + i];
    for i in 0..n {
        for k in 0..rows {
            let q = [(i, k), (i, k + 1), (i + 1, k + 1), (i + 1, k)];
            let p = q.map(|(i, k)| at(i, k));
            let turn = dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), facing(i, k)) < 0.0;
            let order = if turn {
                [0, 2, 1, 0, 3, 2]
            } else {
                [0, 1, 2, 0, 2, 3]
            };
            for o in order {
                let (i, k) = q[o];
                m.push(p[o], facing(i, k), lock(c, i));
            }
        }
    }
}

/// Drawn back from the temples to the nape, over the back of the head.
fn combed(m: &mut Mesh, h: &Head, c: V3) {
    let mid = h.at(-0.030, -0.004, 0.0);
    let at = |i: usize, k: usize| {
        // Each lock runs from the hairline back to where it is gathered.
        let a = i as f32 / 30.0 * TAU;
        let t = 0.10 + 0.42 * k as f32 / 8.0;
        let (s, co) = (t * PI).sin_cos();
        let ridge = 1.0 + 0.012 * (i as f32 * 2.1).sin();
        h.at(
            -0.030 - 0.102 * co * ridge,
            -0.008 + 0.102 * s * a.cos() * ridge,
            0.0865 * s * a.sin() * ridge,
        )
    };
    sheet(m, (30, 8), at, |p| sub(p, mid), c);
}

fn braid(m: &mut Mesh, j: &Joints, h: &Head, side: f32, c: V3) {
    // From behind the ear, forward over the shoulder and down.
    let ahead = norm(cross(
        sub(j.shoulders, j.hips),
        sub(j.shoulder[0], j.shoulder[1]),
    ));
    let ahead = if dot(ahead, j.body.fwd) < 0.0 {
        scale(ahead, -1.0)
    } else {
        ahead
    };
    let across = scale(j.body.right, side);
    let from = h.at(-0.052, -0.070, side * 0.062);
    let over = add(
        j.shoulders,
        add(
            scale(across, 0.098),
            add(scale(ahead, 0.075), [0.0, 0.075, 0.0]),
        ),
    );
    let end = add(
        over,
        add(
            scale(ahead, 0.085),
            add(scale(across, 0.01), [0.0, -0.22, 0.0]),
        ),
    );
    let on = |t: f32| {
        if t < 0.4 {
            lerp(from, over, t / 0.4)
        } else {
            let t = (t - 0.4) / 0.6;
            let bow = scale(ahead, 0.045 * (PI * t.min(0.5)).sin());
            add(lerp(over, end, t), bow)
        }
    };
    const N: usize = 13;
    for k in 0..N {
        let t = k as f32 / N as f32;
        let (p, q) = (on(t), on(t + 1.2 / N as f32));
        let along = norm(sub(q, p));
        let out = norm(cross(along, ahead));
        let wide = 0.024 * (1.0 - 0.35 * t);
        // Two strands crossing, the one over the other by turns.
        let by = scale(out, wide * 0.42 * if k % 2 == 0 { 1.0 } else { -1.0 });
        let axes = [
            norm(sub(out, scale(along, if k % 2 == 0 { 0.7 } else { -0.7 }))),
            along,
            cross(out, along),
        ];
        m.ellipsoid_in(
            add(lerp(p, q, 0.5), by),
            axes,
            [wide, 0.030, wide * 0.82],
            5,
            8,
            lock(c, k + 2),
        );
    }
    let tie = on(1.0);
    m.tube(
        tie,
        add(tie, [0.0, -0.014, 0.0]),
        0.016,
        0.015,
        7,
        [0.45, 0.10, 0.05],
    );
    m.tube(
        add(tie, [0.0, -0.014, 0.0]),
        add(tie, [0.0, -0.065, 0.0]),
        0.015,
        0.004,
        6,
        c,
    );
}

fn loose(m: &mut Mesh, j: &Joints, h: &Head, c: V3) {
    let back = |i: usize, k: usize| {
        let (x, v) = (i as f32 / 18.0 * 2.0 - 1.0, k as f32 / 7.0);
        let a = x * 1.75;
        let wave = 0.006 * (v * 9.0 + i as f32 * 1.3).sin() * v;
        let top = h.at(
            -0.036 - 0.086 * a.cos(),
            0.012 - 0.03 * v,
            (0.084 + wave) * a.sin(),
        );
        // It falls to the shoulders and lies on the back.
        let low = add(
            j.shoulders,
            add(
                scale(j.body.right, (0.115 + wave) * a.sin()),
                add(
                    scale(j.body.fwd, -0.045 - (0.105 + wave) * a.cos().max(-0.2)),
                    [0.0, 0.015 - 0.02 * (i % 3) as f32 / 2.0, 0.0],
                ),
            ),
        );
        let t = v * v * (3.0 - 2.0 * v);
        let mut p = lerp(top, low, t);
        p[1] = top[1] + (low[1] - top[1]) * v;
        p
    };
    let mid = h.at(0.0, -0.05, 0.0);
    let out = |p: V3| {
        let d = sub(p, mid);
        [d[0], 0.0, d[2]]
    };
    sheet(m, (18, 7), back, out, c);
    // (And its inside, darker.)
    sheet(m, (18, 7), back, |p| scale(out(p), -1.0), scale(c, 0.55));
}

/// Along the jaw from ear to ear, `long` or cut close, and a moustache.
fn beard(m: &mut Mesh, h: &Head, long: f32, c: V3) {
    let at = |i: usize, k: usize| {
        let (x, v) = (i as f32 / 22.0 * 2.0 - 1.0, k as f32 / 8.0);
        let a = x * 1.62;
        let front = 1.0 - smoothstep(0.25, 1.25, a.abs());
        let side = smoothstep(0.7, 1.5, a.abs());
        let top = -0.076 * (1.0 - side) + 0.004 * side - 0.012 * (1.0 - front) * (1.0 - side);
        let point = (1.0 - (a / 0.9).powi(2)).max(0.0);
        let low = -0.128 + 0.050 * side - (0.028 + 0.115 * long) * point.sqrt() * front;
        let ragged = 0.007 * ((i * 5 % 7) as f32 / 6.0 - 0.5) * v;
        // Full at the chin's height, and in under it.
        let full = 0.94 + 0.17 * (PI * (0.10 + 0.80 * v)).sin() * (0.5 + 0.5 * front)
            - (0.30 - 0.22 * long) * v * v;
        let ridge = 1.0 + 0.018 * (i as f32 * 2.4).sin() * v;
        h.at(
            0.010 + 0.094 * a.cos() * full * ridge,
            top + (low - top) * v + ragged,
            0.069
                * a.sin()
                * (0.98 + 0.06 * (PI * v).sin())
                * ridge
                * (1.0 - 0.45 * long * v * front),
        )
    };
    let mid = h.at(-0.01, -0.07, 0.0);
    sheet(m, (22, 8), at, |p| sub(p, mid), c);
    for side in [-1.0f32, 1.0] {
        let along = |t: f32| {
            h.at(
                0.110 - 0.030 * t * t,
                -0.0505 - 0.030 * t.powf(1.6),
                side * (0.004 + 0.040 * t),
            )
        };
        for k in 0..6 {
            let (a, b) = (k as f32 / 6.0, (k + 1) as f32 / 6.0);
            let r =
                |t: f32| 0.0085 * (0.75 + 0.6 * (PI * (0.15 + 0.6 * t)).sin()) * (1.0 - 0.6 * t);
            m.tube(along(a), along(b), r(a), r(b), 6, lock(c, k + 1));
        }
    }
}
