//! The wild creatures of the lands: beasts on four legs, birds, and what
//! swims. Each is drawn afresh every frame, straight where it stands, from a
//! few numbers for its build and a few for what it is doing.

use super::super::mesh::{Frame, Mesh, MAT_GLOSS, MAT_LAMP, MAT_MATT};
use super::math::*;
use std::f32::consts::{PI, TAU};

/// Beyond this (m) a creature is drawn with fewer corners.
const FINE: f32 = 38.0;

const fn grey(v: f32) -> V3 {
    [v, v, v]
}
const EYE: V3 = [0.012, 0.01, 0.01];

fn mix(a: V3, b: V3, t: f32) -> V3 {
    lerp(a, b, t.clamp(0.0, 1.0))
}

/// Somewhere to draw from: at `p`, facing `heading` (from north, growing
/// towards east), nose up by `pitch`, leaned to the right by `roll`.
pub fn stood(p: V3, heading: f32, pitch: f32, roll: f32) -> Frame {
    let ((s, c), (ps, pc)) = (heading.sin_cos(), pitch.sin_cos());
    let fwd = [s * pc, ps, -c * pc];
    let right = [c, 0.0, s];
    Frame {
        pos: p,
        fwd,
        up: cross(right, fwd),
        right,
    }
    .rolled(roll)
}

/// One ring of a skin: its middle, which way is up and right there, and how
/// far it reaches up, down and out.
struct Ring {
    c: V3,
    up: V3,
    right: V3,
    top: f32,
    under: f32,
    wide: f32,
}

/// A skin drawn over rings, smooth all over. `col` is asked with the ring and
/// how far up it the corner is, from -1 (underneath) to 1.
fn skin(m: &mut Mesh, rings: &[Ring], sides: usize, col: impl Fn(usize, f32) -> V3) {
    let n = rings.len();
    let p: Vec<V3> = rings
        .iter()
        .flat_map(|r| {
            (0..sides).map(move |j| {
                let (s, c) = (j as f32 / sides as f32 * TAU).sin_cos();
                let tall = if c > 0.0 { r.top } else { r.under };
                add(r.c, add(scale(r.up, c * tall), scale(r.right, s * r.wide)))
            })
        })
        .collect();
    let at = |i: usize, j: usize| p[i * sides + j % sides];
    let normal = |i: usize, j: usize| {
        let along = sub(at((i + 1).min(n - 1), j), at(i.saturating_sub(1), j));
        let round = sub(at(i, j + 1), at(i, j + sides - 1));
        let v = cross(round, along);
        let out = sub(at(i, j), rings[i].c);
        let v = if dot(v, out) < 0.0 { scale(v, -1.0) } else { v };
        if dot(v, v) < 1e-12 {
            out
        } else {
            norm(v)
        }
    };
    let high = |j: usize| ((j % sides) as f32 / sides as f32 * TAU).cos();
    for i in 0..n - 1 {
        for j in 0..sides {
            for (a, b) in [(0, 0), (0, 1), (1, 1), (0, 0), (1, 1), (1, 0)] {
                m.push(
                    at(i + a, j + b),
                    normal(i + a, j + b),
                    col(i + a, high(j + b)),
                );
            }
        }
    }
}

/// A limb: a skin round a line through `path`, each point with its radius.
fn limb(m: &mut Mesh, path: &[(V3, f32)], sides: usize, col: impl Fn(usize) -> V3) {
    for (i, w) in path.windows(2).enumerate() {
        m.tube(w[0].0, w[1].0, w[0].1, w[1].1, sides, col(i));
    }
}

/// A thin sheet lit on both faces.
fn sheet(m: &mut Mesh, a: V3, b: V3, c: V3, d: V3, top: V3, under: V3) {
    let n = norm(cross(sub(c, a), sub(d, b)));
    if !n[0].is_finite() {
        return;
    }
    let n = if n[1] < 0.0 { scale(n, -1.0) } else { n };
    for (k, col) in [(1.0, top), (-1.0, under)] {
        let n = scale(n, k);
        for v in [a, b, c, a, c, d] {
            m.push(add(v, scale(n, 0.004)), n, col);
        }
    }
}

// ---- beasts -------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Horns {
    None,
    /// Broad, branching; and the thin branching ones of the small deer.
    Broad,
    Branched,
    /// Short, hooked back at the tips.
    Hooks,
}

/// How a beast is built (m), nose forwards.
pub struct Beast {
    /// Along the back from the rump to the breast: how far forward and up its
    /// middle is, and how far it reaches up, down and out.
    trunk: [[f32; 5]; 6],
    /// How long the neck is, how thick where it leaves the breast and at the
    /// head, and how it is held (from level) at watch and at grass.
    neck: (f32, f32, f32, f32, f32),
    /// How long the head, how thick the skull and the muzzle.
    head: (f32, f32, f32),
    /// Ears: long, wide, and how far apart they lean.
    ears: (f32, f32, f32),
    /// The tail: long and thick.
    tail: (f32, f32),
    /// Where the legs leave the body (forward, up, out), fore and hind, and
    /// how thick they are at the top and the foot.
    fore: V3,
    hind: V3,
    leg: (f32, f32),
    horns: Horns,
    back: V3,
    flank: V3,
    belly: V3,
    legs: V3,
    muzzle: V3,
    tail_tip: V3,
    horn: V3,
    spots: bool,
    /// Metres to a stride at a walk and flat out, and how high it bounds.
    stride: (f32, f32, f32),
}

const HARE: Beast = Beast {
    trunk: [
        [-0.23, 0.13, 0.04, 0.05, 0.05],
        [-0.17, 0.15, 0.105, 0.10, 0.105],
        [-0.07, 0.17, 0.105, 0.10, 0.11],
        [0.04, 0.16, 0.085, 0.085, 0.088],
        [0.12, 0.16, 0.07, 0.075, 0.07],
        [0.17, 0.17, 0.055, 0.06, 0.055],
    ],
    neck: (0.06, 0.058, 0.05, 0.95, -0.35),
    head: (0.125, 0.052, 0.027),
    ears: (0.15, 0.024, 0.2),
    tail: (0.07, 0.024),
    fore: [0.11, 0.10, 0.045],
    hind: [-0.12, 0.12, 0.08],
    leg: (0.040, 0.016),
    horns: Horns::None,
    back: [0.20, 0.125, 0.06],
    flank: [0.27, 0.17, 0.085],
    belly: [0.62, 0.55, 0.45],
    legs: [0.27, 0.17, 0.09],
    muzzle: [0.24, 0.16, 0.09],
    tail_tip: [0.7, 0.68, 0.62],
    horn: [0.03; 3],
    spots: false,
    stride: (0.5, 2.6, 0.28),
};

const WHITE_HARE: Beast = Beast {
    back: [0.72, 0.75, 0.80],
    flank: [0.80, 0.82, 0.86],
    belly: [0.86, 0.87, 0.90],
    legs: [0.80, 0.82, 0.86],
    muzzle: [0.66, 0.67, 0.72],
    tail_tip: [0.88, 0.88, 0.9],
    ..HARE
};

const FOX: Beast = Beast {
    trunk: [
        [-0.28, 0.31, 0.05, 0.05, 0.05],
        [-0.22, 0.31, 0.092, 0.095, 0.088],
        [-0.08, 0.31, 0.085, 0.092, 0.085],
        [0.06, 0.31, 0.092, 0.125, 0.092],
        [0.16, 0.32, 0.098, 0.13, 0.092],
        [0.225, 0.35, 0.078, 0.10, 0.072],
    ],
    neck: (0.16, 0.088, 0.066, 0.98, -0.75),
    head: (0.21, 0.066, 0.022),
    ears: (0.105, 0.046, 0.3),
    tail: (0.42, 0.07),
    fore: [0.15, 0.27, 0.055],
    hind: [-0.20, 0.29, 0.062],
    leg: (0.044, 0.018),
    horns: Horns::None,
    back: [0.42, 0.125, 0.025],
    flank: [0.50, 0.16, 0.03],
    belly: [0.70, 0.62, 0.52],
    legs: [0.045, 0.03, 0.025],
    muzzle: [0.68, 0.58, 0.48],
    tail_tip: [0.75, 0.70, 0.62],
    horn: [0.03; 3],
    spots: false,
    stride: (0.75, 2.4, 0.16),
};

const WHITE_FOX: Beast = Beast {
    head: (0.18, 0.066, 0.024),
    ears: (0.066, 0.036, 0.36),
    tail: (0.42, 0.085),
    back: [0.70, 0.74, 0.80],
    flank: [0.80, 0.83, 0.87],
    belly: [0.86, 0.88, 0.90],
    legs: [0.74, 0.77, 0.82],
    muzzle: [0.78, 0.80, 0.84],
    tail_tip: [0.88, 0.89, 0.91],
    ..FOX
};

const FALLOW: Beast = Beast {
    trunk: [
        [-0.53, 0.82, 0.07, 0.09, 0.07],
        [-0.46, 0.80, 0.155, 0.19, 0.145],
        [-0.20, 0.77, 0.155, 0.175, 0.16],
        [0.10, 0.76, 0.16, 0.215, 0.165],
        [0.31, 0.79, 0.175, 0.235, 0.145],
        [0.41, 0.84, 0.135, 0.165, 0.105],
    ],
    neck: (0.43, 0.14, 0.074, 1.12, -0.95),
    head: (0.29, 0.085, 0.038),
    ears: (0.15, 0.05, 1.05),
    tail: (0.17, 0.03),
    fore: [0.29, 0.68, 0.085],
    hind: [-0.39, 0.74, 0.10],
    leg: (0.075, 0.022),
    horns: Horns::None,
    back: [0.24, 0.095, 0.032],
    flank: [0.36, 0.165, 0.06],
    belly: [0.66, 0.56, 0.43],
    legs: [0.38, 0.22, 0.11],
    muzzle: [0.25, 0.14, 0.075],
    tail_tip: [0.72, 0.68, 0.6],
    horn: [0.17, 0.11, 0.06],
    spots: true,
    stride: (1.35, 4.6, 0.55),
};

const SIKA: Beast = Beast {
    back: [0.21, 0.085, 0.03],
    flank: [0.40, 0.18, 0.06],
    ..FALLOW
};

const CHAMOIS: Beast = Beast {
    trunk: [
        [-0.52, 0.74, 0.07, 0.09, 0.07],
        [-0.44, 0.73, 0.15, 0.17, 0.14],
        [-0.18, 0.70, 0.16, 0.19, 0.16],
        [0.12, 0.70, 0.17, 0.21, 0.16],
        [0.33, 0.73, 0.18, 0.21, 0.145],
        [0.43, 0.78, 0.14, 0.15, 0.11],
    ],
    neck: (0.33, 0.145, 0.08, 1.08, -0.95),
    head: (0.25, 0.085, 0.04),
    ears: (0.12, 0.036, 0.55),
    tail: (0.09, 0.03),
    fore: [0.30, 0.62, 0.09],
    hind: [-0.38, 0.66, 0.10],
    leg: (0.078, 0.028),
    horns: Horns::Hooks,
    back: [0.055, 0.032, 0.018],
    flank: [0.17, 0.095, 0.045],
    belly: [0.36, 0.26, 0.15],
    legs: [0.04, 0.026, 0.018],
    muzzle: [0.62, 0.52, 0.38],
    tail_tip: [0.04, 0.03, 0.02],
    horn: [0.02, 0.018, 0.016],
    spots: false,
    stride: (1.1, 3.8, 0.75),
};

const MARMOT: Beast = Beast {
    trunk: [
        [-0.24, 0.13, 0.05, 0.05, 0.05],
        [-0.18, 0.14, 0.11, 0.10, 0.115],
        [-0.04, 0.15, 0.125, 0.115, 0.135],
        [0.09, 0.15, 0.11, 0.11, 0.12],
        [0.17, 0.16, 0.09, 0.09, 0.09],
        [0.21, 0.17, 0.07, 0.07, 0.07],
    ],
    neck: (0.05, 0.075, 0.065, 0.45, -0.35),
    head: (0.13, 0.062, 0.036),
    ears: (0.028, 0.024, 0.6),
    tail: (0.15, 0.036),
    fore: [0.13, 0.11, 0.07],
    hind: [-0.14, 0.12, 0.085],
    leg: (0.038, 0.022),
    horns: Horns::None,
    back: [0.20, 0.135, 0.075],
    flank: [0.31, 0.20, 0.105],
    belly: [0.42, 0.27, 0.13],
    legs: [0.34, 0.22, 0.11],
    muzzle: [0.36, 0.30, 0.23],
    tail_tip: [0.03, 0.022, 0.016],
    horn: [0.03; 3],
    spots: false,
    stride: (0.4, 1.2, 0.09),
};

const OTTER: Beast = Beast {
    trunk: [
        [-0.36, 0.13, 0.045, 0.045, 0.045],
        [-0.26, 0.15, 0.085, 0.08, 0.085],
        [-0.10, 0.16, 0.085, 0.085, 0.09],
        [0.10, 0.15, 0.075, 0.08, 0.08],
        [0.24, 0.15, 0.07, 0.075, 0.075],
        [0.32, 0.16, 0.062, 0.065, 0.066],
    ],
    neck: (0.10, 0.068, 0.058, 0.5, -0.3),
    head: (0.14, 0.056, 0.036),
    ears: (0.02, 0.016, 0.9),
    tail: (0.44, 0.045),
    fore: [0.22, 0.12, 0.05],
    hind: [-0.23, 0.13, 0.055],
    leg: (0.034, 0.02),
    horns: Horns::None,
    back: [0.085, 0.05, 0.03],
    flank: [0.12, 0.072, 0.042],
    belly: [0.36, 0.28, 0.20],
    legs: [0.08, 0.05, 0.03],
    muzzle: [0.34, 0.27, 0.2],
    tail_tip: [0.07, 0.042, 0.026],
    horn: [0.03; 3],
    spots: false,
    stride: (0.5, 1.5, 0.14),
};

/// What a beast is doing.
#[derive(Clone, Copy, Default)]
pub struct Doing {
    /// How far through a stride, 0 to 1, and how fast (m/s).
    pub stride: f32,
    pub speed: f32,
    /// Head down at the grass, 0 to 1; and which way it is turned (radians
    /// to the right) while up.
    pub graze: f32,
    pub look: f32,
    /// Sat up on its haunches.
    pub sit: f32,
    /// Bowing.
    pub bow: f32,
    /// In the water, all but its back and head.
    pub swim: bool,
    /// The buck of a herd.
    pub buck: bool,
    pub size: f32,
    /// Seconds, for ears and tails.
    pub t: f32,
    /// How far off it is looked at from.
    pub off: f32,
}

/// Which beast.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    Hare,
    Fallow,
    Owl,
    Swan,
    Heron,
    Otter,
    Marmot,
    Chamois,
    Eagle,
    Gull,
    Flamingo,
    Dolphin,
    Sika,
    Crane,
    Fox,
    WhiteFox,
    WhiteHare,
    Whale,
}
use Kind::*;

fn beast_of(kind: Kind) -> Option<&'static Beast> {
    Some(match kind {
        Hare => &HARE,
        WhiteHare => &WHITE_HARE,
        Fox => &FOX,
        WhiteFox => &WHITE_FOX,
        Fallow => &FALLOW,
        Sika => &SIKA,
        Chamois => &CHAMOIS,
        Marmot => &MARMOT,
        Otter => &OTTER,
        _ => return None,
    })
}

/// Metres to a stride at `speed`, for whoever counts them.
pub fn stride(kind: Kind, speed: f32) -> f32 {
    beast_of(kind).map_or(1.0, |b| {
        let k = smoothstep(b.stride.0 * 1.4, b.stride.0 * 5.0, speed);
        b.stride.0 + (b.stride.1 - b.stride.0) * k
    })
}

/// Where a foot is through a stride: forward of its place and up, for a foot
/// down for `down` of the stride and `long` metres between steps.
fn foot(t: f32, down: f32, long: f32, high: f32) -> (f32, f32) {
    let t = t.rem_euclid(1.0);
    let reach = long * down * 0.5;
    if t < down {
        (reach * (1.0 - 2.0 * t / down), 0.0)
    } else {
        let k = (t - down) / (1.0 - down);
        (-reach * (k * PI).cos(), high * (k * PI).sin())
    }
}

/// A beast on the ground at `at` (which leans with it).
pub fn beast(m: &mut Mesh, kind: Kind, at: &Frame, d: &Doing) {
    let Some(b) = beast_of(kind) else { return };
    m.mat = MAT_MATT;
    let fine = d.off < FINE * d.size.max(0.6);
    let sides = match d.off {
        o if o < 9.0 => 14,
        _ if fine => 10,
        _ => 6,
    };
    let z = d.size;
    let run = smoothstep(b.stride.0 * 1.6, b.stride.0 * 6.0, d.speed);
    let going = smoothstep(0.02, 0.35, d.speed);
    let long = stride(kind, d.speed);
    let hop = run * b.stride.2 * (d.stride * TAU).sin().max(-0.25);
    // Nose up as it takes off and down as it lands.
    let rock = run * 0.20 * (d.stride * TAU + 0.6).cos();
    let hip = b.trunk[1];
    let tilt = rock + 1.12 * d.sit - 0.16 * d.bow;
    let (ts, tc) = tilt.sin_cos();
    let drop = if d.swim { 0.13 } else { 0.0 };
    let crouch = 0.06 * d.sit * hip[1];
    // From the beast's own places to the world's: turned about its hips.
    let put = |x: f32, y: f32, s: f32| {
        let (dx, dy) = (x - hip[0], y - hip[1]);
        let (fx, fy) = (hip[0] + dx * tc - dy * ts, hip[1] + dx * ts + dy * tc);
        at.at(z * fx, z * (fy + hop - drop - crouch), z * s)
    };
    let dir = |x: f32, y: f32, s: f32| at.dir(x * tc - y * ts, x * ts + y * tc, s);

    // The neck goes up from the breast and the head on from it.
    let (neck, root, poll, up, down) = b.neck;
    let ease = |k: f32| k * k * (3.0 - 2.0 * k);
    let low = if d.swim {
        0.0
    } else {
        ease(d.graze.max(d.bow * 0.86))
    };
    let lift = if d.swim { 0.55 } else { up } + (down - up) * low - 0.35 * run - 0.75 * d.sit;
    let nod = 0.05 * (d.stride * TAU * 2.0).sin() * going;
    let lift = lift + nod;
    let look = d.look * (1.0 - low) * (1.0 - 0.7 * run);
    let breast = b.trunk[5];
    let turned = |a: f32, yaw: f32| {
        let (s, c) = a.sin_cos();
        let (ys, yc) = yaw.sin_cos();
        [c * yc, s, c * ys]
    };
    let mut rings: Vec<Ring> = Vec::with_capacity(14);
    // (A leap stretches it, a landing gathers it.)
    let arch = run * 0.05 * (d.stride * TAU).cos();
    let mut mid = [0.0; 3];
    for (k, &[x, y, top, under, wide]) in b.trunk.iter().enumerate() {
        let bend = arch * b.trunk[4][1] * (k as f32 / 5.0 * PI).sin();
        rings.push(Ring {
            c: put(x, y + bend, 0.0),
            up: dir(0.0, 1.0, 0.0),
            right: at.right,
            top: z * top,
            under: z * under,
            wide: z * wide,
        });
        mid = [x, y, 0.0];
    }
    let mut put_ring = |c: V3, along: V3, top: f32, under: f32, wide: f32| {
        let flat = norm([along[0], 0.0, along[2]]);
        let side = [-flat[2], 0.0, flat[0]];
        let up = cross(side, along);
        rings.push(Ring {
            c: put(c[0], c[1], c[2]),
            up: dir(up[0], up[1], up[2]),
            right: dir(side[0], side[1], side[2]),
            top: z * top,
            under: z * under,
            wide: z * wide,
        });
    };
    let mut c = mid;
    let steps = 3;
    for k in 1..=steps {
        let f = k as f32 / steps as f32;
        let along = turned(lift * (0.55 + 0.45 * f), look * 0.6 * f);
        c = add(c, scale(along, neck / steps as f32));
        let r = root + (poll - root) * f;
        put_ring(c, along, r * 0.9, r * 1.05, r * 0.86);
    }
    let _ = breast;
    let (head, skull, nose) = b.head;
    // The head hangs a little below level, and follows the neck down.
    let level = if d.swim { -0.05 } else { -0.32 };
    let tip = level - (1.15 + level) * low + 0.1 * run - 0.45 * d.bow - 0.75 * d.sit * 0.9;
    let along = turned(tip, look);
    let brow = {
        let flat = norm([along[0], 0.0, along[2]]);
        cross([-flat[2], 0.0, flat[0]], along)
    };
    let side = {
        let flat = norm([along[0], 0.0, along[2]]);
        [-flat[2], 0.0, flat[0]]
    };
    let poll_at = c;
    let on = |f: f32, u: f32, s: f32| {
        let p = add(
            add(poll_at, scale(along, f)),
            add(scale(brow, u), scale(side, s)),
        );
        put(p[0], p[1], p[2])
    };
    let on_ring = |f: f32, u: f32| add(add(poll_at, scale(along, f)), scale(brow, u));
    for (f, u, r) in [
        (0.12, 0.03, skull),
        (0.36, 0.02, skull * 0.98),
        (0.62, -0.05, (skull + nose) * 0.52),
        (0.9, -0.09, nose),
        (1.0, -0.11, nose * 0.45),
    ] {
        put_ring(on_ring(f * head, u * head), along, r, r * 1.02, r * 0.86);
    }
    let count = rings.len();
    skin(m, &rings, sides, |i, high| {
        if i >= count - 3 {
            return if i == count - 1 {
                EYE
            } else {
                mix(b.muzzle, b.flank, high * 0.6)
            };
        }
        let side = mix(b.flank, b.back, (high - 0.25) * 1.6);
        let c = mix(side, b.belly, (-high - 0.35) * 2.2);
        if i >= 6 {
            // Throats are pale, the backs of necks dark.
            return mix(side, b.belly, (-high - 0.1) * 1.4);
        }
        c
    });
    // Eyes, and a nose.
    m.mat = MAT_GLOSS;
    for s in [-1.0f32, 1.0] {
        let r = skull * 0.24;
        let c = on(head * 0.45, skull * 0.42, s * skull * 0.74);
        m.ellipsoid_in(c, [at.fwd, at.up, at.right], [z * r; 3], 4, 6, EYE);
    }
    m.mat = MAT_MATT;
    // Ears, pricked, one of them turning now and then.
    let flick = |s: f32| 0.35 * ((d.t * 1.3 + s * 1.7).sin().max(0.86) - 0.86) / 0.14;
    let (ear, broad, lean) = b.ears;
    for s in [-1.0f32, 1.0] {
        let back = 0.25 + 0.95 * run + flick(s);
        let (bs, bc) = back.sin_cos();
        let (ls, lc) = lean.sin_cos();
        let out = |f: f32| {
            on(
                head * 0.08 - ear * f * bs,
                skull * 0.7 + ear * f * bc * lc,
                s * (skull * 0.5 + ear * f * ls),
            )
        };
        let wide = scale(dir(along[0], along[1], along[2]), z * broad);
        let (a, tip) = (out(0.0), out(1.0));
        let mid = out(0.5);
        let inner = mix(b.belly, [0.5, 0.3, 0.24], 0.4);
        let dark = if kind == Hare || kind == WhiteHare {
            EYE
        } else {
            b.back
        };
        let (l, r) = (add(mid, wide), sub(mid, wide));
        let half = scale(wide, 0.55);
        sheet(m, add(a, half), l, r, sub(a, half), b.back, inner);
        let near = mix(b.back, dark, if ear > 0.1 { 0.8 } else { 0.3 });
        sheet(m, l, tip, tip, r, near, near);
        m.tri(l, tip, r, near);
    }
    // Antlers or horns.
    match b.horns {
        _ if d.buck && kind == Fallow => antlers(m, &on, Horns::Broad, head, skull, b.horn, z),
        _ if d.buck && kind == Sika => antlers(m, &on, Horns::Branched, head, skull, b.horn, z),
        Horns::Hooks => antlers(m, &on, Horns::Hooks, head, skull, b.horn, z),
        _ => {}
    }
    // The tail: up when a deer runs, out behind when a fox does.
    let (tail, thick) = b.tail;
    let hang = if tail > 0.3 {
        if d.swim {
            -0.12
        } else {
            -0.55 + 0.5 * run + 0.5 * d.sit
        }
    } else {
        -1.0 + 2.1 * run
    };
    let sway = 0.22 * (d.t * 1.7).sin() * (1.0 - run);
    let base = [
        b.trunk[0][0] + 0.03,
        b.trunk[0][1] + 0.4 * b.trunk[0][2],
        0.0,
    ];
    let tail_ring = |f: f32, r: f32| {
        let curl = if tail > 0.3 && !d.swim { 0.5 } else { 0.0 };
        let a = hang + curl * f * (1.0 - run);
        let (s, c) = a.sin_cos();
        (
            put(
                base[0] - tail * f * c,
                base[1] + tail * f * s,
                tail * f * sway * f,
            ),
            z * r,
        )
    };
    let bushy = tail > 0.3 && thick > 0.05;
    let path = if bushy {
        vec![
            tail_ring(0.0, thick * 0.4),
            tail_ring(0.25, thick * 0.85),
            tail_ring(0.5, thick),
            tail_ring(0.72, thick * 0.92),
            tail_ring(0.9, thick * 0.55),
            tail_ring(1.0, thick * 0.08),
        ]
    } else {
        vec![
            tail_ring(0.0, thick),
            tail_ring(0.6, thick * 0.75),
            tail_ring(1.0, thick * 0.15),
        ]
    };
    let last = path.len() - 2;
    limb(m, &path, if fine { 7 } else { 5 }, |i| {
        if i == last {
            b.tail_tip
        } else {
            b.back
        }
    });
    // Spots along the flanks.
    if b.spots && fine {
        for s in [-1.0f32, 1.0] {
            for k in 0..18 {
                let f = (k / 3) as f32 / 5.0 + 0.02 * ((k * 7 % 5) as f32 - 2.0);
                let row = (k % 3) as f32;
                let x = -0.47 + 0.76 * f;
                let i = (((x + 0.52) / 0.2) as usize).min(4);
                let r = b.trunk[i.min(5)];
                let a: f32 = 0.35 + 0.42 * row + 0.1 * ((k * 5 % 7) as f32 / 7.0);
                let c = put(
                    x,
                    r[1] + r[2] * 1.02 * a.cos(),
                    s * (r[4] * 1.03 * a.sin() + 0.002),
                );
                let axes = [at.fwd, at.up, at.right];
                m.ellipsoid_in(c, axes, [z * 0.021, z * 0.017, z * 0.013], 3, 5, b.belly);
            }
        }
    }
    if d.swim {
        return;
    }
    legs(m, b, at, d, &put, (run, going, long, hop - crouch), fine);
}

/// The four legs, each foot where the stride has it, the joints between.
fn legs(
    m: &mut Mesh,
    b: &Beast,
    at: &Frame,
    d: &Doing,
    put: &dyn Fn(f32, f32, f32) -> V3,
    (run, going, long, hop): (f32, f32, f32, f32),
    fine: bool,
) {
    let z = d.size;
    let sides = if fine { 6 } else { 4 };
    // At a walk each foot in its turn; flat out the hind pair, then the fore.
    let turn = |walk: f32, bound: f32| walk + (bound - walk) * if run > 0.45 { 1.0 } else { 0.0 };
    let down = 0.62 - 0.36 * run;
    for (hind, s, walk, bound) in [
        (true, -1.0f32, 0.0f32, 0.44f32),
        (false, -1.0, 0.25, 0.02),
        (true, 1.0, 0.5, 0.50),
        (false, 1.0, 0.75, 0.08),
    ] {
        let top = if hind { b.hind } else { b.fore };
        let (fx, fy) = foot(
            d.stride + turn(walk, bound),
            down,
            long,
            top[1] * (0.16 + 0.22 * run),
        );
        let mut foot_at = [top[0] + fx * going, fy * going, s * top[2] * 0.85];
        // In the air the feet go with it.
        foot_at[1] += hop.max(0.0) * 0.8 + 0.012;
        let hip = put(top[0], top[1], s * top[2]);
        let mut toe = at.at(z * foot_at[0], z * foot_at[1], z * foot_at[2]);
        if !hind && d.sit > 0.0 {
            // Forefeet held before the breast.
            let held = put(top[0] + 0.07, top[1] - 0.09, s * top[2] * 0.6);
            toe = lerp(toe, held, d.sit);
        }
        if !hind && d.bow > 0.0 {
            toe = add(toe, scale(at.fwd, z * 0.06 * d.bow));
        }
        // Two bones and a pastern; forelegs give forwards at the knee, hind
        // legs backwards at the hock.
        let pastern = add(toe, scale(at.up, z * top[1] * 0.10));
        let whole = top[1] * 0.93;
        let (upper, lower) = if hind {
            (whole * 0.52, whole * 0.54)
        } else {
            (whole * 0.50, whole * 0.50)
        };
        let gap = sub(pastern, hip);
        let off = len(gap).max(1e-4);
        let reach = (off / z).min((upper + lower) * 0.998);
        let k =
            ((upper * upper - lower * lower + reach * reach) / (2.0 * reach)).clamp(-upper, upper);
        let bend = (upper * upper - k * k).max(0.0).sqrt();
        let along = scale(gap, 1.0 / off);
        let ahead = sub(at.fwd, scale(along, dot(at.fwd, along)));
        let ahead = norm(ahead);
        let way = if hind { -1.0 } else { 1.0 };
        let knee = add(add(hip, scale(along, z * k)), scale(ahead, z * bend * way));
        let (thick, thin) = b.leg;
        let haunch = if hind { 1.55 } else { 1.2 };
        let coat = b.flank;
        limb(
            m,
            &[
                (hip, z * thick * haunch),
                (lerp(hip, knee, 0.55), z * thick * 0.78),
                (knee, z * (thin * 1.45)),
                (pastern, z * thin),
                (lerp(pastern, toe, 0.45), z * thin * 1.1),
                (toe, z * thin * 1.35),
            ],
            sides,
            |i| match i {
                0 => coat,
                1 => mix(coat, b.legs, 0.5),
                4 if top[1] > 0.5 => EYE,
                _ => b.legs,
            },
        );
    }
}

fn antlers(
    m: &mut Mesh,
    on: &dyn Fn(f32, f32, f32) -> V3,
    which: Horns,
    head: f32,
    skull: f32,
    col: V3,
    z: f32,
) {
    for s in [-1.0f32, 1.0] {
        let p =
            |f: f32, u: f32, o: f32| on(head * 0.12 + f, skull * 0.8 + u, s * (skull * 0.42 + o));
        if which == Horns::Hooks {
            let path = [
                (p(0.0, 0.0, 0.0), z * 0.014),
                (p(0.03, 0.12, 0.01), z * 0.012),
                (p(0.0, 0.19, 0.02), z * 0.009),
                (p(-0.05, 0.19, 0.025), z * 0.006),
                (p(-0.06, 0.15, 0.028), z * 0.002),
            ];
            limb(m, &path, 5, |_| col);
            continue;
        }
        let beam = [
            p(0.0, 0.0, 0.0),
            p(-0.09, 0.14, 0.09),
            p(-0.13, 0.30, 0.19),
            p(-0.06, 0.47, 0.24),
            p(0.0, 0.62, 0.23),
        ];
        let path: Vec<_> = beam
            .iter()
            .enumerate()
            .map(|(k, q)| (*q, z * (0.017 - 0.0033 * k as f32)))
            .collect();
        limb(m, &path, 5, |_| col);
        for (a, b) in [
            (beam[0], p(0.13, 0.13, 0.03)),
            (beam[2], p(0.05, 0.40, 0.20)),
            (beam[3], p(-0.17, 0.60, 0.27)),
        ] {
            m.tube(a, b, z * 0.010, z * 0.003, 4, col);
        }
        if which == Horns::Broad {
            // The blade of it, with points along its back.
            let edge = [
                p(-0.16, 0.36, 0.24),
                p(-0.24, 0.52, 0.28),
                p(-0.17, 0.68, 0.28),
            ];
            sheet(m, beam[2], edge[0], edge[1], beam[3], col, col);
            sheet(m, beam[3], edge[1], edge[2], beam[4], col, col);
            for (k, e) in edge.iter().enumerate() {
                let out = p(-0.27 - 0.03 * k as f32, 0.42 + 0.17 * k as f32, 0.30);
                m.tube(*e, out, z * 0.009, z * 0.002, 4, col);
            }
        }
    }
}

// ---- birds --------------------------------------------------------------------

struct Bird {
    /// The body from bill to tail on a level: long, and thick.
    body: (f32, f32),
    /// The neck: long and thick, and how it is held standing (a crook) and
    /// flying (stretched, 1, or drawn in, 0).
    neck: (f32, f32, f32),
    head: f32,
    bill: (f32, f32, f32),
    /// Legs: long, and how far they trail in flight.
    leg: f32,
    /// One wing: long, and broad at the body and near the tip.
    wing: (f32, f32, f32),
    /// Whether its wingtips are fingers.
    fingers: bool,
    tail: f32,
    /// Beats a second.
    beats: f32,
    coat: V3,
    under: V3,
    tips: V3,
    neck_col: V3,
    crown: V3,
    bill_col: V3,
    leg_col: V3,
}

const OWL: Bird = Bird {
    body: (0.30, 0.085),
    neck: (0.03, 0.07, 0.0),
    head: 0.075,
    bill: (0.03, 0.012, -0.9),
    leg: 0.10,
    wing: (0.46, 0.21, 0.15),
    fingers: false,
    tail: 0.10,
    beats: 2.6,
    coat: [0.55, 0.36, 0.15],
    under: [0.88, 0.84, 0.76],
    tips: [0.40, 0.26, 0.12],
    neck_col: [0.86, 0.80, 0.70],
    crown: [0.60, 0.42, 0.20],
    bill_col: [0.6, 0.5, 0.38],
    leg_col: [0.6, 0.5, 0.4],
};
const SWAN: Bird = Bird {
    body: (0.95, 0.21),
    neck: (0.72, 0.055, 1.0),
    head: 0.062,
    bill: (0.11, 0.024, -0.35),
    leg: 0.0,
    wing: (1.08, 0.40, 0.22),
    fingers: false,
    tail: 0.15,
    beats: 2.3,
    coat: [0.84, 0.85, 0.86],
    under: [0.80, 0.80, 0.80],
    tips: [0.84, 0.85, 0.86],
    neck_col: [0.84, 0.84, 0.82],
    crown: [0.82, 0.82, 0.78],
    bill_col: [0.75, 0.20, 0.03],
    leg_col: [0.03; 3],
};
const HERON: Bird = Bird {
    body: (0.55, 0.105),
    neck: (0.52, 0.034, 0.0),
    head: 0.045,
    bill: (0.15, 0.015, -0.1),
    leg: 0.52,
    wing: (0.88, 0.36, 0.24),
    fingers: true,
    tail: 0.12,
    beats: 1.7,
    coat: [0.27, 0.31, 0.37],
    under: [0.55, 0.57, 0.60],
    tips: [0.045, 0.05, 0.065],
    neck_col: [0.66, 0.67, 0.68],
    crown: [0.05, 0.05, 0.07],
    bill_col: [0.62, 0.40, 0.08],
    leg_col: [0.24, 0.20, 0.12],
};
const FLAMINGO: Bird = Bird {
    body: (0.50, 0.12),
    neck: (0.78, 0.030, 1.0),
    head: 0.045,
    bill: (0.10, 0.022, -0.95),
    leg: 0.72,
    wing: (0.70, 0.26, 0.17),
    fingers: false,
    tail: 0.08,
    beats: 3.2,
    coat: [0.80, 0.33, 0.33],
    under: [0.78, 0.12, 0.10],
    tips: [0.04, 0.03, 0.03],
    neck_col: [0.82, 0.40, 0.40],
    crown: [0.82, 0.42, 0.42],
    bill_col: [0.10, 0.05, 0.05],
    leg_col: [0.72, 0.22, 0.24],
};
const CRANE: Bird = Bird {
    body: (0.66, 0.14),
    neck: (0.66, 0.040, 1.0),
    head: 0.050,
    bill: (0.15, 0.016, -0.15),
    leg: 0.66,
    wing: (1.12, 0.40, 0.27),
    fingers: true,
    tail: 0.16,
    beats: 1.9,
    coat: [0.84, 0.85, 0.86],
    under: [0.80, 0.81, 0.82],
    tips: [0.025, 0.025, 0.03],
    neck_col: [0.035, 0.035, 0.045],
    crown: [0.62, 0.03, 0.02],
    bill_col: [0.36, 0.33, 0.22],
    leg_col: [0.05, 0.05, 0.05],
};
const GULL: Bird = Bird {
    body: (0.36, 0.075),
    neck: (0.05, 0.05, 0.4),
    head: 0.045,
    bill: (0.05, 0.010, -0.2),
    leg: 0.11,
    wing: (0.62, 0.15, 0.09),
    fingers: false,
    tail: 0.11,
    beats: 2.7,
    coat: [0.36, 0.39, 0.44],
    under: [0.84, 0.84, 0.84],
    tips: [0.035, 0.035, 0.045],
    neck_col: [0.84, 0.84, 0.84],
    crown: [0.84, 0.84, 0.84],
    bill_col: [0.75, 0.45, 0.04],
    leg_col: [0.70, 0.42, 0.28],
};
const EAGLE: Bird = Bird {
    body: (0.62, 0.125),
    neck: (0.08, 0.075, 0.3),
    head: 0.062,
    bill: (0.06, 0.020, -0.7),
    leg: 0.14,
    wing: (1.05, 0.40, 0.33),
    fingers: true,
    tail: 0.30,
    beats: 1.5,
    coat: [0.085, 0.05, 0.028],
    under: [0.12, 0.075, 0.042],
    tips: [0.035, 0.024, 0.018],
    neck_col: [0.32, 0.18, 0.06],
    crown: [0.40, 0.24, 0.085],
    bill_col: [0.10, 0.09, 0.08],
    leg_col: [0.60, 0.42, 0.06],
};

fn bird_of(kind: Kind) -> Option<&'static Bird> {
    Some(match kind {
        Owl => &OWL,
        Swan => &SWAN,
        Heron => &HERON,
        Flamingo => &FLAMINGO,
        Crane => &CRANE,
        Gull => &GULL,
        Eagle => &EAGLE,
        _ => return None,
    })
}

/// Beats a second, for whoever counts them.
pub fn beats(kind: Kind) -> f32 {
    bird_of(kind).map_or(1.0, |b| b.beats)
}

/// What a bird is doing.
#[derive(Clone, Copy, Default)]
pub struct Aloft {
    /// Flying, 0 (standing or afloat, wings folded) to 1.
    pub fly: f32,
    /// How far through a beat, and how strongly it beats (0 holds them out).
    pub beat: f32,
    pub flap: f32,
    /// Head down to the water or the grass.
    pub feed: f32,
    pub look: f32,
    /// Wings held up and open on the ground.
    pub dance: f32,
    /// How far through a step, and how fast (m/s) it walks.
    pub stride: f32,
    pub speed: f32,
    pub afloat: bool,
    pub size: f32,
    pub off: f32,
}

pub fn bird(m: &mut Mesh, kind: Kind, at: &Frame, d: &Aloft) {
    let Some(b) = bird_of(kind) else { return };
    m.mat = MAT_MATT;
    let fine = d.off < FINE * d.size.max(0.6);
    let sides = match d.off {
        o if o < 9.0 => 14,
        _ if fine => 9,
        _ => 6,
    };
    let z = d.size;
    let (long, thick) = b.body;
    let leg = b.leg * (1.0 - d.fly);
    let bob = 0.02 * b.leg * (d.stride * TAU * 2.0).sin() * smoothstep(0.05, 0.4, d.speed);
    let beat = (d.beat * TAU).sin();
    let heave = -0.10 * thick * 4.0 * beat * d.flap * d.fly;
    // Stood, the breast is a little up; and dancing, more so.
    let rear = (1.0 - d.fly)
        * (if kind == Owl {
            1.05
        } else if d.afloat {
            0.05
        } else {
            0.28
        })
        + 0.3 * d.dance
        - 0.25 * d.feed * (1.0 - d.fly);
    let (rs, rc) = rear.sin_cos();
    let high = if d.afloat {
        thick * 0.35
    } else {
        leg + thick * 0.8
    };
    let high = high
        + (heave + bob)
        + if kind == Owl {
            0.08 * (1.0 - d.fly)
        } else {
            0.0
        };
    let put =
        |x: f32, y: f32, s: f32| at.at(z * (x * rc - y * rs), z * (high + x * rs + y * rc), z * s);
    let dir = |x: f32, y: f32, s: f32| at.dir(x * rc - y * rs, x * rs + y * rc, s);

    // Body, tail to breast, then the neck and the head in one skin.
    let mut rings: Vec<Ring> = Vec::with_capacity(16);
    let half = long * 0.5;
    for (x, y, r, w) in [
        (-1.0f32, 0.10f32, 0.16f32, 0.22f32),
        (-0.72, 0.06, 0.55, 0.62),
        (-0.25, 0.0, 0.96, 1.0),
        (0.25, -0.02, 1.0, 0.98),
        (0.66, 0.02, 0.80, 0.76),
        (0.90, 0.10, 0.52, 0.52),
    ] {
        rings.push(Ring {
            c: put(x * half, y * thick, 0.0),
            up: dir(0.0, 1.0, 0.0),
            right: at.right,
            top: z * r * thick * 0.92,
            under: z * r * thick,
            wide: z * w * thick,
        });
    }
    let (neck, slim, reach) = b.neck;
    let mut c = [0.90 * half, 0.10 * thick, 0.0];
    let mut along = [1.0, 0.0, 0.0];
    let links = if neck > 0.2 { 6 } else { 2 };
    for k in 1..=links {
        let f = (k as f32 - 0.5) / links as f32;
        // Standing: an S. Flying: straight out, or folded back on itself.
        let stand = if neck > 0.2 {
            let s = 2.35 - 2.1 * f + 0.5 * (f * PI).sin();
            s - rear
        } else {
            1.1 - rear
        };
        let feed = 0.9 - 2.7 * f - rear;
        let fly = if reach > 0.5 { 0.05 } else { 2.5 - 3.0 * f };
        let a = stand + (feed - stand) * d.feed;
        let a = a + (fly - a) * d.fly;
        let (s, co) = a.sin_cos();
        let (ys, yc) = (d.look * f * (1.0 - d.fly)).sin_cos();
        along = [co * yc, s, co * ys];
        let short = if reach > 0.5 { 1.0 } else { 1.0 - 0.45 * d.fly };
        c = add(c, scale(along, short * neck / links as f32));
        let r = slim + (thick * 0.42 - slim).max(0.0) * (1.0 - f).powi(4);
        let side = norm([-along[2], 0.0, along[0]]);
        let side = if side[0].is_finite() {
            side
        } else {
            [0.0, 0.0, 1.0]
        };
        let up = cross(side, along);
        rings.push(Ring {
            c: put(c[0], c[1], c[2]),
            up: dir(up[0], up[1], up[2]),
            right: dir(side[0], side[1], side[2]),
            top: z * r,
            under: z * r,
            wide: z * r,
        });
    }
    let level = [0.0f32, 0.0, 1.0];
    let _ = level;
    let (ys, yc) = (d.look * (1.0 - d.fly)).sin_cos();
    let tip = b.bill.2 * (1.0 - 0.4 * d.fly) - 0.75 * d.feed - rear;
    let (ps, pc) = tip.sin_cos();
    let face = [pc * yc, ps, pc * ys];
    let side = [-ys, 0.0, yc];
    let brow = cross(side, face);
    let r = b.head;
    let eye_at = add(c, scale(face, r * 0.5));
    let on = |f: f32, u: f32, s: f32| {
        let p = add(
            add(eye_at, scale(face, f)),
            add(scale(brow, u), scale(side, s)),
        );
        put(p[0], p[1], p[2])
    };
    for (f, k) in [(0.0f32, 1.0f32), (0.8, 0.86), (1.25, 0.3)] {
        rings.push(Ring {
            c: on(f * r, 0.0, 0.0),
            up: dir(brow[0], brow[1], brow[2]),
            right: dir(side[0], side[1], side[2]),
            top: z * r * k,
            under: z * r * k,
            wide: z * r * k * if kind == Owl { 1.15 } else { 0.86 },
        });
    }
    let count = rings.len();
    skin(m, &rings, sides, |i, high| {
        if i + 3 >= count {
            return match kind {
                Owl => mix(b.under, b.crown, (high - 0.2) * 2.0),
                Crane if high > 0.55 => b.crown,
                Crane => [0.80, 0.80, 0.80],
                Heron if high > 0.2 => b.crown,
                Heron => [0.80, 0.80, 0.80],
                _ => b.crown,
            };
        }
        if i >= 6 {
            // (A crane's nape is white near the head.)
            if kind == Crane && i + 5 >= count && high > 0.0 {
                return [0.8, 0.8, 0.8];
            }
            return b.neck_col;
        }
        mix(b.under, b.coat, (high + 0.15) * 2.4)
    });
    // Bill and eyes.
    let (bill, stout, _) = b.bill;
    let hook = if kind == Flamingo || kind == Eagle || kind == Owl {
        -0.45
    } else {
        0.0
    };
    m.tube(
        on(r * 0.95, -0.1 * r, 0.0),
        on(r + bill * 0.6, -0.15 * r, 0.0),
        z * stout,
        z * stout * 0.75,
        5,
        b.bill_col,
    );
    m.tube(
        on(r + bill * 0.6, -0.15 * r, 0.0),
        on(r + bill, -0.15 * r + hook * bill, 0.0),
        z * stout * 0.75,
        z * 0.002,
        5,
        if kind == Flamingo { EYE } else { b.bill_col },
    );
    m.mat = MAT_GLOSS;
    let ahead = if kind == Owl {
        (0.95, 0.42)
    } else {
        (0.45, 0.80)
    };
    for s in [-1.0f32, 1.0] {
        let c = on(r * ahead.0, 0.18 * r, s * r * ahead.1);
        let big = z * r * if kind == Owl { 0.24 } else { 0.17 };
        m.ellipsoid_in(c, [at.fwd, at.up, at.right], [big; 3], 4, 6, EYE);
    }
    m.mat = MAT_MATT;
    // The tail, spread in flight.
    let spread = 0.35 + 0.75 * d.fly;
    let (tl, tw) = (b.tail, b.tail * spread * 0.6);
    let root = -0.9 * half;
    let black = kind == Crane;
    let tail_col = if black { b.tips } else { b.coat };
    let droop = if black { -0.35 * tl } else { 0.0 };
    sheet(
        m,
        put(root, 0.1 * thick, -thick * 0.2),
        put(root - tl, 0.05 * thick + droop, -tw),
        put(root - tl, 0.05 * thick + droop, tw),
        put(root, 0.1 * thick, thick * 0.2),
        tail_col,
        if black { b.tips } else { b.under },
    );
    wings(m, b, d, &put, fine);
    // Legs: walking, or out behind.
    if b.leg > 0.0 && !d.afloat {
        let going = smoothstep(0.05, 0.4, d.speed);
        for (s, turn) in [(-1.0f32, 0.0f32), (1.0, 0.5)] {
            let hip = put(-0.05 * long, -0.6 * thick, s * thick * 0.35);
            let toe = if d.fly > 0.5 {
                put(-half - b.leg * 0.75, -0.3 * thick, s * thick * 0.2)
            } else {
                let (x, y) = foot(d.stride + turn, 0.62, b.leg * 1.3, b.leg * 0.3);
                at.at(z * x * going, z * (y * going + 0.01), z * s * thick * 0.38)
            };
            let along = sub(toe, hip);
            let bent = scale(at.fwd, -0.10 * len(along) * (0.3 + going));
            let knee = add(add(hip, scale(along, 0.5)), bent);
            let r = z * (0.006 + 0.008 * b.leg);
            m.tube(hip, knee, r * 1.5, r, 5, b.leg_col);
            m.tube(knee, toe, r, r * 0.9, 5, b.leg_col);
            if d.fly < 0.5 && fine {
                for a in [-0.6f32, 0.0, 0.6] {
                    let (sa, ca) = a.sin_cos();
                    let l = z * (0.02 + 0.10 * b.leg);
                    let end = add(toe, add(scale(at.fwd, l * ca), scale(at.right, l * sa)));
                    m.tube(toe, end, r * 0.9, r * 0.4, 4, b.leg_col);
                }
            }
        }
    }
}

fn wings(m: &mut Mesh, b: &Bird, d: &Aloft, put: &dyn Fn(f32, f32, f32) -> V3, fine: bool) {
    let (long, thick) = b.body;
    let (span, broad, narrow) = b.wing;
    let open = d.fly.max(d.dance);
    if open < 0.35 {
        // Folded along the back, the dark tips crossed over the tail.
        for s in [-1.0f32, 1.0] {
            let p = |x: f32, y: f32, o: f32| put(x * long, y * thick, s * o * thick);
            let (a, e) = (p(0.32, 0.45, 0.72), p(-0.62, 0.42, 0.12));
            let (low, back) = (p(0.02, -0.38, 1.04), p(-0.40, -0.06, 0.74));
            let top = p(-0.08, 0.86, 0.50);
            sheet(m, a, low, top, a, b.coat, b.coat);
            sheet(m, top, low, back, e, b.coat, b.coat);
            sheet(m, back, e, p(-0.70, 0.18, 0.10), back, b.tips, b.tips);
        }
        return;
    }
    let grown = smoothstep(0.35, 0.9, open);
    let beat = d.beat * TAU;
    let rows = if fine { 5 } else { 3 };
    for s in [-1.0f32, 1.0] {
        // Out along the wing: the arm beats, the hand follows it.
        let (mut o, mut y) = (thick * 0.55, thick * 0.55);
        let mut last: Option<[V3; 3]> = None;
        for k in 0..=rows {
            let f = k as f32 / rows as f32;
            let swing = d.flap * (0.62 * (beat - 1.1 * f).sin() + 0.12) + 0.13 - 0.05 * f;
            let swing = swing * d.fly + (0.95 + 0.25 * (beat).sin() - 0.35 * f) * d.dance;
            if k > 0 {
                let step = span * grown / rows as f32;
                o += step * swing.cos();
                y += step * swing.sin();
            }
            // Broad at the arm, narrowing to the tip; swept back past the wrist.
            let chord = (broad + (narrow - broad) * f)
                * if k == rows {
                    if b.fingers {
                        0.9
                    } else {
                        0.35
                    }
                } else {
                    1.0
                };
            let sweep = 0.10 * span * (0.4 - (f - 0.4).abs()) - 0.12 * span * f * f;
            let twist = 0.30 * d.flap * (beat - 1.1 * f).cos() * d.fly;
            let x0 = 0.18 * long + sweep;
            let camber = 0.10 * chord;
            let row = [
                put(x0, y, s * o),
                put(x0 - 0.45 * chord, y + camber, s * o),
                put(x0 - chord, y + twist * chord * 0.6, s * o),
            ];
            if let Some(p) = last {
                let tip = k == rows || (rows == 5 && k == rows - 1 && b.fingers);
                // Dark along the back edge, and at the tips.
                let col = if tip { b.tips } else { b.coat };
                sheet(
                    m,
                    p[0],
                    row[0],
                    row[1],
                    p[1],
                    col,
                    if tip { b.tips } else { b.under },
                );
                sheet(
                    m,
                    p[1],
                    row[1],
                    row[2],
                    p[2],
                    if b.fingers { b.tips } else { col },
                    if b.fingers { b.tips } else { b.under },
                );
            }
            last = Some(row);
        }
        if b.fingers && fine {
            let Some(p) = last else { continue };
            let swing = d.flap * 0.62 * (beat - 1.3).sin() * d.fly + 0.22 + 0.6 * d.dance;
            for k in 0..5 {
                let f = k as f32 / 4.0;
                let from = lerp(p[0], p[2], f);
                let fan = 0.12 - 0.62 * f;
                let l = span * grown * (0.30 - 0.10 * (f - 0.35).abs());
                let (o1, y1) = (o + l * swing.cos() * fan.cos(), y + l * swing.sin());
                let x = 0.18 * long - 0.12 * span + l * fan.sin() - f * narrow * 0.9;
                let end = put(x, y1, s * o1);
                let w = scale(sub(p[2], p[0]), 0.13);
                sheet(m, from, end, end, add(from, w), b.tips, b.tips);
                m.tri(from, end, add(from, w), b.tips);
            }
        }
    }
}

// ---- what swims ------------------------------------------------------------------

/// A swimmer bent along the way it goes: `along(x)` is where the piece of it
/// `x` metres ahead of its middle is, up and forward from there.
pub fn swimmer(
    m: &mut Mesh,
    kind: Kind,
    along: &dyn Fn(f32) -> V3,
    right: V3,
    beat: f32,
    off: f32,
) {
    let whale = kind == Whale;
    let long = if whale { 13.0f32 } else { 2.5 };
    let girth = if whale { 1.55f32 } else { 0.25 };
    let sides = if off < 90.0 { 12 } else { 8 };
    let (back, side, belly): (V3, V3, V3) = if whale {
        (
            [0.030, 0.042, 0.060],
            [0.045, 0.060, 0.085],
            [0.42, 0.45, 0.48],
        )
    } else {
        ([0.06, 0.085, 0.125], [0.20, 0.25, 0.31], [0.70, 0.72, 0.74])
    };
    // (From tail to nose; how thick, and how deep under its line.)
    let outline: [[f32; 3]; 12] = if whale {
        [
            [-0.50, 0.10, 0.0],
            [-0.42, 0.18, 0.0],
            [-0.30, 0.40, 0.0],
            [-0.16, 0.74, 0.02],
            [0.0, 0.96, 0.05],
            [0.12, 1.0, 0.08],
            [0.22, 0.96, 0.10],
            [0.30, 0.84, 0.08],
            [0.38, 0.66, 0.04],
            [0.44, 0.48, 0.0],
            [0.48, 0.28, -0.04],
            [0.50, 0.05, -0.06],
        ]
    } else {
        [
            [-0.50, 0.10, 0.0],
            [-0.40, 0.24, 0.0],
            [-0.26, 0.55, 0.0],
            [-0.10, 0.88, 0.0],
            [0.04, 1.0, 0.0],
            [0.16, 0.96, 0.0],
            [0.27, 0.80, 0.0],
            [0.34, 0.66, 0.0],
            [0.39, 0.46, -0.05],
            [0.42, 0.24, -0.10],
            [0.47, 0.17, -0.12],
            [0.50, 0.05, -0.12],
        ]
    };
    m.mat = MAT_GLOSS;
    let wave = |x: f32| 0.10 * girth * 3.0 * (0.5 - x).powi(2) * (beat * TAU + x * 3.0).sin();
    let frame = |x: f32| {
        let (a, b) = (along((x - 0.02) * long), along((x + 0.02) * long));
        let f = norm(sub(b, a));
        let up = norm(cross(right, f));
        (add(along(x * long), scale(up, wave(x))), f, up)
    };
    let rings: Vec<Ring> = outline
        .iter()
        .map(|&[x, r, sink]| {
            let (c, _, up) = frame(x);
            Ring {
                c: add(c, scale(up, -sink * girth)),
                up,
                right,
                top: r * girth * 0.92,
                under: r * girth,
                wide: r * girth * if whale { 0.95 } else { 0.85 },
            }
        })
        .collect();
    skin(m, &rings, sides, |i, high| {
        let upper = mix(side, back, (high - 0.1) * 2.2);
        // (A whale's throat is pale with dark folds.)
        let under = if whale && i > 4 && (high * 24.0).sin() > 0.2 {
            scale(belly, 0.6)
        } else {
            belly
        };
        mix(upper, under, (-high - 0.25) * 2.6)
    });
    let fin = |m: &mut Mesh, x: f32, pts: [[f32; 3]; 4], under: V3| {
        let (c, f, up) = frame(x);
        let p = pts.map(|q| {
            let g = scale(q, girth);
            add(
                add(c, scale(f, g[0])),
                add(scale(up, g[1]), scale(right, g[2])),
            )
        });
        sheet(m, p[0], p[1], p[2], p[3], back, under);
    };
    // Flukes, the fin on its back, and the flippers.
    for s in [-1.0f32, 1.0] {
        let k = if whale { 1.0 } else { 1.15 };
        fin(
            m,
            -0.49,
            [
                [0.35, 0.0, 0.0],
                [-0.1, 0.0, s * 0.55 * k],
                [-0.62, 0.0, s * 1.1 * k],
                [-0.32, 0.0, 0.0],
            ],
            if whale { belly } else { back },
        );
        let (len_, out) = if whale {
            (1.9f32, 1.25f32)
        } else {
            (0.95, 0.85)
        };
        fin(
            m,
            0.24,
            [
                [0.25, -0.35, s * 0.8],
                [-0.10, -0.55, s * (0.8 + out * 0.6)],
                [-len_ * 0.6, -0.75, s * (0.8 + out)],
                [-0.30, -0.40, s * 0.8],
            ],
            if whale { grey(0.6) } else { side },
        );
    }
    let (tall, x) = if whale {
        (0.32f32, -0.14f32)
    } else {
        (1.15, -0.02)
    };
    fin(
        m,
        x,
        [
            [0.42, 0.75, 0.0],
            [-0.25, 0.8 + tall * 0.75, 0.0],
            [-0.55, 0.8 + tall, 0.0],
            [-0.40, 0.75, 0.0],
        ],
        back,
    );
    for s in [-1.0f32, 1.0] {
        let (c, f, up) = frame(if whale { 0.36 } else { 0.375 });
        let r = if whale { 0.62 } else { 0.50 } * girth;
        let p = add(
            add(c, scale(f, 0.0)),
            add(scale(up, -0.05 * girth), scale(right, s * r * 0.98)),
        );
        let big = if whale { 0.07 } else { 0.022 };
        m.ellipsoid_in(p, [f, up, right], [big; 3], 4, 6, EYE);
    }
    m.mat = MAT_MATT;
}

/// Water thrown up at `p`: a ring of drops, `age` from 0 to 1, `size` metres
/// across.
pub fn splash(m: &mut Mesh, p: V3, size: f32, age: f32, seed: f32) {
    if !(0.0..1.0).contains(&age) {
        return;
    }
    m.mat = MAT_GLOSS;
    let n = 22;
    for k in 0..n {
        let u = (k as f32 * 0.618 + seed).fract();
        let w = (k as f32 * 0.377 + seed * 3.1).fract();
        let (s, c) = (k as f32 / n as f32 * TAU + u).sin_cos();
        let out = size * (0.18 + 0.5 * age * (0.4 + 0.6 * u));
        let high = size * (0.9 + 1.1 * w) * age * (1.0 - age) * 1.9;
        let q = add(p, [out * s, high, out * c]);
        let r = 0.028 * size * (1.0 - age * 0.7) * (0.6 + 0.8 * w);
        drop(m, q, r, [0.75, 0.82, 0.88]);
    }
    // The ring that goes out over the water.
    m.mat = MAT_MATT;
    let ring = |a: f32, r: f32| {
        let (s, c) = a.sin_cos();
        add(p, [r * s, 0.03, r * c])
    };
    let (r, w) = (size * (0.25 + 0.95 * age), size * 0.10 * (1.0 - age));
    for k in 0..20 {
        let (a, b) = (k as f32 / 20.0 * TAU, (k + 1) as f32 / 20.0 * TAU);
        for v in [
            ring(a, r),
            ring(b, r),
            ring(b, r + w),
            ring(a, r),
            ring(b, r + w),
            ring(a, r + w),
        ] {
            m.push(v, [0.0, 1.0, 0.0], [0.55, 0.63, 0.70]);
        }
    }
}

fn drop(m: &mut Mesh, p: V3, r: f32, c: V3) {
    let v = [[r, 0.0, 0.0], [0.0, 0.0, r], [-r, 0.0, 0.0], [0.0, 0.0, -r]];
    for k in 0..4 {
        let (a, b) = (add(p, v[k]), add(p, v[(k + 1) % 4]));
        m.tri(a, add(p, [0.0, r * 1.4, 0.0]), b, c);
        m.tri(b, add(p, [0.0, -r * 1.4, 0.0]), a, c);
    }
}

/// A whale's breath, standing over the water: `age` from 0 to 1.
pub fn spout(m: &mut Mesh, p: V3, age: f32) {
    m.mat = MAT_GLOSS;
    let full = smoothstep(0.0, 0.18, age) * (1.0 - smoothstep(0.55, 1.0, age));
    for k in 0..46 {
        let u = (k as f32 * 0.618).fract();
        let w = (k as f32 * 0.381 + 0.2).fract();
        let up = (u + age * 0.55).min(1.2);
        let (s, c) = (k as f32 * 2.4).sin_cos();
        let out = (0.10 + 0.75 * up * up) * w;
        let q = add(p, [out * s, 5.2 * up * smoothstep(0.0, 0.3, age), out * c]);
        drop(m, q, 0.085 * full * (0.5 + w), [0.80, 0.86, 0.92]);
    }
    m.mat = MAT_MATT;
}

/// Small lights that rise off a creature that has taken to you.
pub fn glad(m: &mut Mesh, p: V3, size: f32, age: f32) {
    m.mat = MAT_LAMP;
    for k in 0..9 {
        let u = (k as f32 * 0.618).fract();
        let late = age * 1.5 - 0.5 * u;
        if !(0.0..1.0).contains(&late) {
            continue;
        }
        let (s, c) = (k as f32 * 2.4 + late * 1.4).sin_cos();
        let out = size * (0.35 + 0.25 * u);
        let q = add(p, [out * s, size * (0.5 + 1.3 * late), out * c]);
        drop(m, q, 0.022 * (1.0 - late), [3.4, 1.7, 0.5]);
    }
    m.mat = MAT_MATT;
}

/// How big round a creature is, for the marks over it and where it is
/// touched (m).
pub fn tall(kind: Kind) -> f32 {
    match kind {
        Hare | WhiteHare | Marmot | Otter => 0.35,
        Fox | WhiteFox | Gull | Owl => 0.5,
        Swan => 0.9,
        Eagle => 0.7,
        Fallow | Sika | Chamois | Heron => 1.2,
        Flamingo | Crane => 1.4,
        Dolphin => 1.0,
        Whale => 2.5,
    }
}

/// A leaping fish along `line`, from its nose to its tail.
pub fn fish(m: &mut Mesh, line: &[V3], r: f32, t: f32) {
    m.mat = MAT_GLOSS;
    let (back, belly) = ([0.16, 0.19, 0.14], [0.62, 0.62, 0.56]);
    let thick = [0.25, 0.85, 1.0, 0.62, 0.2];
    let n = line.len().min(thick.len());
    let along = norm(sub(line[0], line[n - 1]));
    let right = norm(cross(along, [0.0, 1.0, 0.0]));
    let up = cross(right, along);
    let rings: Vec<Ring> = (0..n)
        .map(|k| Ring {
            c: add(
                line[k],
                scale(right, 0.35 * r * k as f32 * (t * 38.0).sin()),
            ),
            up,
            right,
            top: r * thick[k] * 1.25,
            under: r * thick[k] * 1.25,
            wide: r * thick[k] * 0.62,
        })
        .collect();
    skin(m, &rings, 6, |_, high| mix(belly, back, high + 0.4));
    let (end, back_from) = (rings[n - 1].c, scale(along, -2.4 * r));
    let (a, b) = (
        add(add(end, back_from), scale(up, 1.9 * r)),
        add(add(end, back_from), scale(up, -1.9 * r)),
    );
    sheet(m, end, a, add(end, scale(back_from, 0.55)), b, back, back);
    m.mat = MAT_MATT;
}

/// How far a beast reaches to each side and from its middle to its ends (m).
pub fn broad(kind: Kind) -> (f32, f32) {
    beast_of(kind).map_or((0.2, 0.2), |b| (b.trunk[2][4] * 1.5, b.trunk[5][0] * 1.05))
}
