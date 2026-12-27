//! How the horse moves: its bones, worked out from how fast it goes and how
//! far through its stride it is. It walks in four beats, trots in two,
//! canters in three and gallops in four with all its feet off the ground
//! between; each foot is set down and stays where it was put until it leaves
//! the ground again.
//!
//! Everything is in the horse's own terms (x forward, y up, z right, the
//! ground under its rider at the origin), as `tools/figures/horse.py` models
//! it, until [`Stance::bones`] sets it in the world.

use super::bones::*;
use super::math::*;
use std::f32::consts::{PI, TAU};

/// What the horse is doing.
#[derive(Debug, Clone, Copy, Default)]
pub struct Moves {
    /// Metres a second, along the ground.
    pub speed: f32,
    /// How far through a stride (of all four feet) it is, 0 to 1.
    pub stride: f32,
    /// Turning, radians a second, right positive.
    pub turning: f32,
    /// In the air, 0 to 1, and how steeply up (or down) it goes there.
    pub air: f32,
    pub climb: f32,
    /// Its legs giving after a landing.
    pub crouch: f32,
    /// Its head down to graze, 0 to 1.
    pub graze: f32,
    /// Frightened, or listening: head up, ears about.
    pub alarm: f32,
    /// Its head turned (radians, right positive), and held low to someone's
    /// hand, 0 to 1.
    pub gaze: f32,
    pub dip: f32,
    /// Shaking its mane out, scraping with a fore foot, and standing with a
    /// hind foot tipped, each 0 to 1.
    pub shake: f32,
    pub paw: f32,
    pub rest: f32,
    /// Up on its hind legs, and sat back on them to stop, 0 to 1.
    pub rear: f32,
    pub brace: f32,
    pub time: f32,
}

/// The horse in a pose: where each of its bones has gone from where it was
/// modelled, still in its own terms.
pub struct Stance {
    pub bones: [M4; BONES],
}

const ACROSS: V3 = [0.0, 0.0, 1.0];
const ONE: M4 = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// Turned by `a` radians about the line through `at` along `axis` (forward
/// over up, about [`ACROSS`]: nose up).
fn turned(at: V3, axis: V3, a: f32) -> M4 {
    let (s, c) = a.sin_cos();
    let [x, y, z] = norm(axis);
    let t = 1.0 - c;
    let r = [
        [t * x * x + c, t * x * y + s * z, t * x * z - s * y],
        [t * x * y - s * z, t * y * y + c, t * y * z + s * x],
        [t * x * z + s * y, t * y * z - s * x, t * z * z + c],
    ];
    let o = |k: usize| at[k] - r[0][k] * at[0] - r[1][k] * at[1] - r[2][k] * at[2];
    [
        r[0][0],
        r[0][1],
        r[0][2],
        0.0,
        r[1][0],
        r[1][1],
        r[1][2],
        0.0,
        r[2][0],
        r[2][1],
        r[2][2],
        0.0,
        o(0),
        o(1),
        o(2),
        1.0,
    ]
}

fn moved(by: V3) -> M4 {
    let mut m = ONE;
    m[12..15].copy_from_slice(&by);
    m
}

pub fn carried(m: &M4, p: V3) -> V3 {
    let q = transform(m, [p[0], p[1], p[2], 1.0]);
    [q[0], q[1], q[2]]
}

fn way(m: &M4, d: V3) -> V3 {
    let q = transform(m, [d[0], d[1], d[2], 0.0]);
    [q[0], q[1], q[2]]
}

/// The frame of a bone from `a` to `b`, its side kept near `side`.
fn axes(a: V3, b: V3, side: V3) -> M4 {
    let x = norm(sub(b, a));
    let z = norm(sub(side, scale(x, dot(side, x))));
    let y = cross(z, x);
    [
        x[0], x[1], x[2], 0.0, y[0], y[1], y[2], 0.0, z[0], z[1], z[2], 0.0, a[0], a[1], a[2], 1.0,
    ]
}

/// The way back from a frame [`axes`] gives.
fn back(m: &M4) -> M4 {
    let [x, y, z, o] = [0, 4, 8, 12].map(|k| [m[k], m[k + 1], m[k + 2]]);
    [
        x[0],
        y[0],
        z[0],
        0.0,
        x[1],
        y[1],
        z[1],
        0.0,
        x[2],
        y[2],
        z[2],
        0.0,
        -dot(x, o),
        -dot(y, o),
        -dot(z, o),
        1.0,
    ]
}

/// The bone modelled along `REST[k]` laid from `a` to `b`.
fn laid(k: usize, a: V3, b: V3, side: V3) -> M4 {
    let [ra, rb] = REST[k];
    mul(&axes(a, b, side), &back(&axes(ra, rb, ACROSS)))
}

/// Two bones from `a` to `c`, bending towards `hint`: the joint between.
fn joint(a: V3, c: V3, l1: f32, l2: f32, hint: V3) -> V3 {
    let ac = sub(c, a);
    let far = len(ac).max(1e-4);
    let d = far.clamp((l1 - l2).abs() + 0.01, (l1 + l2) * 0.999);
    let dir = scale(ac, 1.0 / far);
    let x = (d * d + l1 * l1 - l2 * l2) / (2.0 * d);
    let h = (l1 * l1 - x * x).max(0.0).sqrt();
    let to = norm(sub(hint, scale(dir, dot(hint, dir))));
    add(add(a, scale(dir, x)), scale(to, h))
}

fn long(k: usize) -> f32 {
    len(sub(REST[k][1], REST[k][0]))
}

// --- the gaits ---------------------------------------------------------------

/// Right fore, left fore, right hind, left hind.
const LEGS: usize = 4;

/// How a gait goes at a speed: when each foot comes down (shares of a
/// stride), how high feet are lifted, and how the back moves.
#[derive(Clone, Copy)]
struct Gait {
    at: f32,
    down: [f32; LEGS],
    /// Metres covered in a stride.
    stride: f32,
    /// Metres a foot stays down for, of the ground passing under.
    hold: f32,
    lift: f32,
    /// The back rising and falling: once a stride, and twice.
    once: f32,
    twice: f32,
    /// Rocking nose up and down, once a stride, and the quarters under it.
    rock: f32,
    tuck: f32,
    /// How far the neck is stretched out and down.
    reach: f32,
}

const GAITS: [Gait; 5] = [
    // (The walk at a crawl, then the walk.)
    Gait {
        at: 0.3,
        down: [0.75, 0.25, 0.5, 0.0],
        stride: 0.75,
        hold: 0.52,
        lift: 0.06,
        once: 0.0,
        twice: 0.004,
        rock: 0.0,
        tuck: 0.0,
        reach: 0.08,
    },
    Gait {
        at: 1.8,
        down: [0.75, 0.25, 0.5, 0.0],
        stride: 1.75,
        hold: 1.08,
        lift: 0.11,
        once: 0.0,
        twice: 0.014,
        rock: 0.0,
        tuck: 0.0,
        reach: 0.16,
    },
    Gait {
        at: 4.5,
        down: [1.0, 0.5, 0.5, 0.0],
        stride: 2.9,
        hold: 1.02,
        lift: 0.21,
        once: 0.0,
        twice: 0.042,
        rock: 0.0,
        tuck: 0.0,
        reach: 0.0,
    },
    Gait {
        at: 9.5,
        down: [0.62, 0.32, 0.29, 0.0],
        stride: 4.6,
        hold: 1.10,
        lift: 0.30,
        once: 0.060,
        twice: 0.0,
        rock: 0.085,
        tuck: 0.17,
        reach: 0.22,
    },
    Gait {
        at: 16.0,
        down: [0.60, 0.46, 0.13, 0.0],
        stride: 6.5,
        hold: 1.20,
        lift: 0.36,
        once: 0.055,
        twice: 0.0,
        rock: 0.075,
        tuck: 0.24,
        reach: 0.52,
    },
];

/// Which gait it goes in at a speed: 1 the walk, 2 the trot, 3 the canter, 4
/// the gallop, and between them as it changes from one to the next.
fn which(speed: f32) -> f32 {
    smoothstep(0.3, 1.6, speed)
        + smoothstep(2.3, 3.2, speed)
        + smoothstep(5.6, 7.0, speed)
        + smoothstep(10.8, 13.8, speed)
}

fn gait(speed: f32) -> Gait {
    let w = which(speed);
    let k = (w.floor() as usize).min(GAITS.len() - 2);
    let t = w - k as f32;
    let (a, b) = (&GAITS[k], &GAITS[k + 1]);
    let f = |x: f32, y: f32| x + (y - x) * t;
    Gait {
        at: f(a.at, b.at),
        down: std::array::from_fn(|i| f(a.down[i], b.down[i])),
        stride: f(a.stride, b.stride),
        hold: f(a.hold, b.hold),
        lift: f(a.lift, b.lift),
        once: f(a.once, b.once),
        twice: f(a.twice, b.twice),
        rock: f(a.rock, b.rock),
        tuck: f(a.tuck, b.tuck),
        reach: f(a.reach, b.reach),
    }
}

/// Metres covered in one stride at `speed`: longer the faster it goes, and
/// quicker too.
pub fn stride(speed: f32) -> f32 {
    let g = gait(speed);
    g.stride * (speed.max(0.2) / g.at).powf(0.55)
}

/// The feet that come down as the stride goes on from `a` to `b` (0 right
/// fore, 1 left fore, 2 right hind, 3 left hind).
pub fn footfalls(speed: f32, a: f32, b: f32) -> impl Iterator<Item = usize> {
    let g = gait(speed);
    let gone = (b - a).rem_euclid(1.0);
    (0..LEGS).filter(move |&k| {
        let to = (g.down[k] - a).rem_euclid(1.0);
        to > 0.0 && to <= gone
    })
}

/// Which gait it is in, for the words and sounds of it.
pub fn gait_name(speed: f32) -> &'static str {
    match speed {
        s if s < 0.3 => "stand",
        s if s < 2.7 => "walk",
        s if s < 6.2 => "trot",
        s if s < 12.0 => "canter",
        _ => "gallop",
    }
}

// --- posing --------------------------------------------------------------------

/// A foot on its way: how far ahead of its place it is, how high, and how
/// folded its leg.
#[derive(Clone, Copy, Default)]
struct Foot {
    x: f32,
    y: f32,
    fold: f32,
    /// Heel up as it leaves the ground, toe up as it comes to it.
    roll: f32,
}

impl Foot {
    fn mix(self, b: Foot, t: f32) -> Foot {
        let f = |x: f32, y: f32| x + (y - x) * t;
        Foot {
            x: f(self.x, b.x),
            y: f(self.y, b.y),
            fold: f(self.fold, b.fold),
            roll: f(self.roll, b.roll),
        }
    }
}

fn foot(g: &Gait, long: f32, k: usize, stride: f32, go: f32) -> Foot {
    let u = (stride - g.down[k]).rem_euclid(1.0);
    let hold = g.hold.min(long * 0.72);
    let down = (hold / long).clamp(0.05, 0.72);
    // (Hind feet come further under than they go out behind.)
    let mid = if k < 2 { -0.03 } else { 0.07 };
    let mut f = if u < down {
        let v = u / down;
        Foot {
            x: mid + hold * (0.5 - v),
            y: 0.0,
            fold: 0.0,
            roll: 0.55 * smoothstep(0.72, 1.0, v),
        }
    } else {
        let v = (u - down) / (1.0 - down);
        // Off the ground it goes on back a little, comes through, reaches
        // past where it will land and is drawn back to meet it.
        let s = smoothstep(0.0, 0.90, v);
        let over = 0.10 * hold * ((PI * v).sin() * (2.0 * v - 1.0));
        let high = (PI * v.powf(0.80)).sin().max(0.0);
        Foot {
            x: mid + hold * (s - 0.5) + over,
            y: g.lift * high * if k < 2 { 1.0 } else { 0.78 },
            fold: (PI * v.powf(0.72)).sin().max(0.0).powf(0.8),
            roll: 0.55 * (1.0 - smoothstep(0.0, 0.3, v)) - 0.20 * smoothstep(0.6, 0.95, v),
        }
    };
    f.x *= go;
    f.y *= go;
    f.fold *= go * (g.lift / 0.36).min(1.0).powf(0.6);
    f.roll *= go;
    f
}

/// The pastern's lie from the fetlock, sloped as it stands and turned heel
/// up by `roll`; `fold` curls it back behind the cannon's own line.
fn pastern(rest: V3, cannon: V3, roll: f32, fold: f32) -> V3 {
    let turn = |v: V3, a: f32| {
        let (s, c) = a.sin_cos();
        [v[0] * c + v[1] * s, v[1] * c - v[0] * s, v[2]]
    };
    let flat = turn(rest, roll);
    let curled = scale(turn(norm(cannon), 0.75), len(rest));
    scale(norm(lerp(flat, curled, fold)), len(rest))
}

impl Stance {
    pub fn new(m: &Moves) -> Stance {
        let g = gait(m.speed);
        let long_ = stride(m.speed);
        let go = smoothstep(0.05, 0.6, m.speed) * (1.0 - m.air);
        let p = m.stride;
        let wave = |k: f32, at: f32| (TAU * k * (p - at)).cos() * go;
        let breath = (m.time * 1.5).sin();
        let still = 1.0 - smoothstep(0.05, 0.8, m.speed);
        let mut b = [ONE; BONES];

        // --- the back ---
        let up = g.once * wave(1.0, 0.90) + g.twice * wave(2.0, -0.06) - 0.17 * m.crouch
            + 0.002 * breath * still;
        // (In the air it follows the line it flies.)
        let fly = m.climb.clamp(-0.5, 0.6) * 0.75 * m.air;
        let rock = g.rock * wave(1.0, 0.04) + fly + 0.13 * m.brace;
        let low = 0.030 * smoothstep(6.0, 15.0, m.speed);
        let middle = [-0.05, 1.15, 0.0];
        let sway = (m.time * 0.5).sin() * 0.008 * still;
        let whole = mul(
            &moved([0.0, up - low, sway + 0.5 * g.twice * wave(1.0, 0.1)]),
            &turned(middle, ACROSS, rock),
        );
        // Rearing, it goes up about its hips, which sink a little under it.
        let whole = mul(
            &moved([-0.10 * m.rear, -0.13 * m.rear - 0.07 * m.brace, 0.0]),
            &mul(&turned([-0.62, 1.12, 0.0], ACROSS, 0.72 * m.rear), &whole),
        );
        let bend = (m.turning * 0.16).clamp(-0.22, 0.22);
        b[CHEST] = whole;
        b[LOIN] = whole;
        // The quarters swing under as the hind feet come forward.
        let tuck =
            g.tuck * wave(1.0, 0.88) * 0.55 - 0.16 * m.air * (1.0 - m.climb.abs()) + 0.30 * m.brace;
        b[LOIN] = mul(&b[LOIN], &turned(REST[CHEST][0], ACROSS, tuck * 0.4));
        b[CROUP] = mul(
            &b[LOIN],
            &mul(
                &turned(REST[CROUP][0], ACROSS, tuck * 0.6),
                &mul(
                    &turned(REST[CROUP][0], [0.0, 1.0, 0.0], -bend * 0.5),
                    // (The hip drops over the foot it rests.)
                    &turned(REST[CROUP][0], [1.0, 0.0, 0.0], -0.045 * m.rest),
                ),
            ),
        );

        // --- the neck and head ---
        // It counters the back's rocking, nods as it walks, and stretches
        // out at the gallop.
        let nod = 0.050 * wave(2.0, 0.12) * (1.0 - smoothstep(2.4, 3.4, m.speed))
            - 0.75 * g.rock * wave(1.0, 0.04);
        let look = 0.05 * (m.time * 0.37).sin() * still + 0.03 * (m.time * 0.83).sin() * still;
        let carry = -g.reach + 0.16 * m.alarm + 0.03 * (m.time * 0.31).sin() * still - fly * 0.7
            + nod
            + 0.34 * m.brace
            - 0.50 * m.rear;
        let down = m.graze.max(0.40 * m.dip);
        let chew = m.graze * (m.time * 5.0).sin() * 0.02;
        let toss = 0.34 * m.shake * (m.time * 21.0).sin();
        let mut on = b[CHEST];
        for (k, share, low, turn) in [
            (NECK_1, 0.45, -1.05, 0.9),
            (NECK_2, 0.30, -0.42, 0.9),
            (NECK_3, 0.25, -0.10, 0.7),
            (HEAD, -0.72, 0.42, 0.4),
        ] {
            let at = REST[k][0];
            let a = carry * share * (1.0 - down) + low * down + if k == HEAD { chew } else { 0.0 };
            let yaw = -(bend + look * (1.0 - down) + m.gaze / 2.9) * turn;
            let roll = toss
                * match k {
                    NECK_1 => 0.15,
                    NECK_2 => 0.35,
                    _ => 0.6,
                };
            on = mul(
                &on,
                &mul(
                    &mul(&turned(at, ACROSS, a), &turned(at, [0.0, 1.0, 0.0], yaw)),
                    &turned(at, sub(REST[k][1], at), roll),
                ),
            );
            b[k] = on;
        }
        for (k, side) in [(EAR_R, 1.0f32), (EAR_L, -1.0)] {
            // Pricked as it goes, back a little at the gallop, each
            // flicking round at its own times.
            let t = m.time * 0.9 + side * 1.7;
            let flick = ((t.fract() - 0.5) * 14.0).clamp(-PI, PI).cos().max(0.0)
                * if (t.floor() * 0.37).fract() > 0.55 {
                    1.0
                } else {
                    0.0
                };
            let lay = 0.55 * smoothstep(9.0, 16.0, m.speed) - 0.12 * m.alarm;
            let at = REST[k][0];
            b[k] = mul(
                &b[HEAD],
                &mul(
                    &turned(at, ACROSS, 0.25 + lay),
                    &turned(at, sub(REST[k][1], at), -side * (0.5 * flick + 0.5 * lay)),
                ),
            );
        }

        // --- the tail ---
        // Out behind with the wind of going, swinging and swishing.
        let stream = 1.05 * smoothstep(2.5, 15.0, m.speed) + 0.35 * m.air;
        let swish = {
            let t = (m.time * 0.21).fract();
            (t * 40.0).sin() * (1.0 - smoothstep(0.0, 0.25, t)) * still
        };
        let mut on = b[CROUP];
        for (i, k) in [TAIL_1, TAIL_2, TAIL_3, TAIL_4].into_iter().enumerate() {
            let f = i as f32;
            let at = REST[k][0];
            let wag = (m.time * (2.0 + 0.35 * m.speed) - 0.9 * f).sin();
            let lift = [0.55, 0.38, 0.10, -0.10][i] * stream
                + 0.05 * wag * stream
                + 0.10 * wave(1.0, 0.1 + 0.09 * f) * g.rock / 0.08;
            let side = 0.05 * (m.time * 1.3 - 0.8 * f).sin()
                + swish * [0.25, 0.4, 0.35, 0.3][i]
                + bend * 0.7
                + 0.07 * wag * stream;
            on = mul(
                &on,
                &mul(
                    &turned(at, ACROSS, -lift),
                    &turned(at, [1.0, 0.0, 0.0], side),
                ),
            );
            b[k] = on;
        }

        // --- the legs ---
        for k in 0..LEGS {
            let mut f = foot(&g, long_, k, p, go);
            // Leaping: the fore legs folded up under the chest, then reaching
            // for the ground; the hind legs left behind, then gathered in.
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let rising = smoothstep(-0.35, 0.25, m.climb);
            let leap = if k < 2 {
                let (over, land) = (
                    Foot {
                        x: 0.30 + 0.05 * side,
                        y: 0.42,
                        fold: 1.0,
                        roll: 0.3,
                    },
                    Foot {
                        x: 0.42 + 0.07 * side,
                        y: 0.10,
                        fold: 0.05,
                        roll: -0.1,
                    },
                );
                land.mix(over, rising)
            } else {
                let (off, over) = (
                    Foot {
                        x: -0.52 + 0.04 * side,
                        y: 0.10,
                        fold: 0.35,
                        roll: 1.1,
                    },
                    Foot {
                        x: -0.10 + 0.05 * side,
                        y: 0.36,
                        fold: 0.9,
                        roll: 0.6,
                    },
                );
                over.mix(off, rising)
            };
            f = f.mix(leap, m.air);
            if k < 2 {
                // One fore foot forward to graze.
                f.x += m.graze * if k == 0 { 0.26 } else { -0.10 };
                f.x += 0.16 * m.brace;
                if k == 0 && m.paw > 0.0 {
                    // Lifted, put down out in front, and drawn back.
                    let u = (m.time * 1.15).fract();
                    let (up, on) = (smoothstep(0.0, 0.4, u), smoothstep(0.45, 0.95, u));
                    let lift = (PI * (u / 0.45).min(1.0)).sin();
                    let scrape = Foot {
                        x: 0.30 * up - 0.42 * on,
                        y: 0.20 * lift,
                        fold: 0.55 * lift,
                        roll: 0.5 * on,
                    };
                    f = f.mix(scrape, m.paw);
                }
                // Up in front, striking out at the air.
                let strike = (m.time * 9.0 + 2.2 * k as f32).sin();
                let up = Foot {
                    x: -0.08 + 0.12 * strike,
                    y: 0.92 + 0.14 * strike,
                    fold: 0.62 - 0.25 * strike,
                    roll: 0.5,
                };
                f = f.mix(up, m.rear);
                fore_leg(&mut b, k, &f);
            } else {
                f.x += 0.34 * m.brace + 0.10 * m.rear;
                if k == 3 {
                    let tipped = Foot {
                        x: 0.06,
                        y: 0.015,
                        fold: 0.10,
                        roll: 0.62,
                    };
                    f = f.mix(tipped, m.rest);
                }
                hind_leg(&mut b, k - 2, &f);
            }
        }
        Stance { bones: b }
    }

    /// Where a point of the horse, given as it was modelled, is now: on the
    /// bone `k`, in the horse's own terms.
    pub fn at(&self, k: usize, p: V3) -> V3 {
        carried(&self.bones[k], p)
    }

    pub fn dir(&self, k: usize, d: V3) -> V3 {
        way(&self.bones[k], d)
    }

    /// Its bones in the world, the horse standing as `on` has it (its own
    /// forward, up, right and place, as a matrix's columns).
    pub fn set(&self, on: &M4) -> Vec<M4> {
        self.bones.iter().map(|b| mul(on, b)).collect()
    }
}

fn fore_leg(b: &mut [M4; BONES], k: usize, f: &Foot) {
    let [blade, arm, fore, cannon, past, hoof] =
        [BLADE_R, ARM_R, FORE_R, CANNON_R, PASTERN_R, HOOF_R].map(|r| r + k * (BLADE_L - BLADE_R));
    let on = b[CHEST];
    let side = way(&on, ACROSS);
    // (The blade slides on the ribs, so the reach begins there.)
    let ahead = (f.x / 0.55).clamp(-1.3, 1.3);
    let top = carried(&on, REST[blade][0]);
    let slid = mul(
        &on,
        &turned(REST[blade][0], ACROSS, 0.17 * ahead + 0.10 * f.fold),
    );
    let shoulder = carried(&slid, REST[arm][0]);
    let rest = sub(REST[past][1], REST[past][0]);
    let stand = REST[hoof][0];
    // The hoof, then the fetlock over it.
    let upright = pastern(rest, [0.0, -1.0, 0.0], f.roll, 0.0);
    let heel = (f.roll.max(0.0).sin()) * 0.075;
    let set = [stand[0] + f.x, stand[1] + f.y + heel, stand[2]];
    let fetlock = sub(set, upright);
    // Straight down from the elbow while it carries weight; as it folds the
    // elbow goes where the arm swings and the knee gives.
    let (l_arm, l_fore, l_cannon) = (long(arm), long(fore), long(cannon));
    let stood = joint(
        shoulder,
        fetlock,
        l_arm,
        (l_fore + l_cannon) * 0.9985,
        way(&on, [-1.0, 0.1, 0.0]),
    );
    let swung = carried(
        &mul(
            &slid,
            &turned(REST[arm][0], ACROSS, 0.38 * ahead + 0.30 * f.fold),
        ),
        REST[arm][1],
    );
    let bend = smoothstep(0.0, 0.5, f.fold);
    let elbow = {
        let e = lerp(stood, swung, bend);
        add(shoulder, scale(norm(sub(e, shoulder)), l_arm))
    };
    // The fetlock is drawn up under as the leg folds.
    let fetlock = lerp(
        fetlock,
        [
            fetlock[0] - 0.10 * f.fold,
            fetlock[1] + 0.10 * f.fold,
            fetlock[2],
        ],
        f.fold,
    );
    let knee = joint(elbow, fetlock, l_fore, l_cannon, way(&on, [1.0, 0.15, 0.0]));
    let fet = add(knee, scale(norm(sub(fetlock, knee)), l_cannon));
    let lie = pastern(rest, sub(fet, knee), f.roll, f.fold);
    b[blade] = laid(blade, top, shoulder, side);
    b[arm] = laid(arm, shoulder, elbow, side);
    b[fore] = laid(fore, elbow, knee, side);
    b[cannon] = laid(cannon, knee, fet, side);
    let coronet = add(fet, lie);
    b[past] = laid(past, fet, coronet, side);
    b[hoof] = hoof_on(hoof, rest, lie, coronet, f, side);
}

/// The hoof goes on from the pastern: flat on the ground while it stands,
/// turned with the pastern as it is lifted.
fn hoof_on(k: usize, rest: V3, lie: V3, at: V3, f: &Foot, side: V3) -> M4 {
    let angle = |v: V3| v[0].atan2(-v[1]);
    let a = angle(lie) - angle(rest);
    let a = a * 1.15 * smoothstep(0.0, 0.05, f.roll.abs() + f.fold + f.y);
    let toe = sub(REST[k][1], REST[k][0]);
    let (s, c) = a.sin_cos();
    let toe = [toe[0] * c - toe[1] * s, toe[1] * c + toe[0] * s, toe[2]];
    laid(k, at, add(at, toe), side)
}

fn hind_leg(b: &mut [M4; BONES], k: usize, f: &Foot) {
    let [thigh, gaskin, shank, past, hoof] =
        [THIGH_R, GASKIN_R, SHANK_R, HIND_PASTERN_R, HIND_HOOF_R]
            .map(|r| r + k * (THIGH_L - THIGH_R));
    let on = b[CROUP];
    let side = way(&on, ACROSS);
    let hip = carried(&on, REST[thigh][0]);
    let rest = sub(REST[past][1], REST[past][0]);
    let stand = REST[hoof][0];
    let upright = pastern(rest, [0.0, -1.0, 0.0], f.roll, 0.0);
    let heel = (f.roll.max(0.0).sin()) * 0.075;
    let set = [stand[0] + f.x, stand[1] + f.y + heel, stand[2]];
    let fetlock = sub(set, upright);
    let fetlock = add(
        fetlock,
        [-0.05 * f.fold * f.fold, 0.09 * f.fold * f.fold, 0.0],
    );
    let (l_gaskin, l_shank) = (long(gaskin), long(shank));
    let hint = way(&on, [-1.0, 0.1, 0.0]);
    // The stifle and the hock can only open and close together: the thigh
    // is swung to where they agree.
    let angle = |a: V3, m: V3, c: V3| {
        dot(norm(sub(a, m)), norm(sub(c, m)))
            .clamp(-1.0, 1.0)
            .acos()
    };
    let r = |k: usize, e: usize| REST[k][e];
    let usual = angle(r(thigh, 0), r(gaskin, 0), r(gaskin, 1))
        - angle(r(gaskin, 0), r(shank, 0), r(shank, 1));
    let solve = |a: f32| {
        let stifle = carried(
            &mul(&on, &turned(REST[thigh][0], ACROSS, a)),
            REST[thigh][1],
        );
        let far = len(sub(fetlock, stifle));
        let hock = joint(stifle, fetlock, l_gaskin, l_shank, hint);
        let off = angle(hip, stifle, hock) - angle(stifle, hock, fetlock) - usual;
        // (Too far to reach is worse than anything.)
        let over = (far - (l_gaskin + l_shank) * 0.985).max(0.0);
        (off.abs() + 30.0 * over + 0.05 * a.abs(), stifle, hock)
    };
    let mut best = (f32::MAX, 0.0);
    for i in 0..=16 {
        let a = -0.75 + 0.11 * i as f32;
        let e = solve(a).0;
        if e < best.0 {
            best = (e, a);
        }
    }
    let mut step = 0.055;
    for _ in 0..7 {
        for a in [best.1 - step, best.1 + step] {
            let e = solve(a).0;
            if e < best.0 {
                best = (e, a);
            }
        }
        step *= 0.55;
    }
    let (_, stifle, hock) = solve(best.1);
    let fet = add(hock, scale(norm(sub(fetlock, hock)), l_shank));
    let lie = pastern(rest, sub(fet, hock), f.roll, f.fold);
    b[thigh] = laid(thigh, hip, stifle, side);
    b[gaskin] = laid(gaskin, stifle, hock, side);
    b[shank] = laid(shank, hock, fet, side);
    let coronet = add(fet, lie);
    b[past] = laid(past, fet, coronet, side);
    b[hoof] = hoof_on(hoof, rest, lie, coronet, f, side);
}
