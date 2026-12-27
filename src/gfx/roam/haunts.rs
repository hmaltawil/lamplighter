//! The shades found in one land and no other: the Vale's scarecrow, the
//! drowned one of Stillwater, the ram of High Pass, the wrecker of the
//! Coast with its false light, Sakura Lake's paper lantern, and the cold one
//! of Midwinter. Made of the same cloth as the rest, in `gloom`.

use super::super::mesh::{Mesh, MAT_FABRIC, MAT_GLOSS, MAT_LAMP, MAT_MATT, VERTEX_STRIDE};
use super::gloom::*;
use super::math::*;
use super::props::{EMBER, WISP};
use std::f32::consts::{PI, TAU};

/// The Vale's: a coat on a cross of sticks, that is never where it was.
pub fn straw(m: &mut Mesh, p: V3, b: &Bearing, stride: f32, t: f32) {
    let there = b.there.clamp(0.0, 1.0);
    if there < 0.02 {
        return;
    }
    let (f, r) = ways(b.heading);
    // It hops on its one leg, and tips forward to strike.
    let p = up(p, (stride * 1.05).sin().abs() * 0.16 - 2.4 * (1.0 - there));
    let tip = 0.10 + 0.42 * b.rear - 0.3 * b.burnt;
    let on = |x: f32, y: f32, z: f32| {
        let fore = x + tip * y * y * 0.32;
        up(add(p, add(scale(f, fore), scale(r, z))), y)
    };
    let stick = [0.10, 0.065, 0.035];
    let coat = lerp([0.075, 0.055, 0.045], [0.26, 0.13, 0.06], b.burnt * 0.7);
    let hay = lerp([0.36, 0.26, 0.10], [0.75, 0.42, 0.12], b.burnt * 0.6);
    m.tube(on(0.0, -0.2, 0.0), on(0.0, 1.9, 0.0), 0.05, 0.04, 6, stick);
    let lift = 0.34 * b.rear + 0.03 * (t * 1.3 + b.seed).sin();
    let arm = |side: f32, u: f32| on(0.22 * b.rear * u, 1.52 + lift * u, side * (0.1 + 0.95 * u));
    let lean = scale(f, tip * 0.6);
    cloak(m, on(0.0, 0.62, 0.0), 1.15, 0.40, lean, t, b.seed, coat);
    for side in [-1.0f32, 1.0] {
        m.tube(arm(side, 0.0), arm(side, 1.0), 0.035, 0.028, 5, stick);
        let way = [arm(side, 0.02), arm(side, 0.45), arm(side, 0.86)];
        sleeve(m, way, [0.13, 0.17], 0.26, scale(coat, 1.35));
        // Straw at the cuffs, in place of hands.
        m.mat = MAT_FABRIC;
        for k in 0..7 {
            let a = k as f32 / 7.0 * TAU;
            let from = arm(side, 0.86);
            let out = add(
                scale(r, side * 0.27),
                scale(f, 0.12 * a.cos() + 0.1 * b.rear),
            );
            let end = up(add(from, out), 0.12 * a.sin() - 0.05);
            m.tube(from, end, 0.02, 0.006, 4, scale(hay, 0.8 + 0.05 * k as f32));
        }
    }
    let head = on(0.06, 1.93, 0.0);
    let sack = lerp([0.24, 0.18, 0.11], [0.6, 0.33, 0.13], b.burnt * 0.6);
    let axes = [r, [0.0, 1.0, 0.0], f];
    m.ellipsoid_in(head, axes, [0.19, 0.23, 0.19], 7, 10, sack);
    m.torus(up(head, -0.2), [0.0, 1.0, 0.0], 0.11, 0.025, 10, 4, stick);
    for k in 0..9 {
        let a = k as f32 / 9.0 * TAU;
        let d = add(scale(f, a.cos()), scale(r, a.sin()));
        let from = up(add(head, scale(d, 0.10)), -0.2);
        m.tube(
            from,
            up(add(from, scale(d, 0.15)), -0.13),
            0.016,
            0.004,
            4,
            hay,
        );
    }
    // Its hat, pulled down.
    let brim = up(head, 0.12);
    m.tube(brim, up(brim, 0.05), 0.42, 0.24, 14, scale(hay, 0.62));
    m.disc(brim, 0.42, [0.0, -1.0, 0.0], 14, scale(hay, 0.3));
    let peak = add(up(brim, 0.36), scale(f, -0.13));
    m.tube(up(brim, 0.05), peak, 0.21, 0.03, 10, scale(hay, 0.7));
    m.mat = MAT_MATT;
    // A stitched mouth, and eyes that are lit when it is about to.
    for k in -2..=2 {
        let z = 0.045 * k as f32;
        let q = up(add(head, add(scale(f, 0.178), scale(r, z))), -0.09);
        m.tube(up(q, -0.03), up(q, 0.03), 0.007, 0.007, 4, stick);
    }
    let glow = scale(
        lerp(COLD, [0.75, 0.9, 1.0], b.rear * 0.8),
        0.45 + 1.0 * b.rear,
    );
    eyes(
        m,
        up(head, 0.02),
        b.heading,
        0.195,
        0.10 + 0.10 * b.rear,
        glow,
    );
    marks(m, on(0.30, 1.25, 0.0), head, 0.95, b, t);
}

/// Stillwater's: rings on the ground while it goes along under it, and then
/// itself, with the weed still on it. `sunk` is 1 when it is under.
pub fn drowned(m: &mut Mesh, p: V3, b: &Bearing, sunk: f32, t: f32) {
    let there = b.there.clamp(0.0, 1.0);
    if there < 0.02 {
        return;
    }
    // The water it brings with it.
    m.mat = MAT_LAMP;
    for k in 0..3 {
        let u = (t * 0.55 + k as f32 / 3.0 + b.seed).fract();
        let r = there * (0.35 + 1.25 * u);
        let c = scale(COLD, 0.75 * (1.0 - u) * there);
        m.torus(up(p, 0.10), [0.0, 1.0, 0.0], r, 0.03, 22, 4, c);
    }
    m.mat = MAT_GLOSS;
    m.disc(
        up(p, 0.07),
        0.75 * there,
        [0.0, 1.0, 0.0],
        18,
        [0.01, 0.035, 0.045],
    );
    m.mat = MAT_MATT;
    // Two eyes that look up out of it.
    if sunk > 0.4 {
        let (f, r) = ways(b.heading);
        m.mat = MAT_LAMP;
        for side in [-1.0f32, 1.0] {
            let q = up(add(p, add(scale(f, 0.12), scale(r, side * 0.13))), 0.13);
            m.ellipsoid_in(
                q,
                UPRIGHT,
                [0.05, 0.03, 0.05],
                4,
                6,
                scale(COLD, 1.3 * there),
            );
        }
        m.mat = MAT_MATT;
    }
    let deep = up(p, -2.5 * sunk);
    if sunk > 0.95 {
        return;
    }
    let skin = [0.020, 0.070, 0.066];
    let (head, breast) = cloaked(m, deep, 1.05, 0.9, b, t, skin);
    // Weed over its head and shoulders.
    let (f, r) = ways(b.heading);
    for k in 0..11 {
        let a = k as f32 / 11.0 * TAU + b.seed;
        let d = add(scale(f, a.cos()), scale(r, a.sin()));
        let from = up(add(head, scale(d, 0.16)), 0.24);
        let sway = 0.07 * (t * 1.8 + a * 2.0).sin();
        let mid = up(add(head, scale(d, 0.34 + sway)), -0.10);
        let long = 0.55 + 0.35 * (a * 1.7).sin().abs();
        let end = up(add(mid, scale(d, 0.05 - sway)), -long);
        let weed = scale([0.05, 0.14, 0.06], 0.8 + 0.4 * (a * 3.1).sin().abs());
        m.tube(from, mid, 0.035, 0.03, 4, weed);
        m.tube(mid, end, 0.03, 0.006, 4, weed);
        // It drips.
        let u = (t * 0.9 + a).fract();
        speck(m, up(end, -0.9 * u), 0.022 * (1.0 - u), scale(COLD, 0.9));
    }
    marks(m, breast, head, 1.0, b, t);
}

/// High Pass's: a ram of dark wool, as high as your chest, with its head down.
pub fn ram(m: &mut Mesh, p: V3, b: &Bearing, stride: f32, t: f32) {
    let there = b.there.clamp(0.0, 1.0);
    if there < 0.02 {
        return;
    }
    let (f, r) = ways(b.heading);
    let giddy = if b.caught > 0.0 {
        (t * 5.0).sin() * 0.14
    } else {
        0.0
    };
    let p = up(p, -2.2 * (1.0 - there));
    let from = m.v.len();
    let on = |x: f32, y: f32, z: f32| up(add(p, add(scale(f, x), scale(r, z + giddy * y))), y);
    let wool = lerp([0.040, 0.045, 0.080], [0.24, 0.12, 0.07], b.burnt * 0.7);
    let bare = scale(wool, 0.5);
    // Four legs, going by its stride; one paws before it comes.
    for (k, (x, z)) in [(0.52, 0.24), (0.52, -0.24), (-0.52, 0.24), (-0.52, -0.24)]
        .into_iter()
        .enumerate()
    {
        let turn = stride * 2.0 + PI * ((k == 1 || k == 2) as u8 as f32);
        let mut swing = 0.26 * turn.sin();
        let mut lift = 0.12 * turn.cos().max(0.0);
        if k == 0 && b.rear > 0.3 {
            let paw = t * 11.0;
            swing = 0.22 * paw.sin();
            lift = 0.16 * paw.cos().max(0.0);
        }
        let hip = on(x, 0.85, z);
        let knee = on(x + swing * 0.4 + 0.05, 0.46 + lift, z);
        let foot = on(x + swing, 0.05 + lift, z);
        m.tube(hip, knee, 0.12, 0.07, 6, bare);
        m.tube(knee, foot, 0.065, 0.055, 6, bare);
        m.tube(foot, up(foot, -0.06), 0.07, 0.075, 6, [0.012, 0.012, 0.016]);
    }
    let axes = [f, [0.0, 1.0, 0.0], r];
    m.mat = MAT_FABRIC;
    m.ellipsoid_in(on(0.0, 1.05, 0.0), axes, [0.82, 0.46, 0.44], 8, 12, wool);
    // Its fleece, in locks.
    for k in 0..26 {
        let kf = k as f32;
        let u = 1.0 - 2.0 * (kf + 0.5) / 26.0;
        let a = kf * 2.4;
        let w = (1.0 - u * u).sqrt();
        let q = on(0.76 * u, 1.07 + 0.40 * w * a.cos(), 0.40 * w * a.sin());
        let s = 0.17 + 0.05 * (kf * 1.3).sin();
        let c = scale(wool, 1.15 + 0.4 * (kf * 2.1).sin().abs());
        m.ellipsoid_in(q, UPRIGHT, [s, s * 0.9, s], 3, 5, c);
    }
    // The head comes down as it gathers itself.
    let low = 0.42 * b.rear;
    let neck = on(0.68, 1.22 - 0.2 * low, 0.0);
    let head = on(1.06, 1.38 - low, 0.0);
    m.tube(neck, head, 0.27, 0.19, 8, scale(wool, 1.2));
    m.mat = MAT_MATT;
    m.ellipsoid_in(head, axes, [0.29, 0.20, 0.17], 6, 9, bare);
    let horn = lerp([0.42, 0.36, 0.26], [0.65, 0.40, 0.22], b.burnt * 0.5);
    for side in [-1.0f32, 1.0] {
        let at = |u: f32| {
            let a = 0.9 + 5.4 * u;
            let w = 0.34 * (1.0 - 0.5 * u);
            let x = -0.16 - w * a.cos() + 0.12;
            up(
                add(head, add(scale(f, x), scale(r, side * (0.13 + 0.26 * u)))),
                0.02 + w * a.sin(),
            )
        };
        for k in 0..11 {
            let u = k as f32 / 11.0;
            let thick = 0.095 * (1.0 - 0.8 * u);
            let c = scale(horn, if k % 2 == 0 { 1.0 } else { 0.72 });
            m.tube(at(u), at(u + 1.0 / 11.0), thick, thick - 0.007, 6, c);
        }
    }
    let glow = scale(
        lerp(COLD, [0.75, 0.9, 1.0], b.rear * 0.8),
        0.7 + 0.8 * b.rear,
    );
    eyes(
        m,
        up(head, 0.04),
        b.heading,
        0.21,
        0.14 + 0.1 * b.rear,
        glow,
    );
    if b.rear > 0.3 {
        // Its breath, in the cold.
        for k in 0..6 {
            let u = (t * 1.1 + k as f32 / 6.0).fract();
            let q = add(
                on(1.36 + 0.5 * u, 1.24 - low, 0.0),
                scale(r, 0.12 * (k as f32 * 2.0).sin()),
            );
            speck(m, up(q, 0.2 * u), 0.05 * (1.0 - u), [0.20, 0.24, 0.30]);
        }
    }
    marks(m, on(0.62, 1.12, 0.0), head, 1.0, b, t);
    // (All of it a third as big again as it was drawn.)
    for q in m.v[from..].chunks_exact_mut(VERTEX_STRIDE) {
        for k in 0..3 {
            q[k] = p[k] + 1.32 * (q[k] - p[k]);
        }
    }
    motes(m, p, 1.3, 0.8, 5, t, b.seed, scale(COLD, 0.35));
}

/// The Coast's: bent under a pole, with a lamp on it that looks kind from a
/// long way off.
pub fn lure(m: &mut Mesh, p: V3, b: &Bearing, t: f32) {
    let there = b.there.clamp(0.0, 1.0);
    if there < 0.02 {
        return;
    }
    let oil = [0.040, 0.038, 0.030];
    let (head, breast) = cloaked(m, p, 0.95, 0.95, b, t, oil);
    let (f, r) = ways(b.heading);
    let felt = [0.05, 0.05, 0.045];
    // A sou'wester.
    let brim = up(add(head, scale(f, -0.03)), 0.17);
    m.tube(brim, up(brim, 0.06), 0.42, 0.26, 12, felt);
    m.disc(brim, 0.42, [0.0, -1.0, 0.0], 12, scale(felt, 0.5));
    m.tube(up(brim, 0.06), up(brim, 0.22), 0.25, 0.17, 12, felt);
    m.disc(up(brim, 0.22), 0.17, [0.0, 1.0, 0.0], 12, felt);
    let hand = up(add(p, add(scale(f, 0.45), scale(r, 0.42))), 1.05 * there);
    let sway = 0.08 * (t * 1.5 + b.seed).sin();
    let foot = up(add(hand, scale(f, -0.18)), -1.05 * there);
    let high = up(add(hand, scale(f, 0.30)), 1.7 * there);
    let crook = add(high, scale(f, 0.42));
    let wood = [0.13, 0.085, 0.05];
    m.tube(foot, high, 0.035, 0.028, 5, wood);
    m.tube(high, crook, 0.028, 0.02, 5, wood);
    let lamp = up(add(crook, scale(r, sway)), -0.42);
    m.tube(crook, up(lamp, 0.2), 0.008, 0.008, 4, wood);
    // The light goes from kind to cold as it means to throw.
    let cold = b.rear.max(b.caught);
    let glow = lerp([1.0, 0.55, 0.16], [0.25, 0.8, 1.0], cold);
    let beat = 1.0 + 0.10 * (t * 7.0 + b.seed).sin() + 0.45 * b.rear;
    m.mat = MAT_LAMP;
    m.ellipsoid_in(
        lamp,
        UPRIGHT,
        [0.105 * beat, 0.15 * beat, 0.105 * beat],
        6,
        8,
        glow,
    );
    m.mat = MAT_MATT;
    let iron = [0.03, 0.03, 0.035];
    for y in [-0.18f32, 0.18] {
        m.tube(up(lamp, y - 0.02), up(lamp, y + 0.02), 0.13, 0.13, 8, iron);
    }
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU + 0.4;
        let q = add(lamp, [0.125 * a.cos(), -0.18, 0.125 * a.sin()]);
        m.tube(q, up(q, 0.36), 0.011, 0.011, 4, iron);
    }
    m.tube(up(lamp, 0.2), up(lamp, 0.31), 0.13, 0.02, 8, iron);
    // What gathers there: the dark it throws.
    m.mat = MAT_LAMP;
    for k in 0..9 {
        let kf = k as f32;
        let u = 1.0 - (t * 0.9 + kf * 0.37).fract();
        let a = kf * 2.4 + t * 1.5;
        let d = [
            a.cos() * 0.9 * u,
            0.5 * u * (kf * 1.9).sin(),
            a.sin() * 0.9 * u,
        ];
        speck(
            m,
            add(lamp, d),
            0.02 + 0.035 * (1.0 - u) * (0.4 + b.rear),
            scale(glow, 0.8),
        );
    }
    m.mat = MAT_MATT;
    marks(m, breast, head, 1.0, b, t);
}

/// Sakura Lake's: a lantern let go on the water once, and never lit.
pub fn paper(m: &mut Mesh, p: V3, b: &Bearing, t: f32) {
    let there = b.there.clamp(0.0, 1.0);
    if there < 0.02 {
        return;
    }
    let (f, r) = ways(b.heading);
    let shake = 0.05 * b.rear * (t * 40.0).sin();
    let p = add(p, scale(r, shake));
    let s = there * (0.52 + 0.24 * b.rear) * (1.0 + 0.03 * (t * 3.0 + b.seed).sin());
    let skin = lerp(
        [0.46, 0.42, 0.40],
        [0.95, 0.55, 0.25],
        (b.burnt * 0.8).max(b.worn * 0.6),
    );
    let red = [0.30, 0.035, 0.05];
    // Ribs and paper, pinched between them.
    const K: usize = 13;
    let cut = |k: usize| {
        let u = k as f32 / (K - 1) as f32;
        let round = (1.0 - (2.0 * u - 1.0).powi(4) * 0.62).max(0.0);
        let pinch = if k.is_multiple_of(2) { 1.0 } else { 0.94 };
        (1.25 * s * (2.0 * u - 1.0), s * round * pinch)
    };
    let tilt = 0.10 * (t * 1.1 + b.seed).sin();
    let on = |k: usize, a: f32| {
        let (y, w) = cut(k);
        let (sn, cs) = (a * TAU).sin_cos();
        let q = add(scale(f, cs * w), scale(r, sn * w + tilt * y));
        up(add(p, q), y)
    };
    let shade = |k: usize| {
        let edge = k < 2 || k + 2 >= K;
        scale(
            if edge { red } else { skin },
            if k.is_multiple_of(2) { 0.72 } else { 1.0 },
        )
    };
    cloth(m, K, 18, &on, &shade);
    let wood = [0.05, 0.025, 0.02];
    for k in [0, K - 1] {
        let (y, w) = cut(k);
        let c = up(add(p, scale(r, tilt * y)), y);
        m.torus(c, [0.0, 1.0, 0.0], w, 0.03, 16, 4, wood);
        m.disc(
            c,
            w,
            [0.0, if k == 0 { -1.0 } else { 1.0 }, 0.0],
            14,
            LINING,
        );
    }
    // One eye, and a long tongue out of a tear in it.
    let face = |x: f32, y: f32, off: f32| {
        let a = x / TAU;
        let w = s * (1.0 - (y / 1.25f32).powi(4) * 0.62) + off;
        let (sn, cs) = (a * TAU).sin_cos();
        up(add(p, add(scale(f, cs * w), scale(r, sn * w))), y * s)
    };
    let round = |m: &mut Mesh, c: [f32; 2], w: [f32; 2], off: f32, col: V3| {
        const N: usize = 14;
        // (In two rings, to go round with the paper.)
        let at = |k: usize, u: f32| {
            let a = k as f32 / N as f32 * TAU;
            face(c[0] + u * w[0] * a.cos(), c[1] + u * w[1] * a.sin(), off)
        };
        let mid = face(c[0], c[1], off);
        for k in 0..N {
            let (a, d) = (at(k, 0.55), at(k + 1, 0.55));
            m.tri(mid, a, d, col);
            m.tri(mid, d, a, col);
            m.quad(a, at(k, 1.0), at(k + 1, 1.0), d, col);
            m.quad(d, at(k + 1, 1.0), at(k, 1.0), a, col);
        }
    };
    let glow = scale(lerp(COLD, [0.8, 0.95, 1.0], b.rear), 0.8 + 0.8 * b.rear);
    let look = 0.10 * (t * 0.9 + b.seed).sin() * (1.0 - b.rear);
    let wide = 0.24 + 0.10 * b.rear;
    round(m, [0.0, 0.36], [0.50, wide + 0.07], 0.012, LINING);
    m.mat = MAT_LAMP;
    round(m, [0.0, 0.36], [0.40, wide], 0.024, glow);
    m.mat = MAT_MATT;
    round(m, [look, 0.36], [0.13, 0.15], 0.036, LINING);
    let gape = 0.09 + 0.20 * b.rear;
    round(m, [0.0, -0.30], [0.66, gape + 0.05], 0.014, LINING);
    m.mat = MAT_FABRIC;
    let lick = |u: f32, z: f32| {
        let out = 0.62 * s * (u * PI * 0.55).sin();
        let sway = 0.16 * u * (t * 2.2 + u * 2.0 + b.seed).sin();
        let q = add(
            face(0.0, -0.30, 0.0),
            add(scale(f, out), scale(r, z * s + sway)),
        );
        up(q, -(1.05 + 0.25 * b.rear) * s * u * u)
    };
    const J: usize = 8;
    let tongue = [0.42, 0.05, 0.09];
    for j in 0..J {
        let (u, v) = (j as f32 / J as f32, (j + 1) as f32 / J as f32);
        let w = |u: f32| 0.20 * (1.0 - u.powi(4) * 0.8);
        for side in [-1.0f32, 1.0] {
            let (a, c) = (lick(u, 0.0), lick(v, 0.0));
            let (d, e) = (
                up(lick(v, side * w(v)), 0.03),
                up(lick(u, side * w(u)), 0.03),
            );
            m.quad(a, c, d, e, tongue);
            m.quad(a, e, d, c, scale(tongue, 0.7));
        }
    }
    m.mat = MAT_MATT;
    // A tassel, and a hook with nothing holding it.
    let foot = up(p, -1.25 * s);
    m.tube(foot, up(foot, -0.18), 0.02, 0.05, 6, red);
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let d = 0.05 + 0.05 * (t * 2.0 + a).sin();
        let q = up(foot, -0.18);
        m.tube(
            q,
            up(add(q, [a.cos() * d, 0.0, a.sin() * d]), -0.42),
            0.014,
            0.005,
            4,
            red,
        );
    }
    let top = up(p, 1.25 * s);
    m.torus(up(top, 0.10), r, 0.10, 0.015, 10, 4, wood);
    let front = add(p, scale(f, s * 1.05));
    marks(m, up(front, -0.1), up(top, 0.05), 0.9, b, t);
    motes(m, up(p, -1.2), 2.2, 0.6, 5, t, b.seed, scale(COLD, 0.45));
}

/// Midwinter's: a tall coat of rime, and the ring of cold it stands in.
pub fn rime(m: &mut Mesh, p: V3, b: &Bearing, chill: f32, t: f32) {
    let there = b.there.clamp(0.0, 1.0);
    if there < 0.02 {
        return;
    }
    let frost = [0.115, 0.165, 0.235];
    let (head, breast) = cloaked(m, p, 1.65, 0.72, b, t, frost);
    let (f, r) = ways(b.heading);
    let ice = [0.36, 0.50, 0.62];
    m.mat = MAT_GLOSS;
    // A crown and shoulders of icicles that grow the wrong way.
    for k in 0..11 {
        let a = k as f32 / 11.0 * TAU;
        let d = add(scale(f, a.cos()), scale(r, a.sin()));
        let from = up(add(head, scale(d, 0.22)), 0.20);
        let long = 0.42 + 0.30 * (k as f32 * 2.3).sin().abs() + 0.25 * b.rear;
        m.tube(
            from,
            up(add(from, scale(d, 0.22 * long)), long),
            0.055,
            0.004,
            5,
            ice,
        );
    }
    for side in [-1.0f32, 1.0] {
        for k in 0..5 {
            let kf = k as f32;
            let from = up(
                add(head, scale(r, side * (0.22 + 0.10 * kf))),
                -0.38 - 0.06 * kf,
            );
            let out = add(scale(r, side * (0.10 + 0.05 * kf)), scale(f, -0.10));
            let long = 0.55 - 0.07 * kf + 0.2 * b.rear;
            m.tube(
                from,
                up(add(from, out), long),
                0.06,
                0.004,
                5,
                scale(ice, 0.85),
            );
        }
    }
    // The edge of its cold: frost that stands on the ground, turning slowly.
    m.mat = MAT_LAMP;
    let edge = chill * there;
    for k in 0..44 {
        let kf = k as f32;
        let a = kf / 44.0 * TAU + t * 0.05;
        let h = 0.05 + 0.10 * (kf * 1.9).sin().abs();
        let d = edge + 0.16 * (kf * 2.7).sin();
        let q = up(add(p, [a.cos() * d, 0.0, a.sin() * d]), 0.14);
        speck(m, q, h * 0.55, [0.17, 0.30, 0.40]);
    }
    // Snow that falls inward to it.
    for k in 0..26 {
        let kf = k as f32;
        let u = (t * (0.16 + 0.02 * (k % 4) as f32) + kf * 0.61).fract();
        let a = kf * 2.4 + 2.2 * u + t * 0.2;
        let d = 0.6 + (edge - 0.6) * (1.0 - u);
        let y = 0.3 + 2.2 * (kf * 0.37).fract() * (0.4 + 0.6 * u);
        let q = up(add(p, [a.cos() * d, 0.0, a.sin() * d]), y);
        speck(m, q, 0.035 * (1.2 - u), [0.45, 0.55, 0.65]);
    }
    m.mat = MAT_MATT;
    marks(m, breast, head, 1.5, b, t);
}

/// One of Old Murk's crows, going along `v`.
pub fn crow(m: &mut Mesh, p: V3, v: V3, seed: f32, t: f32) {
    let f = norm(add(v, [1e-4, 0.0, 0.0]));
    let r = norm(cross(f, [0.0, 1.0, 0.0]));
    let top = cross(r, f);
    // (Wings in, as it stoops.)
    let steep = (-f[1]).max(0.0);
    let beat = (t * (13.0 - 7.0 * steep) + seed).sin() * (1.0 - 0.7 * steep);
    let at = |x: f32, y: f32, z: f32| add(p, add(scale(f, x), add(scale(r, z), scale(top, y))));
    let ink = [0.016, 0.018, 0.034];
    m.mat = MAT_FABRIC;
    m.ellipsoid_in(p, [f, top, r], [0.36, 0.13, 0.13], 5, 8, ink);
    m.ellipsoid_in(
        at(0.36, 0.06, 0.0),
        [f, top, r],
        [0.13, 0.10, 0.10],
        4,
        7,
        ink,
    );
    m.tube(
        at(0.46, 0.05, 0.0),
        at(0.64, 0.01, 0.0),
        0.04,
        0.005,
        5,
        [0.05, 0.05, 0.06],
    );
    for side in [-1.0f32, 1.0] {
        let out =
            |x: f32, z: f32, lift: f32| at(x, 0.05 + beat * lift, side * z * (1.0 - 0.35 * steep));
        let root = [out(0.20, 0.08, 0.0), out(-0.18, 0.08, 0.0)];
        let bend = [out(0.26, 0.48, 0.26), out(-0.16, 0.46, 0.22)];
        // The wing's own feathers, spread at the tip.
        let tips = [
            out(0.10, 1.02, 0.40),
            out(-0.08, 1.04, 0.38),
            out(-0.24, 0.94, 0.34),
            out(-0.34, 0.76, 0.28),
        ];
        let mut both = |a: V3, b: V3, c: V3, k: f32| {
            m.tri(a, b, c, scale(ink, k));
            m.tri(a, c, b, scale(ink, k * 1.5));
        };
        both(root[0], bend[0], bend[1], 1.0);
        both(root[0], bend[1], root[1], 0.9);
        for (k, tip) in tips.into_iter().enumerate() {
            let u = k as f32 / 4.0;
            let (a, b) = (lerp(bend[0], bend[1], u), lerp(bend[0], bend[1], u + 0.25));
            both(a, tip, b, 1.2 - 0.1 * k as f32);
        }
        m.mat = MAT_LAMP;
        speck(m, at(0.42, 0.09, side * 0.085), 0.028, scale(COLD, 1.6));
        m.mat = MAT_FABRIC;
    }
    for z in [-0.12f32, 0.0, 0.12] {
        let (a, b) = (at(-0.28, 0.0, z * 0.4), at(-0.66, 0.0, z * 1.6));
        m.tube(a, b, 0.05, 0.03, 4, ink);
    }
    m.mat = MAT_MATT;
}

/// One of the dark flock, at a run.
pub fn sheep(m: &mut Mesh, p: V3, heading: f32, seed: f32, t: f32) {
    let (f, r) = ways(heading);
    let gait = t * 15.0 + seed * 3.0;
    let p = up(p, 0.16 * gait.sin().abs());
    let on = |x: f32, y: f32, z: f32| up(add(p, add(scale(f, x), scale(r, z))), y);
    let wool = [0.050, 0.060, 0.110];
    for (k, (x, z)) in [(0.34, 0.17), (0.34, -0.17), (-0.36, 0.17), (-0.36, -0.17)]
        .into_iter()
        .enumerate()
    {
        let swing = 0.30 * (gait + if k < 2 { 0.0 } else { PI }).sin();
        m.tube(
            on(x, 0.55, z),
            on(x + swing, 0.03, z),
            0.06,
            0.04,
            5,
            LINING,
        );
    }
    m.mat = MAT_FABRIC;
    let axes = [f, [0.0, 1.0, 0.0], r];
    m.ellipsoid_in(on(0.0, 0.78, 0.0), axes, [0.62, 0.38, 0.38], 6, 9, wool);
    for k in 0..11 {
        let kf = k as f32;
        let u = 1.0 - 2.0 * (kf + 0.5) / 11.0;
        let a = kf * 2.4 + seed;
        let w = (1.0 - u * u).sqrt();
        let q = on(0.52 * u, 0.82 + 0.28 * w * a.cos(), 0.30 * w * a.sin());
        m.ellipsoid_in(q, UPRIGHT, [0.17, 0.15, 0.17], 3, 5, scale(wool, 1.4));
    }
    m.mat = MAT_MATT;
    let head = on(0.72, 0.92, 0.0);
    m.ellipsoid_in(head, axes, [0.21, 0.14, 0.12], 5, 7, LINING);
    for side in [-1.0f32, 1.0] {
        let ear = up(add(head, scale(r, side * 0.10)), 0.06);
        m.tube(
            ear,
            up(add(ear, scale(r, side * 0.16)), -0.04),
            0.045,
            0.01,
            4,
            LINING,
        );
    }
    eyes(m, head, heading, 0.15, 0.22, scale(COLD, 1.4));
    // The dark it kicks up, low, where it has to be jumped.
    m.mat = MAT_LAMP;
    for k in 0..5 {
        let u = (t * 1.8 + k as f32 * 0.2 + seed).fract();
        let z = 0.3 * (k as f32 * 2.0).sin();
        speck(
            m,
            on(-0.6 - 1.3 * u, 0.12 + 0.35 * u, z),
            0.05 * (1.0 - u),
            COLD,
        );
    }
    m.mat = MAT_MATT;
}

/// The Wrecker's light, swung round low: `at` is the ground under it, from
/// the middle out, and `from` what it is thrown from.
pub fn ray(m: &mut Mesh, from: V3, at: &[V3], t: f32) {
    m.mat = MAT_LAMP;
    let n = at.len() - 1;
    for k in 0..n {
        let u = k as f32 / n as f32;
        let high = |k: usize| 0.42 + 0.07 * (k as f32 * 1.7 + t * 11.0).sin();
        let (a, b) = (up(at[k], high(k)), up(at[k + 1], high(k + 1)));
        let c = lerp([0.55, 0.95, 1.0], COLD, u);
        m.tube(a, b, 0.10, 0.10, 5, c);
        m.quad(at[k], at[k + 1], b, a, scale(c, 0.22));
        m.quad(at[k + 1], at[k], a, b, scale(c, 0.22));
    }
    // Threads of it, from its lamp down.
    for k in 0..4 {
        let to = at[(n * (k + 1)) / 4];
        m.tube(from, up(to, 0.42), 0.016, 0.016, 3, scale(COLD, 0.12));
    }
    m.mat = MAT_MATT;
}

/// The dark closing in: `at` is the ground under each corner, the last the
/// first again. Tongues of it, to be seen between from outside.
pub fn dusk(m: &mut Mesh, at: &[V3], t: f32) {
    let n = at.len() - 1;
    let ink = [0.004, 0.006, 0.016];
    for k in 0..n {
        let (p, q) = (at[k], at[k + 1]);
        m.mat = MAT_LAMP;
        m.tube(up(p, 0.15), up(q, 0.15), 0.06, 0.06, 4, scale(COLD, 0.55));
        m.mat = MAT_FABRIC;
        let low = |k: usize| 0.75 + 0.2 * ((k % n) as f32 * 1.9 + t * 3.0).sin();
        let (pt, qt) = (up(p, low(k)), up(q, low(k + 1)));
        m.quad(p, q, qt, pt, ink);
        m.quad(q, p, pt, qt, ink);
        // Each leans in, and licks at what it is coming for.
        let kf = k as f32;
        let along = scale(sub(q, p), 1.0 / len(sub(q, p)).max(0.01));
        let sway = 0.7 * (t * 2.3 + kf * 1.7).sin();
        let high = 3.2 + 1.3 * (kf * 2.1).sin() + 0.5 * (t * 3.7 + kf).sin();
        let mid = up(add(p, scale(along, 0.3 * sway)), high * 0.55);
        let tip = up(add(p, scale(along, sway)), high);
        m.tube(up(p, -0.2), mid, 0.62, 0.34, 7, ink);
        m.tube(mid, tip, 0.34, 0.01, 7, ink);
        m.mat = MAT_LAMP;
        let u = (t * 0.7 + kf * 0.37).fract();
        speck(
            m,
            up(lerp(p, q, 0.5), 0.3 + 3.0 * u),
            0.07 * (1.0 - u),
            COLD,
        );
    }
    m.mat = MAT_MATT;
}

/// How far a burning lamp keeps it off: `at` is the ground round it.
pub fn shelter(m: &mut Mesh, at: &[V3], t: f32) {
    m.mat = MAT_LAMP;
    let beat = 0.75 + 0.25 * (t * 6.0).sin();
    for w in at.windows(2) {
        m.tube(
            up(w[0], 0.16),
            up(w[1], 0.16),
            0.055,
            0.055,
            4,
            scale(EMBER, beat),
        );
    }
    for (k, q) in at.iter().enumerate().step_by(2) {
        let u = (t * 0.8 + k as f32 * 0.31).fract();
        speck(m, up(*q, 0.2 + 1.6 * u), 0.06 * (1.0 - u), WISP);
    }
    m.mat = MAT_MATT;
}
