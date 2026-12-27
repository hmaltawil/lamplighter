//! What the dark sends: shades, moths and thieves, the great one that comes
//! last in each land, the gates of the trials, and the lantern's own light
//! when it is thrown. All in the game's colours: a cold ember blue for what
//! is unlit, amber for what burns.

use super::super::mesh::{Mesh, MAT_FABRIC, MAT_GLOSS, MAT_LAMP, MAT_MATT};
use super::math::*;
use super::props::{flame, EMBER, WISP};
use std::f32::consts::{PI, TAU};

pub(super) const COLD: V3 = [0.10, 0.42, 0.62];
const CLOTH: V3 = [0.030, 0.034, 0.075];
pub(super) const LINING: V3 = [0.012, 0.012, 0.03];
const WOOD: V3 = [0.2, 0.1, 0.045];
const BRASS: V3 = [0.46, 0.27, 0.07];
pub(super) const UPRIGHT: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub(super) fn up(p: V3, y: f32) -> V3 {
    [p[0], p[1] + y, p[2]]
}

/// Forward and right of someone facing `heading`.
pub(super) fn ways(heading: f32) -> (V3, V3) {
    let (s, c) = heading.sin_cos();
    ([s, 0.0, -c], [c, 0.0, s])
}

pub(super) fn speck(m: &mut Mesh, p: V3, r: f32, c: V3) {
    if m.mat == MAT_LAMP {
        return super::props::speck(m, p, r, c);
    }
    let v = [[r, 0.0, 0.0], [0.0, 0.0, r], [-r, 0.0, 0.0], [0.0, 0.0, -r]];
    for k in 0..4 {
        let (a, b) = (add(p, v[k]), add(p, v[(k + 1) % 4]));
        m.tri(a, up(p, r * 1.3), b, c);
        m.tri(b, up(p, -r * 1.3), a, c);
    }
}

/// How one of them is held just now.
#[derive(Clone, Copy, Default)]
pub struct Bearing {
    pub heading: f32,
    /// Reared up to strike (0 to 1).
    pub rear: f32,
    /// Shrinking from the light (0 to 1).
    pub burnt: f32,
    /// How much of it is there (0 to 1): it comes out of the ground, and
    /// goes up in sparks.
    pub there: f32,
    pub seed: f32,
    /// How much of the light it took shows through it already (0 to 1).
    pub worn: f32,
    /// Its eyes flash: it strikes now (0 to 1).
    pub glint: f32,
    /// It stands open to the light (0 to 1).
    pub caught: f32,
}

/// Cloth over rings of corners: `at(k, a)` is ring `k` of `rings` at `a` of a
/// turn, `col(k)` its colour. Smooth, as cloth is.
pub(super) fn cloth(
    m: &mut Mesh,
    rings: usize,
    round: usize,
    at: &dyn Fn(usize, f32) -> V3,
    col: &dyn Fn(usize) -> V3,
) {
    let step = 1.0 / round as f32;
    let corner = |k: usize, i: usize| {
        let a = (i % round) as f32 * step;
        let (lo, hi) = (k.saturating_sub(1), (k + 1).min(rings - 1));
        let along = sub(at(hi, a), at(lo, a));
        let turn = sub(at(k, a + step), at(k, a - step));
        (at(k, a), norm(cross(along, turn)))
    };
    m.mat = MAT_FABRIC;
    let mut last: Vec<(V3, V3)> = (0..=round).map(|i| corner(0, i)).collect();
    for k in 1..rings {
        let next: Vec<(V3, V3)> = (0..=round).map(|i| corner(k, i)).collect();
        for i in 0..round {
            for (q, l) in [
                (last[i], k - 1),
                (last[i + 1], k - 1),
                (next[i + 1], k),
                (last[i], k - 1),
                (next[i + 1], k),
                (next[i], k),
            ] {
                m.push(q.0, q.1, col(l));
            }
        }
        last = next;
    }
    m.mat = MAT_MATT;
}

/// A hanging cloak: from the torn hem at `p` to a neck `tall` over it, `wide`
/// at the hem, which trails behind the way it leans; its folds move with `t`.
#[allow(clippy::too_many_arguments)]
pub(super) fn cloak(
    m: &mut Mesh,
    p: V3,
    tall: f32,
    wide: f32,
    lean: V3,
    t: f32,
    seed: f32,
    col: V3,
) {
    const N: usize = 22;
    // Up the figure: how high, and how wide.
    const CUT: [(f32, f32); 9] = [
        (0.0, 1.0),
        (0.10, 0.86),
        (0.24, 0.70),
        (0.42, 0.56),
        (0.58, 0.50),
        (0.68, 0.53),
        (0.76, 0.46),
        (0.82, 0.30),
        (0.87, 0.20),
    ];
    let lean = [lean[0], 0.0, lean[2]];
    let trail = scale(norm(add(lean, [0.0, 1e-4, 0.0])), -0.55 * wide);
    let at = |k: usize, a: f32| -> V3 {
        let (h, w) = CUT[k];
        // Torn into tongues at the hem.
        let tongue = ((a * 11.0 + 0.13 * seed).fract() - 0.5).abs() * 2.0;
        let a = a * TAU;
        let loose = (1.0 - h).powi(2);
        let fold = 1.0 + loose * 0.20 * (a * 5.0 + seed + t * 1.3).sin();
        let r = wide * w * fold;
        let torn = match k {
            0 => 0.17 * tall * tongue * (0.7 + 0.3 * (a * 2.0 + seed).sin()),
            1 => 0.05 * tall * tongue,
            _ => 0.0,
        };
        let sway = loose * 0.14 * wide;
        [
            p[0] + r * a.cos()
                + lean[0] * h * h * tall
                + trail[0] * loose
                + sway * (t * 1.7 + seed).sin(),
            p[1] + h * tall + torn,
            p[2] + r * a.sin()
                + lean[2] * h * h * tall
                + trail[2] * loose
                + sway * (t * 1.4 + seed).cos(),
        ]
    };
    // (It fades to the night's blue at the hem.)
    let hem = add(scale(col, 0.7), [0.008, 0.040, 0.060]);
    let shade = |k: usize| lerp(hem, scale(col, 1.35), (CUT[k].0 * 2.2).min(1.0));
    cloth(m, CUT.len(), N, &at, &shade);
}

/// A sleeve that hangs open: from the shoulder, by the elbow, to the hand,
/// `r` wide there, its mouth drooping by `drape`.
pub(super) fn sleeve(m: &mut Mesh, way: [V3; 3], r: [f32; 2], drape: f32, col: V3) {
    const K: usize = 7;
    let on = |u: f32| {
        let (a, b) = (lerp(way[0], way[1], u), lerp(way[1], way[2], u));
        lerp(a, b, u)
    };
    let at = |k: usize, a: f32| -> V3 {
        let u = k as f32 / (K - 1) as f32;
        let d = norm(sub(on((u + 0.05).min(1.0)), on((u - 0.05).max(0.0))));
        let side = norm(cross(d, [0.0, 1.0, 0.01]));
        let top = cross(side, d);
        let (s, c) = (a * TAU).sin_cos();
        let w = r[0] + (r[1] - r[0]) * u;
        let q = add(on(u), add(scale(side, c * w * 0.8), scale(top, s * w)));
        up(q, -drape * u * u * (-s).max(0.0))
    };
    let shade = |k: usize| scale(col, 1.0 - 0.45 * k as f32 / K as f32);
    cloth(m, K, 12, &at, &shade);
    // The dark inside its mouth.
    let (c, end) = (on(0.97), K - 1);
    m.mat = MAT_MATT;
    for i in 0..12 {
        let (a, b) = (at(end, i as f32 / 12.0), at(end, (i + 1) as f32 / 12.0));
        m.tri(a, b, c, LINING);
        m.tri(b, a, c, LINING);
    }
}

/// A hood over `head`, `s` across, drawn out to a point that hangs back, with
/// nothing in it.
fn hood(m: &mut Mesh, head: V3, heading: f32, s: f32, t: f32, col: V3) {
    let (f, r) = ways(heading);
    const K: usize = 7;
    // From the brim back: how far forward, how high its middle, how wide.
    const CUT: [(f32, f32, f32); K] = [
        (0.92, -0.06, 0.86),
        (0.72, 0.0, 1.10),
        (0.25, 0.08, 1.24),
        (-0.35, 0.18, 1.12),
        (-0.95, 0.30, 0.74),
        (-1.55, 0.26, 0.36),
        (-2.15, -0.10, 0.04),
    ];
    let swing = 0.12 * (t * 1.6).sin();
    let at = |k: usize, a: f32| -> V3 {
        let (x, y, w) = CUT[k];
        let (sn, cs) = (a * TAU).sin_cos();
        let peak = 1.0 + 0.22 * sn.max(0.0).powi(3);
        let far = (-x).max(0.0);
        add(
            head,
            add(
                scale(f, x * s + 0.18 * s * sn * (1.0 - far).max(0.0)),
                add(
                    scale(r, s * (cs * w + swing * far)),
                    [0.0, s * (y + sn * w * 1.12 * peak), 0.0],
                ),
            ),
        )
    };
    cloth(m, K, 14, &at, &|k| {
        scale(col, if k == 0 { 2.3 } else { 1.5 })
    });
    m.ellipsoid_in(
        add(head, scale(f, s * 0.30)),
        UPRIGHT,
        [s * 0.84, s * 0.96, s * 0.84],
        7,
        10,
        LINING,
    );
}

/// Two eyes and the dark they look out of.
pub(super) fn eyes(m: &mut Mesh, head: V3, heading: f32, size: f32, wide: f32, col: V3) {
    let (f, r) = ways(heading);
    m.mat = MAT_LAMP;
    for side in [-1.0f32, 1.0] {
        let at = add(
            head,
            add(scale(f, size * 0.93), scale(r, side * size * 0.38)),
        );
        let axes = [r, [0.0, 1.0, 0.0], f];
        m.ellipsoid_in(at, axes, [size * 0.17, size * wide, size * 0.1], 4, 6, col);
    }
    m.mat = MAT_MATT;
}

/// Sparks it goes up in, or the cold motes that trail from it.
#[allow(clippy::too_many_arguments)]
pub(super) fn motes(m: &mut Mesh, p: V3, tall: f32, wide: f32, n: usize, t: f32, seed: f32, c: V3) {
    m.mat = MAT_LAMP;
    for k in 0..n {
        let kf = k as f32;
        let f = (t * (0.22 + 0.03 * (k % 4) as f32) + kf * 0.37 + seed).fract();
        let a = kf * 2.4 + seed + t * 0.5;
        let r = wide * (0.7 + 0.5 * f);
        let q = add(p, [a.cos() * r, f * tall, a.sin() * r]);
        speck(m, q, 0.05 * (1.0 - f) + 0.012, c);
    }
    m.mat = MAT_MATT;
}

/// A shade: a hooded cloak with nobody in it, a little taller than you.
/// `size` 1 is the common kind; the long walkers are 2 and thin.
pub fn shade(m: &mut Mesh, p: V3, size: f32, thin: f32, b: &Bearing, t: f32) {
    if b.there < 0.02 {
        return;
    }
    let (head, breast) = cloaked(m, p, size, thin, b, t, CLOTH);
    marks(m, breast, head, size, b, t);
}

/// The hooded cloak itself, in `cloth`: where its head and its breast are.
pub(super) fn cloaked(
    m: &mut Mesh,
    p: V3,
    size: f32,
    thin: f32,
    b: &Bearing,
    t: f32,
    cloth: V3,
) -> (V3, V3) {
    let there = b.there.clamp(0.0, 1.0);
    let tall = 2.15 * size * (0.25 + 0.75 * there) * (1.0 + 0.18 * b.rear - 0.22 * b.burnt);
    let wide = 0.62 * size * thin * (0.5 + 0.5 * there);
    let (f, r) = ways(b.heading);
    let bend = 0.16 - 0.34 * b.rear - 0.25 * b.burnt;
    let lean = scale(f, bend);
    let p = up(p, 0.12 + 0.07 * (t * 1.9 + b.seed).sin());
    let col = lerp(cloth, [0.20, 0.10, 0.06], b.burnt * 0.7);
    cloak(m, p, tall, wide, lean, t, b.seed, col);
    let head = add(up(p, tall * 0.86), scale(lean, tall * 0.8));
    let hs = 0.25 * size * (0.6 + 0.4 * thin);
    hood(m, head, b.heading, hs, t + b.seed, col);
    // Sleeves: let hang, then raised with the rest of it.
    for side in [-1.0f32, 1.0] {
        let from = add(
            up(add(p, scale(lean, tall * 0.52)), tall * 0.73),
            scale(r, side * wide * 0.30),
        );
        let sway = 0.03 * (t * 2.0 + side + b.seed).sin();
        let out = |fore: f32, wide: f32, high: f32| {
            let q = add(scale(f, tall * fore), scale(r, side * tall * wide));
            up(add(from, q), tall * (high + sway))
        };
        let elbow = out(
            0.02 + 0.06 * b.rear,
            0.15 + 0.06 * b.rear,
            -0.14 + 0.18 * b.rear,
        );
        let hand = out(
            0.20 + 0.10 * b.rear,
            0.12 + 0.16 * b.rear,
            -0.24 + 0.52 * b.rear,
        );
        let drape = tall * (0.10 + 0.14 * b.rear);
        let girth = [wide * 0.20, wide * 0.24];
        sleeve(m, [from, elbow, hand], girth, drape, scale(col, 1.4));
        for k in -1..=1 {
            let knuckle = add(hand, scale(r, 0.05 * size * k as f32));
            let reach = add(scale(f, 0.24 * size), scale(r, 0.05 * size * k as f32));
            let tip = up(add(knuckle, reach), (0.16 * b.rear - 0.09) * size);
            m.tube(knuckle, tip, 0.026 * size, 0.004, 5, LINING);
        }
    }
    let glow = scale(
        lerp(COLD, [0.75, 0.9, 1.0], b.rear * 0.8),
        0.7 + 0.8 * b.rear,
    );
    eyes(m, head, b.heading, hs, 0.13 + 0.12 * b.rear, glow);
    let breast = add(
        up(add(p, scale(lean, tall * 0.4)), tall * 0.56),
        scale(f, wide * 0.50),
    );
    motes(m, p, tall * 0.8, wide, 5, t, b.seed, scale(COLD, 0.35));
    if b.burnt > 0.05 {
        motes(
            m,
            p,
            tall * 1.2,
            wide,
            9,
            t * 2.5,
            b.seed,
            scale(WISP, b.burnt),
        );
    }
    (head, breast)
}

/// What shows of how it fares, on any of them: the star in its eye as it
/// strikes, the light in its breast, and its wits going round its head.
pub(super) fn marks(m: &mut Mesh, breast: V3, head: V3, size: f32, b: &Bearing, t: f32) {
    let (f, r) = ways(b.heading);
    let hs = 0.25 * size;
    if b.glint > 0.05 {
        // A star in its eye: now.
        star(
            m,
            add(head, scale(f, hs * 1.3)),
            r,
            0.62 * size.sqrt() * b.glint,
        );
    }
    if b.worn > 0.03 || b.caught > 0.0 {
        // The light it drank, showing through.
        m.mat = MAT_LAMP;
        let beat = 1.0 + 0.15 * (t * 8.0 + b.seed).sin();
        let k = (0.05 + 0.13 * b.worn + 0.10 * b.caught) * size * beat;
        m.ellipsoid_in(breast, UPRIGHT, [k; 3], 5, 8, lerp(EMBER, WISP, b.worn));
        m.mat = MAT_MATT;
    }
    if b.caught > 0.0 {
        for k in 0..3 {
            let a = t * 5.0 + k as f32 * TAU / 3.0;
            let q = [a.cos() * 0.42 * size, 0.0, a.sin() * 0.42 * size];
            m.mat = MAT_LAMP;
            speck(m, add(up(head, hs * 1.9), q), 0.07 * size.sqrt(), WISP);
            m.mat = MAT_MATT;
        }
    }
}

/// A moth that drinks light, as wide as two hands.
pub fn moth(m: &mut Mesh, p: V3, size: f32, b: &Bearing, t: f32) {
    let s = size * b.there.clamp(0.0, 1.0);
    if s < 0.02 {
        return;
    }
    let (f, r) = ways(b.heading);
    let beat = (t * 17.0 + b.seed * 5.0).sin();
    let wing = lerp([0.17, 0.19, 0.30], [0.55, 0.3, 0.12], b.burnt);
    m.mat = MAT_FABRIC;
    for side in [-1.0f32, 1.0] {
        let out = |x: f32, y: f32, lift: f32| {
            let a = 0.25 + 0.85 * beat * lift;
            add(
                p,
                add(
                    scale(f, x * s),
                    add(
                        scale(r, side * y * s * a.cos()),
                        [0.0, y * s * a.sin(), 0.0],
                    ),
                ),
            )
        };
        let root = out(0.06, 0.03, 1.0);
        let fore = [
            out(0.34, 0.42, 1.0),
            out(0.26, 0.60, 1.0),
            out(-0.04, 0.46, 1.0),
        ];
        let hind = [
            out(-0.08, 0.40, 0.9),
            out(-0.36, 0.30, 0.9),
            out(-0.30, 0.08, 0.9),
        ];
        for w in [fore, hind] {
            for k in 0..2 {
                let c = scale(wing, if k == 0 { 1.0 } else { 0.7 });
                // (Seen from above and from below.)
                m.tri(root, w[k], w[k + 1], c);
                m.tri(up(root, -0.01), up(w[k + 1], -0.01), up(w[k], -0.01), c);
            }
        }
        m.mat = MAT_LAMP;
        speck(m, out(0.12, 0.38, 1.0), 0.05 * s, scale(COLD, 0.8));
        m.mat = MAT_FABRIC;
    }
    let axes = [f, [0.0, 1.0, 0.0], r];
    m.ellipsoid_in(
        p,
        axes,
        [0.2 * s, 0.05 * s, 0.05 * s],
        4,
        6,
        [0.06, 0.06, 0.1],
    );
    m.mat = MAT_MATT;
}

/// A thief: low, quick, long in the ear, with a sack that glows by what is
/// in it.
pub fn thief(m: &mut Mesh, p: V3, b: &Bearing, stride: f32, loot: bool, t: f32) {
    let there = b.there.clamp(0.0, 1.0);
    if there < 0.02 {
        return;
    }
    let (f, r) = ways(b.heading);
    let hop = (stride * PI).sin().abs() * 0.22;
    let p = up(p, hop);
    let lean = scale(f, 0.42);
    let col = lerp([0.05, 0.045, 0.085], [0.2, 0.1, 0.05], b.burnt);
    cloak(m, p, 1.15 * there, 0.42 * there, lean, t, b.seed, col);
    let head = add(up(p, 1.0 * there), scale(f, 0.42));
    m.mat = MAT_FABRIC;
    m.ellipsoid_in(head, UPRIGHT, [0.2, 0.19, 0.2], 5, 8, scale(col, 1.5));
    for side in [-1.0f32, 1.0] {
        let ear = add(up(head, 0.12), scale(r, side * 0.1));
        let flick = 0.08 * (t * 3.0 + side).sin();
        m.tube(
            ear,
            add(
                ear,
                add(
                    scale(f, -0.34),
                    add(scale(r, side * 0.14), [0.0, 0.26 + flick, 0.0]),
                ),
            ),
            0.06,
            0.006,
            5,
            scale(col, 1.6),
        );
    }
    let sack = add(up(p, 0.75), scale(f, -0.22));
    m.mat = if loot { MAT_LAMP } else { MAT_FABRIC };
    let c = if loot {
        scale(EMBER, 0.22)
    } else {
        scale(col, 2.0)
    };
    m.ellipsoid_in(sack, UPRIGHT, [0.27, 0.3, 0.27], 5, 8, c);
    eyes(m, head, b.heading, 0.2, 0.2, scale(WISP, 0.7));
    if loot {
        motes(m, sack, 0.4, 0.2, 7, t * 1.6, b.seed, WISP);
    }
}

/// Which of the six great ones: what it wears.
fn crown(m: &mut Mesh, land: usize, head: V3, heading: f32, s: f32, t: f32, open: f32) {
    let (f, r) = ways(heading);
    let pt = |x: f32, y: f32, z: f32| {
        add(
            head,
            add(scale(f, x * s), add(scale(r, z * s), [0.0, y * s, 0.0])),
        )
    };
    match land {
        // Old Murk: a scarecrow's straw hat, out of the Vale's own fields.
        0 => {
            let straw = [0.34, 0.24, 0.09];
            m.tube(
                pt(0.0, 0.55, 0.0),
                pt(-0.05, 0.68, 0.0),
                2.0 * s,
                1.0 * s,
                14,
                straw,
            );
            m.disc(
                pt(0.0, 0.55, 0.0),
                2.0 * s,
                [0.0, -1.0, 0.0],
                14,
                scale(straw, 0.5),
            );
            m.tube(
                pt(-0.05, 0.66, 0.0),
                pt(-0.55, 1.75, 0.1),
                0.95 * s,
                0.12 * s,
                10,
                scale(straw, 1.1),
            );
            for k in 0..12 {
                let a = k as f32 / 12.0 * TAU + 0.2;
                let e = pt(1.9 * a.cos(), 0.56, 1.9 * a.sin());
                let o = pt(
                    2.45 * a.cos(),
                    0.42 + 0.1 * (k as f32 * 2.3).sin(),
                    2.45 * a.sin(),
                );
                m.tube(e, o, 0.05 * s, 0.01 * s, 4, straw);
            }
        }
        // The Drowned Bell.
        1 => {
            let bronze = [0.10, 0.21, 0.19];
            m.mat = MAT_GLOSS;
            let cut = [
                (-0.55, 1.75),
                (-0.35, 1.45),
                (0.4, 1.15),
                (1.1, 1.0),
                (1.5, 0.7),
                (1.7, 0.0),
            ];
            for w in cut.windows(2) {
                m.tube(
                    pt(0.0, w[0].0, 0.0),
                    pt(0.0, w[1].0, 0.0),
                    w[0].1 * s,
                    w[1].1 * s,
                    16,
                    bronze,
                );
            }
            m.torus(
                pt(0.0, -0.5, 0.0),
                [0.0, 1.0, 0.0],
                1.72 * s,
                0.09 * s,
                18,
                5,
                scale(bronze, 1.5),
            );
            m.torus(pt(0.0, 1.95, 0.0), r, 0.28 * s, 0.08 * s, 10, 5, bronze);
            m.mat = MAT_MATT;
            for k in 0..7 {
                let a = k as f32 * 0.9;
                let e = pt(1.6 * a.cos(), -0.5, 1.6 * a.sin());
                let sway = 0.2 * s * (t + k as f32).sin();
                m.tube(
                    e,
                    add(e, [sway, -1.7 * s, sway]),
                    0.06 * s,
                    0.015 * s,
                    4,
                    [0.03, 0.09, 0.05],
                );
            }
        }
        // The Lost Herder: a ram's horns, and wool about its shoulders.
        2 => {
            let horn = [0.30, 0.26, 0.20];
            for side in [-1.0f32, 1.0] {
                let mut a = pt(0.0, 0.75, 0.55 * side);
                for k in 1..=13 {
                    let u = k as f32 / 13.0;
                    let turn = 0.6 + 6.4 * u;
                    let r = 1.25 * (1.0 - 0.55 * u);
                    let b = pt(
                        -0.75 + r * turn.cos(),
                        0.35 + r * turn.sin(),
                        side * (0.8 + 1.1 * u),
                    );
                    let w = 0.34 * (1.0 - 0.8 * u);
                    let c = scale(horn, if k % 2 == 0 { 1.0 } else { 0.78 });
                    m.tube(a, b, (w + 0.03) * s, w * s, 7, c);
                    a = b;
                }
            }
            for k in 0..14 {
                let a = k as f32 / 14.0 * TAU;
                let q = pt(
                    1.75 * a.cos() - 0.1,
                    -1.45 + 0.12 * (k as f32 * 2.1).sin(),
                    1.75 * a.sin(),
                );
                m.ellipsoid_in(
                    q,
                    UPRIGHT,
                    [0.62 * s, 0.5 * s, 0.62 * s],
                    4,
                    7,
                    [0.20, 0.21, 0.24],
                );
            }
        }
        // The Wrecker, who shows false lights to ships.
        3 => {
            let felt = [0.03, 0.035, 0.05];
            m.tube(
                pt(0.0, 0.6, 0.0),
                pt(0.0, 1.15, 0.0),
                0.95 * s,
                0.75 * s,
                10,
                felt,
            );
            m.disc(pt(0.0, 1.15, 0.0), 0.75 * s, [0.0, 1.0, 0.0], 10, felt);
            for k in 0..3 {
                let a = |j: usize| (j as f32 / 3.0) * TAU;
                let p0 = pt(2.0 * a(k).cos(), 0.55, 2.0 * a(k).sin());
                let p1 = pt(2.0 * a(k + 1).cos(), 0.55, 2.0 * a(k + 1).sin());
                let hi = scale(add(p0, p1), 0.5);
                let hi = add(hi, [0.0, 0.75 * s, 0.0]);
                let c = pt(0.0, 0.62, 0.0);
                m.tri(p0, p1, hi, scale(felt, 1.6));
                m.tri(p1, p0, hi, scale(felt, 1.6));
                m.tri(c, p0, p1, felt);
                m.tri(c, p1, p0, felt);
                m.tube(p0, hi, 0.05 * s, 0.05 * s, 4, BRASS);
                m.tube(hi, p1, 0.05 * s, 0.05 * s, 4, BRASS);
            }
        }
        // The Paper Moth: folded wings that open.
        4 => {
            let paper = [0.52, 0.42, 0.40];
            m.mat = MAT_FABRIC;
            let beat = 0.5 + 0.3 * (t * 1.6).sin() + 0.4 * open;
            for side in [-1.0f32, 1.0] {
                let q = |x: f32, y: f32, z: f32| {
                    pt(x - 0.9 - 0.5 * beat, y, side * z * (0.55 + 0.6 * beat))
                };
                let ribs = [
                    q(0.0, 3.6, 3.2),
                    q(-0.2, 2.6, 5.6),
                    q(-0.4, 0.2, 6.0),
                    q(-0.4, -2.0, 4.6),
                    q(-0.3, -4.2, 3.4),
                    q(0.0, -3.6, 1.0),
                ];
                let root = q(0.7, -0.6, 0.2);
                for k in 0..5 {
                    let mid = scale(add(ribs[k], ribs[k + 1]), 0.5);
                    let mid = add(mid, scale(f, -0.35 * s));
                    let c = lerp(paper, [0.36, 0.10, 0.13], k as f32 / 5.0);
                    for (a, b, c) in [(ribs[k], mid, c), (mid, ribs[k + 1], scale(c, 0.72))] {
                        m.tri(root, a, b, c);
                        let off = scale(f, -0.03);
                        m.tri(add(root, off), add(b, off), add(a, off), c);
                    }
                    m.mat = MAT_MATT;
                    m.tube(root, ribs[k], 0.07 * s, 0.03 * s, 4, WOOD);
                    m.mat = MAT_FABRIC;
                }
                m.mat = MAT_LAMP;
                m.ellipsoid_in(
                    lerp(root, ribs[1], 0.62),
                    UPRIGHT,
                    [0.45 * s, 0.45 * s, 0.1 * s],
                    5,
                    8,
                    scale(COLD, 0.5),
                );
                m.mat = MAT_MATT;
                let feel = pt(0.5, 1.0, 0.25 * side);
                m.tube(feel, pt(1.3, 2.3, 1.0 * side), 0.05 * s, 0.01, 4, WOOD);
                m.mat = MAT_FABRIC;
            }
            m.mat = MAT_MATT;
        }
        // The Long Night: antlers of ice, and a crown of stars turning over
        // them.
        _ => {
            let ice = [0.34, 0.46, 0.56];
            m.mat = MAT_GLOSS;
            for side in [-1.0f32, 1.0] {
                let mut a = pt(-0.1, 0.8, 0.45 * side);
                for k in 0..4 {
                    let kf = k as f32;
                    let b = pt(
                        -0.25 - 0.2 * kf,
                        1.55 + 0.62 * kf,
                        side * (1.0 + 0.55 * kf - 0.12 * kf * kf),
                    );
                    let w = 0.17 - 0.035 * kf;
                    m.tube(a, b, w * s, (w - 0.035) * s, 6, ice);
                    let tine = add(b, add(scale(f, 0.65 * s), [0.0, 0.5 * s, 0.0]));
                    m.tube(b, tine, 0.09 * s, 0.005, 5, scale(ice, 1.2));
                    a = b;
                }
            }
            for k in 0..9 {
                let a = k as f32 / 9.0 * TAU;
                let e = pt(0.95 * a.cos(), 0.15, 0.95 * a.sin());
                m.tube(
                    e,
                    add(e, [0.0, -(0.5 + 0.25 * (k as f32 * 1.9).sin()) * s, 0.0]),
                    0.09 * s,
                    0.004,
                    5,
                    ice,
                );
            }
            m.mat = MAT_LAMP;
            for ring in 0..3 {
                let rf = ring as f32;
                let tilt = 0.35 * rf + 0.2 * (t * 0.4).sin();
                let axis = norm([tilt.sin(), tilt.cos(), 0.3 * rf - 0.3]);
                let rad = (1.7 + 0.55 * rf) * s;
                m.torus(
                    pt(0.0, 0.7, 0.0),
                    axis,
                    rad,
                    0.018 * s,
                    28,
                    4,
                    [0.10, 0.09, 0.28],
                );
                let u = norm(cross(axis, [0.3, 0.1, 1.0]));
                let v = cross(axis, u);
                for k in 0..7 {
                    let a = k as f32 / 7.0 * TAU + t * (0.4 - 0.25 * rf);
                    let q = add(
                        pt(0.0, 0.7, 0.0),
                        add(scale(u, a.cos() * rad), scale(v, a.sin() * rad)),
                    );
                    speck(m, q, 0.11 * s, [0.45, 0.5, 0.85]);
                }
            }
            m.mat = MAT_MATT;
        }
    }
}

/// How the great one is just now.
#[derive(Clone, Copy, Default)]
pub struct Great {
    pub bearing: Bearing,
    /// The dark wrapped round it: 1 whole, 0 torn away.
    pub shroud: f32,
    /// How much of it is left to take (0 to 1).
    pub heart: f32,
    /// On its knees.
    pub down: f32,
}

/// How tall the great ones stand (m).
pub const GREAT: f32 = 9.5;

/// The great one of a land, its hem at `p`.
pub fn great(m: &mut Mesh, land: usize, p: V3, g: &Great, t: f32) {
    let b = &g.bearing;
    let there = b.there.clamp(0.0, 1.0);
    if there < 0.01 {
        return;
    }
    let tall = GREAT * (0.12 + 0.88 * there) * (1.0 + 0.10 * b.rear - 0.30 * g.down);
    let wide = 2.7 * (0.4 + 0.6 * there);
    let (f, r) = ways(b.heading);
    let lean = scale(f, 0.10 - 0.22 * b.rear + 0.26 * g.down);
    let p = up(p, 0.4 + 0.2 * (t * 0.9).sin() * (1.0 - g.down));
    let robe = [
        [0.115, 0.088, 0.062],
        [0.036, 0.092, 0.108],
        [0.120, 0.140, 0.180],
        [0.060, 0.076, 0.125],
        [0.150, 0.062, 0.098],
        [0.052, 0.040, 0.130],
    ][land.min(5)];
    // (Paler where the light is on it, but its own colour still.)
    let robe = scale(robe, 0.62 + 0.5 * b.burnt);
    cloak(m, p, tall, wide, lean, t * 0.6, b.seed, robe);
    cloak(
        m,
        up(p, tall * 0.2),
        tall * 0.80,
        wide * 0.92,
        lean,
        t * 0.6 + 1.0,
        b.seed + 2.0,
        scale(robe, 1.35),
    );
    let head = add(up(p, tall * 0.88), scale(lean, tall * 0.8));
    let hs = tall * 0.085;
    hood(m, head, b.heading, hs, t * 0.6, robe);
    crown(m, land, head, b.heading, hs, t, b.rear);
    let angry = lerp(COLD, [0.8, 0.9, 1.0], b.rear);
    eyes(
        m,
        head,
        b.heading,
        hs,
        0.12 + 0.14 * b.rear * (1.0 - g.down),
        scale(angry, 0.8 + b.rear - 0.6 * g.down),
    );
    // Long arms.
    for side in [-1.0f32, 1.0] {
        let from = add(
            up(add(p, scale(lean, tall * 0.5)), tall * 0.70),
            scale(r, side * wide * 0.52),
        );
        let lift = -0.62 + 1.5 * b.rear + 0.08 * (t * 1.1 + side).sin() - 0.3 * g.down;
        let elbow = add(
            from,
            add(
                scale(r, side * tall * (0.13 + 0.06 * b.rear)),
                [0.0, tall * 0.2 * lift, 0.0],
            ),
        );
        let hand = add(
            elbow,
            add(
                scale(f, tall * 0.17),
                add(
                    scale(r, side * tall * 0.03),
                    [0.0, tall * (0.24 * lift + 0.05 * b.rear), 0.0],
                ),
            ),
        );
        let girth = [wide * 0.19, wide * 0.25];
        let drape = tall * (0.13 + 0.07 * b.rear);
        sleeve(m, [from, elbow, hand], girth, drape, scale(robe, 1.45));
        for k in 0..4 {
            let a = (k as f32 - 1.5) * 0.3;
            let mid = add(
                hand,
                add(scale(f, 0.55), add(scale(r, a * 0.9), [0.0, -0.05, 0.0])),
            );
            let tip = add(
                mid,
                add(scale(f, 0.45), add(scale(r, a * 0.4), [0.0, -0.4, 0.0])),
            );
            m.tube(hand, mid, 0.09, 0.06, 5, LINING);
            m.tube(mid, tip, 0.06, 0.01, 5, LINING);
        }
        if land == 3 && side > 0.0 {
            // Its false light, on a crook.
            m.tube(up(hand, -2.4), up(hand, 2.2), 0.08, 0.06, 6, WOOD);
            let hook = add(up(hand, 2.2), scale(f, 0.8));
            m.tube(up(hand, 2.2), hook, 0.06, 0.05, 6, WOOD);
            m.mat = MAT_LAMP;
            let k = 0.7 + 0.2 * (t * 5.0).sin();
            m.ellipsoid_in(
                up(hook, -0.45),
                UPRIGHT,
                [0.24, 0.32, 0.24],
                6,
                8,
                scale([0.25, 0.62, 0.30], k),
            );
            m.mat = MAT_MATT;
        }
    }
    // The light it has taken, held in its breast.
    let breast = add(
        up(add(p, scale(lean, tall * 0.4)), tall * 0.58),
        scale(f, wide * 0.46),
    );
    let open = (1.0 - g.shroud).clamp(0.0, 1.0);
    if open > 0.05 {
        let beat = 1.0 + 0.12 * (t * 6.0).sin();
        m.mat = MAT_LAMP;
        let size = (0.28 + 0.42 * g.heart) * open * beat;
        m.ellipsoid_in(breast, UPRIGHT, [size; 3], 7, 10, lerp(EMBER, WISP, 0.5));
        m.mat = MAT_MATT;
        motes(m, breast, 2.4, size, 14, t * 1.6, 0.0, EMBER);
    }
    if g.shroud > 0.05 {
        // Bands of dark that circle it, edged with cold light.
        m.mat = MAT_LAMP;
        for k in 0..3 {
            let kf = k as f32;
            let tilt = 0.3 * (t * 0.5 + kf * 2.0).sin();
            let axis = norm([tilt, 1.0, 0.25 * (t * 0.4 + kf).cos()]);
            let c = add(up(p, tall * (0.32 + 0.17 * kf)), scale(lean, tall * 0.25));
            m.torus(
                c,
                axis,
                wide * (1.08 - 0.12 * kf) * (0.6 + 0.4 * g.shroud),
                0.03,
                26,
                4,
                scale(COLD, 0.30 * g.shroud),
            );
        }
        m.mat = MAT_MATT;
    }
    motes(m, p, tall, wide * 0.9, 16, t * 0.7, 1.0, scale(COLD, 0.5));
    if b.burnt > 0.05 {
        motes(
            m,
            up(p, tall * 0.3),
            tall,
            wide,
            24,
            t * 2.2,
            3.0,
            scale(WISP, b.burnt),
        );
    }
}

/// A standing lamp of the last fight: out (0) to burning (1).
pub fn lamp(m: &mut Mesh, p: V3, lit: f32, wanted: bool, t: f32) {
    let stone = [0.30, 0.285, 0.26];
    m.mat = MAT_MATT;
    m.tube(up(p, -1.2), up(p, 0.24), 0.62, 0.56, 8, stone);
    m.disc(up(p, 0.24), 0.56, [0.0, 1.0, 0.0], 8, scale(stone, 1.15));
    m.tube(up(p, 0.24), up(p, 1.35), 0.17, 0.13, 8, scale(stone, 0.9));
    m.mat = MAT_GLOSS;
    m.tube(up(p, 1.35), up(p, 1.62), 0.16, 0.42, 10, BRASS);
    m.torus(
        up(p, 1.62),
        [0.0, 1.0, 0.0],
        0.42,
        0.03,
        12,
        5,
        scale(BRASS, 1.3),
    );
    m.mat = MAT_MATT;
    if lit > 0.02 {
        flame(m, up(p, 1.52), 0.42 * lit, t + p[0]);
    } else {
        m.mat = MAT_LAMP;
        let k = 0.55 + 0.35 * (t * 2.6 + p[0]).sin();
        m.ellipsoid_in(up(p, 1.62), UPRIGHT, [0.1; 3], 4, 6, scale(COLD, k));
        if wanted {
            m.tube(up(p, 2.4), up(p, 11.0), 0.05, 0.01, 4, scale(COLD, 0.5));
        }
        m.mat = MAT_MATT;
    }
}

/// How many pieces a wave of dark is drawn in.
pub const WAVE: usize = 40;

/// A wave of dark that runs out along the ground: `at` is the ground under
/// each corner of it, the last the first again.
pub fn wave(m: &mut Mesh, at: &[V3], strength: f32, t: f32) {
    m.mat = MAT_LAMP;
    const N: usize = WAVE;
    let c = scale(COLD, 0.9 * strength);
    for k in 0..N {
        let (a, b) = (k as f32 / N as f32 * TAU, (k + 1) as f32 / N as f32 * TAU);
        let h = |a: f32| 0.34 + 0.12 * (a * 9.0 + t * 8.0).sin();
        let (p, q) = (at[k], at[k + 1]);
        let (pt, qt) = (up(p, h(a)), up(q, h(b)));
        m.quad(p, q, qt, pt, scale(c, 0.35));
        m.quad(q, p, pt, qt, scale(c, 0.35));
        m.tube(pt, qt, 0.045, 0.045, 4, c);
    }
    m.mat = MAT_MATT;
}

/// Where hands of dark are about to come up out of the ground: `due` runs
/// from 0 to 1 as they do, then past it while they are up.
pub fn grasp(m: &mut Mesh, p: V3, r: f32, due: f32, t: f32) {
    m.mat = MAT_LAMP;
    let k = due.min(1.0);
    m.torus(
        up(p, 0.12),
        [0.0, 1.0, 0.0],
        r,
        0.05,
        30,
        4,
        scale(COLD, 0.4 + 0.8 * k),
    );
    m.torus(
        up(p, 0.12),
        [0.0, 1.0, 0.0],
        r * k,
        0.03,
        26,
        4,
        scale(COLD, 0.7),
    );
    m.mat = MAT_FABRIC;
    if due >= 1.0 {
        let out = ((due - 1.0) * 6.0).min(1.0);
        for i in 0..11 {
            let a = i as f32 * 2.4;
            let d = r * (0.25 + 0.7 * (i as f32 * 0.37).fract());
            let foot = add(p, [a.cos() * d, -0.3, a.sin() * d]);
            let h = (1.5 + 0.9 * (i as f32 * 1.7).sin().abs()) * out;
            let bend = [0.3 * (t * 6.0 + a).sin(), h, 0.3 * (t * 5.0 + a).cos()];
            m.tube(foot, add(foot, bend), 0.2, 0.02, 6, scale(CLOTH, 1.6));
        }
    }
    m.mat = MAT_MATT;
}

/// A thrown clot of dark.
pub fn bolt(m: &mut Mesh, p: V3, r: f32, t: f32) {
    m.ellipsoid_in(p, UPRIGHT, [r * 0.8; 3], 6, 9, LINING);
    // Cold tongues that lick up round it, and drip.
    m.mat = MAT_LAMP;
    for k in 0..7 {
        let kf = k as f32;
        let a = kf / 7.0 * TAU + t * 1.6;
        let out = [a.cos(), 0.0, a.sin()];
        let sway = 0.25 * r * (t * 9.0 + kf * 1.9).sin();
        let foot = up(add(p, scale(out, r * 0.72)), -0.45 * r);
        let mid = up(add(p, scale(out, r * 1.02 + sway)), 0.35 * r);
        let tip = up(
            add(p, scale(out, r * 0.45 - sway)),
            r * (1.5 + 0.45 * (t * 7.0 + kf * 2.3).sin()),
        );
        m.tube(foot, mid, 0.10 * r, 0.19 * r, 5, scale(COLD, 0.95));
        m.tube(mid, tip, 0.19 * r, 0.01, 5, scale(COLD, 0.55));
        let f = (t * 1.3 + kf * 0.37).fract();
        speck(m, up(p, -2.2 * r * f), 0.07 * (1.0 - f), COLD);
    }
    m.mat = MAT_MATT;
}

/// The lantern's light thrown along `d` from `p`, `far` metres.
pub fn beam(m: &mut Mesh, p: V3, d: V3, far: f32, wide: f32, t: f32) {
    let side = norm(cross(d, [0.0, 1.0, 0.0]));
    let top = cross(side, d);
    m.mat = MAT_LAMP;
    // Threads of light wound round each other, and the sparks that ride on
    // them, to where it falls.
    const TURNS: usize = 12;
    for k in 0..5 {
        let on = |i: usize| {
            let u = i as f32 / TURNS as f32;
            let a = k as f32 / 5.0 * TAU + t * 2.2 - u * 1.6;
            let r = wide * (0.04 + 0.5 * u);
            let q = add(scale(side, a.cos() * r), scale(top, a.sin() * r));
            add(add(p, scale(d, far * u)), q)
        };
        for i in 0..TURNS {
            let u = i as f32 / TURNS as f32;
            let c = scale(lerp(WISP, EMBER, u), 0.75 * (1.0 - 0.8 * u));
            m.tube(on(i), on(i + 1), 0.015 + 0.03 * u, 0.018 + 0.03 * u, 4, c);
        }
    }
    for k in 0..34 {
        let kf = k as f32;
        let f = (t * (1.5 + 0.1 * (k % 5) as f32) + kf * 0.137).fract();
        let a = kf * 2.4 + t * 2.0;
        let r = wide * f * (0.2 + 0.75 * (kf * 0.61).fract());
        let q = add(
            add(p, scale(d, far * f)),
            add(scale(side, a.cos() * r), scale(top, a.sin() * r)),
        );
        speck(
            m,
            q,
            0.028 + 0.055 * f * (1.0 - f) * 4.0,
            if k % 3 == 0 { WISP } else { EMBER },
        );
    }
    m.mat = MAT_MATT;
}

/// The burst when the lantern is thrown wide: `age` runs from 0 to 1.
pub fn flare(m: &mut Mesh, p: V3, reach: f32, age: f32) {
    let out = 1.0 - (1.0 - age).powi(3);
    let fade = (1.0 - age).powi(2);
    m.mat = MAT_LAMP;
    let r = reach * out;
    m.torus(
        up(p, 0.5),
        [0.0, 1.0, 0.0],
        r,
        0.05 + 0.07 * fade,
        48,
        4,
        scale(EMBER, fade),
    );
    m.torus(
        up(p, 1.1),
        [0.0, 1.0, 0.0],
        r * 0.86,
        0.035,
        40,
        4,
        scale(WISP, 0.6 * fade),
    );
    for k in 0..40 {
        let kf = k as f32;
        let a = kf * 2.4;
        let q = add(
            p,
            [
                a.cos() * r * (0.6 + 0.4 * (kf * 0.7).fract()),
                0.4 + 2.4 * (kf * 0.37).fract() * out,
                a.sin() * r * (0.6 + 0.4 * (kf * 0.7).fract()),
            ],
        );
        speck(
            m,
            q,
            0.09 * fade + 0.01,
            if k % 2 == 0 { WISP } else { EMBER },
        );
    }
    m.mat = MAT_MATT;
}

/// Sparks going up where a shade was: the light it had taken, let go.
pub fn released(m: &mut Mesh, p: V3, size: f32, age: f32) {
    m.mat = MAT_LAMP;
    let n = (18.0 * size.max(0.6)) as usize;
    for k in 0..n.min(90) {
        let kf = k as f32;
        let a = kf * 2.4 + 1.5 * age;
        let r = size * (0.3 + 1.3 * age * (0.4 + (kf * 0.61).fract()));
        let h = size * ((kf * 0.37).fract() * 1.6 + 3.2 * age * (0.5 + (kf * 0.23).fract()));
        speck(
            m,
            add(p, [a.cos() * r, h, a.sin() * r]),
            (0.075 * (1.0 - age)).max(0.004) * size.sqrt(),
            if k % 3 == 0 { EMBER } else { WISP },
        );
    }
    m.mat = MAT_MATT;
}

/// The light it gives back, on its way to the lantern at `to`.
pub fn returned(m: &mut Mesh, p: V3, to: V3, size: f32, age: f32) {
    m.mat = MAT_LAMP;
    for k in 0..7 {
        let kf = k as f32;
        let u = (age * 1.35 - 0.05 * kf).clamp(0.0, 1.0);
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let a = kf * 0.9 + 1.0;
        let from = add(p, [0.4 * size * a.cos(), 1.1 * size, 0.4 * size * a.sin()]);
        // Up and round, and then straight home.
        let arc = 4.0 * u * (1.0 - u);
        let on = |u: f32| {
            let q = lerp(from, to, u * u);
            add(q, [0.7 * arc * a.cos(), 0.9 * arc, 0.7 * arc * a.sin()])
        };
        let (head, tail) = (on(u), on((u - 0.07).max(0.0)));
        m.tube(tail, head, 0.004, 0.035, 4, scale(EMBER, 0.8));
        speck(m, head, 0.07, WISP);
    }
    m.mat = MAT_MATT;
}

/// A four-pointed star of cold light, facing along `r` and up.
fn star(m: &mut Mesh, p: V3, r: V3, size: f32) {
    m.mat = MAT_LAMP;
    let c = [0.85, 0.95, 1.0];
    let tips = [scale(r, size), [0.0, size * 1.25, 0.0]];
    let thin = [[0.0, size * 0.07, 0.0], scale(r, size * 0.07)];
    for (tip, w) in tips.into_iter().zip(thin) {
        for s in [-1.0f32, 1.0] {
            let end = add(p, scale(tip, s));
            m.tri(add(p, w), end, sub(p, w), c);
            m.tri(sub(p, w), end, add(p, w), c);
        }
    }
    m.mat = MAT_MATT;
}

/// Money (or a flame) spilt where a lantern went out.
pub fn spilt(m: &mut Mesh, p: V3, t: f32) {
    m.mat = MAT_LAMP;
    for k in 0..7 {
        let a = k as f32 * 2.4 + t * 0.6;
        let r = 0.22 + 0.13 * k as f32;
        let q = add(
            p,
            [
                a.cos() * r,
                0.35 + 0.18 * (t * 1.8 + k as f32).sin(),
                a.sin() * r,
            ],
        );
        speck(m, q, 0.085, WISP);
    }
    m.tube(up(p, 1.2), up(p, 26.0), 0.05, 0.01, 4, scale(WISP, 0.35));
    m.mat = MAT_MATT;
}

/// What a trial's gate is, by how it is gone through.
#[derive(Clone, Copy, PartialEq)]
pub enum GateKind {
    Sky,
    Road,
    Water,
    Path,
}

/// How a gate stands in its trial.
#[derive(Clone, Copy, PartialEq)]
pub enum GateIs {
    Next,
    After,
    Later,
    Done,
}

/// A gate of a trial, `r` to each side of its middle, facing `heading`.
#[allow(clippy::too_many_arguments)]
pub fn gate(
    m: &mut Mesh,
    kind: GateKind,
    p: V3,
    heading: f32,
    climb: f32,
    r: f32,
    is: GateIs,
    t: f32,
) {
    let glow = match is {
        GateIs::Next => scale(WISP, 0.9 + 0.2 * (t * 5.0).sin()),
        GateIs::After => scale(EMBER, 0.35),
        GateIs::Later => scale(COLD, 0.45),
        GateIs::Done => scale(EMBER, 0.12),
    };
    let next = is == GateIs::Next;
    let (f, side) = ways(heading);
    if kind == GateKind::Sky {
        let (cs, cc) = climb.sin_cos();
        let axis = [f[0] * cc, cs, f[2] * cc];
        m.mat = MAT_LAMP;
        m.torus(p, axis, r, if next { 0.13 } else { 0.07 }, 30, 5, glow);
        if next {
            m.torus(p, axis, r * 0.42, 0.035, 22, 4, scale(EMBER, 0.6));
        }
        m.mat = MAT_MATT;
        return;
    }
    // Two posts with a lantern on each, and bunting between.
    let wood = scale(WOOD, 1.1);
    let tall = if kind == GateKind::Water { 2.3 } else { 3.1 };
    let mut tops = [[0.0; 3]; 2];
    for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let bob = if kind == GateKind::Water {
            0.10 * (t * 1.3 + s + p[0]).sin()
        } else {
            0.0
        };
        let foot = up(add(p, scale(side, s * r)), bob);
        m.mat = MAT_MATT;
        if kind == GateKind::Water {
            m.tube(
                up(foot, -0.5),
                up(foot, 0.35),
                0.52,
                0.45,
                9,
                [0.36, 0.09, 0.05],
            );
            m.disc(up(foot, 0.35), 0.45, [0.0, 1.0, 0.0], 9, [0.5, 0.42, 0.3]);
        }
        let from = if kind == GateKind::Water { 0.3 } else { -1.5 };
        m.tube(up(foot, from), up(foot, tall), 0.07, 0.05, 6, wood);
        let lamp = up(foot, tall + 0.18);
        m.mat = MAT_GLOSS;
        m.tube(up(lamp, 0.2), up(lamp, 0.36), 0.2, 0.02, 6, BRASS);
        m.mat = MAT_LAMP;
        let big = if next { 1.7 } else { 1.0 };
        let axes = [0.17 * big, 0.22 * big, 0.17 * big];
        m.ellipsoid_in(lamp, UPRIGHT, axes, 6, 9, glow);
        if next {
            // (A post alight can be seen from far down the road.)
            m.tube(
                up(foot, 0.0),
                up(foot, tall),
                0.085,
                0.065,
                6,
                scale(EMBER, 0.55),
            );
        }
        tops[k] = up(foot, tall - 0.1);
    }
    // (High enough to go under.)
    const N: usize = 9;
    let line = |u: f32| {
        up(
            lerp(tops[0], tops[1], u),
            0.35 - 0.55 * (PI * u).sin() + 0.25,
        )
    };
    for k in 0..N {
        let (a, b) = (line(k as f32 / N as f32), line((k + 1) as f32 / N as f32));
        m.mat = MAT_MATT;
        m.tube(a, b, 0.012, 0.012, 3, wood);
        let mid = scale(add(a, b), 0.5);
        let drop = add(up(mid, -0.3), scale(f, 0.06 * (t * 4.0 + k as f32).sin()));
        let c = [[0.62, 0.24, 0.05], [0.60, 0.50, 0.33], [0.06, 0.25, 0.27]][k % 3];
        m.mat = MAT_FABRIC;
        m.tri(lerp(a, b, 0.1), drop, lerp(a, b, 0.9), c);
        m.tri(lerp(a, b, 0.9), up(drop, 0.004), lerp(a, b, 0.1), c);
    }
    if next {
        m.mat = MAT_LAMP;
        // An arrow of light overhead, pointing on.
        let c = up(p, tall + 1.6 + 0.15 * (t * 4.0).sin());
        let nose = add(c, scale(f, 0.7));
        for s in [-1.0f32, 1.0] {
            m.tube(
                nose,
                add(add(c, scale(f, -0.1)), scale(side, 0.75 * s)),
                0.07,
                0.05,
                5,
                WISP,
            );
        }
    }
    m.mat = MAT_MATT;
}

/// The post a trial starts from: a signpost with a clock-face lantern,
/// showing the medal won.
pub fn post(m: &mut Mesh, p: V3, heading: f32, medal: u8, afloat: bool, t: f32) {
    let (f, side) = ways(heading);
    let wood = scale(WOOD, 1.2);
    m.mat = MAT_MATT;
    if afloat {
        m.tube(up(p, -0.5), up(p, 0.3), 1.0, 0.9, 11, [0.36, 0.09, 0.05]);
        m.disc(up(p, 0.3), 0.9, [0.0, 1.0, 0.0], 11, [0.5, 0.42, 0.3]);
    }
    m.tube(
        up(p, if afloat { 0.2 } else { -1.2 }),
        up(p, 3.0),
        0.09,
        0.07,
        7,
        wood,
    );
    let c = up(p, 2.55);
    for (y, w, dir) in [(0.0f32, 0.9f32, 1.0f32), (-0.42, 0.7, -1.0)] {
        let a = up(c, y);
        let e = add(a, scale(side, w * dir));
        for s in [-1.0f32, 1.0] {
            let o = scale(f, 0.03 * s);
            let q = [
                add(up(a, -0.15), o),
                add(up(e, -0.15), o),
                add(up(e, 0.15), o),
                add(up(a, 0.15), o),
            ];
            if s * dir < 0.0 {
                m.quad(q[0], q[1], q[2], q[3], scale(wood, 1.5));
                m.tri(q[1], add(e, scale(side, 0.2 * dir)), q[2], scale(wood, 1.5));
            } else {
                m.quad(q[3], q[2], q[1], q[0], scale(wood, 1.5));
                m.tri(q[2], add(e, scale(side, 0.2 * dir)), q[1], scale(wood, 1.5));
            }
        }
    }
    let metal = medal_colour(medal);
    m.mat = MAT_LAMP;
    let c = up(p, 3.45 + 0.05 * (t * 2.0).sin());
    if medal == 0 {
        m.ellipsoid_in(
            c,
            UPRIGHT,
            [0.2, 0.26, 0.2],
            6,
            8,
            scale(COLD, 0.7 + 0.2 * (t * 2.2).sin()),
        );
    } else {
        m.ellipsoid_in(c, UPRIGHT, [0.2, 0.26, 0.2], 6, 8, scale(metal, 0.7));
    }
    m.torus(
        c,
        f,
        0.4,
        0.04,
        18,
        5,
        if medal == 0 { scale(COLD, 0.5) } else { metal },
    );
    m.mat = MAT_MATT;
}

/// Lights that go round a trial's post while the day's round is there to be
/// gone.
pub fn today(m: &mut Mesh, p: V3, t: f32) {
    m.mat = MAT_LAMP;
    for k in 0..6 {
        let a = t * 0.9 + k as f32 / 6.0 * TAU;
        let q = [
            0.85 * a.cos(),
            3.45 + 0.22 * (a * 2.0).sin(),
            0.85 * a.sin(),
        ];
        speck(m, add(p, q), 0.075, WISP);
        let b = a - 0.35;
        let tail = [
            0.85 * b.cos(),
            3.45 + 0.22 * (b * 2.0).sin(),
            0.85 * b.sin(),
        ];
        m.tube(add(p, tail), add(p, q), 0.004, 0.03, 4, scale(EMBER, 0.8));
    }
    m.mat = MAT_MATT;
}

/// Bronze, silver and gold (1 to 3), as light.
pub fn medal_colour(medal: u8) -> V3 {
    match medal {
        1 => [0.62, 0.24, 0.07],
        2 => [0.55, 0.62, 0.70],
        3 => [1.0, 0.62, 0.12],
        4 => [1.0, 0.36, 0.10],
        _ => COLD,
    }
}

/// You, as you went by on your best run: a light and its trail.
pub fn ghost(m: &mut Mesh, trail: &[V3], t: f32) {
    m.mat = MAT_LAMP;
    if let Some(p) = trail.first() {
        let q = up(*p, 1.2);
        m.ellipsoid_in(q, UPRIGHT, [0.2, 0.26, 0.2], 5, 8, [0.5, 0.62, 0.72]);
        for k in 0..4 {
            let a = t * 3.0 + k as f32 * TAU / 4.0;
            speck(m, add(q, [a.cos() * 0.4, 0.0, a.sin() * 0.4]), 0.05, COLD);
        }
    }
    for (k, w) in trail.windows(2).enumerate() {
        let f = 1.0 - k as f32 / trail.len() as f32;
        m.tube(
            up(w[0], 1.2),
            up(w[1], 1.2),
            0.05 * f,
            0.05 * f * 0.8,
            4,
            scale(COLD, 0.5 * f),
        );
    }
    m.mat = MAT_MATT;
}

/// Snow on the wind, streaming past `p`.
pub fn blown(m: &mut Mesh, p: V3, strength: f32, t: f32) {
    m.mat = MAT_LAMP;
    let c = scale([0.20, 0.25, 0.30], 0.35 * strength);
    for k in 0..60 {
        let kf = k as f32;
        let f = (t * (0.75 + 0.05 * (k % 7) as f32) + kf * 0.618).fract();
        let side = 15.0 * ((kf * 0.37).fract() - 0.5) * 2.0;
        let up = 0.3 + 5.0 * (kf * 0.73).fract() + 0.5 * (t * 2.0 + kf).sin();
        let along = 26.0 * (f - 0.5);
        let q = add(p, [along, up, side + 0.3 * along]);
        m.tube(q, add(q, [1.7, 0.05, 0.5]), 0.004, 0.02, 3, c);
    }
    m.mat = MAT_MATT;
}
