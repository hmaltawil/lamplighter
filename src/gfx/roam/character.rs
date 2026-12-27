//! The lamplighter: the app's rider's skeleton stands, runs, jumps, rides a
//! horse, hangs from a glider and sits in a boat; over it go a hat, a
//! cape that hangs and blows, and a lantern.
//!
//! Poses are worked out about the feet, in the render's axes (x east, y up,
//! z south).

use super::super::lakeside;
use super::super::mesh::{
    Frame, Joints, Mesh, FOREARM, HAND_REACH, HEAD_ABOVE, HIP_HALF, MAT_GLOSS, MAT_LAMP, MAT_MATT,
    SHIN, SHOULDER_AT, SHOULDER_HALF, THIGH, TORSO, UPPER_ARM, VERTEX_STRIDE,
};
use super::bones;
pub use super::hair::Hairdo;
use super::horse::{self, Stance};
use super::math::*;
use super::wares::{self, Looks};
use std::f32::consts::{PI, TAU};

/// The ankle's height over the ground, the foot flat on it.
const ANKLE: f32 = 0.088;

pub const SAFFRON: V3 = [0.80, 0.27, 0.035];
const TRIM: V3 = [0.86, 0.56, 0.12];
const STRAW: V3 = [0.56, 0.40, 0.17];

/// The faces and builds there are, in the order of `tools/figures/faces.py`.
pub const MAN: usize = 0;
pub const WOMAN: usize = 1;
pub const GRANDMOTHER: usize = 2;
pub const GRANDFATHER: usize = 3;
pub const STOUT: usize = 4;
pub const YOUTH: usize = 5;

/// The colours someone goes about in.
#[derive(Debug, Clone, Copy)]
pub struct Dress {
    pub cape: V3,
    pub lining: V3,
    /// Hems, belts' edges and the collar.
    pub trim: V3,
    /// The tunic, and the sleeves under it.
    pub tunic: V3,
    pub shirt: V3,
    /// Trousers, boots, gloves (none for bare hands), and the belt and
    /// straps.
    pub trousers: V3,
    pub boots: V3,
    pub gloves: Option<V3>,
    pub strap: V3,
    /// The neckerchief, if any.
    pub scarf: Option<V3>,
    pub hat: V3,
    pub band: V3,
    /// Their own: hair, skin and eyes.
    pub hair: V3,
    pub skin: V3,
    pub eyes: V3,
    /// Whose face and build: [`MAN`] and those after it.
    pub face: usize,
    /// How their hair is worn.
    pub worn: Hairdo,
    /// Points of light woven into the cape.
    pub stars: bool,
    /// What they wear and carry besides, and how far it has been bettered.
    pub fit: Looks,
}

impl Default for Dress {
    fn default() -> Self {
        let c = super::colour;
        let mut dress = Dress {
            cape: SAFFRON,
            lining: [0.32, 0.08, 0.05],
            trim: TRIM,
            tunic: [0.0; 3],
            shirt: [0.0; 3],
            trousers: [0.0; 3],
            boots: [0.0; 3],
            gloves: None,
            strap: [0.0; 3],
            scarf: None,
            hat: STRAW,
            band: SAFFRON,
            hair: c([72, 46, 30]),
            skin: c([177, 140, 120]),
            eyes: c([92, 74, 50]),
            face: MAN,
            worn: Hairdo::Short,
            stars: false,
            fit: Looks::default(),
        };
        crate::outfit::OUTFITS[0].wear(&mut dress);
        dress
    }
}

impl Dress {
    /// The twelve colours the figure is painted with
    /// (`tools/figures/lamplighter.py` has the same slots).
    pub fn slots(&self) -> [V3; 12] {
        [
            self.tunic,
            self.trim,
            self.shirt,
            self.trousers,
            // (Below zero: not worn, `FIGURE_VS`.)
            self.gloves.unwrap_or([-1.0; 3]),
            self.boots,
            self.strap,
            self.scarf.unwrap_or([-1.0; 3]),
            self.hair,
            // (Painted darker, to leave room for what is lighter.)
            scale(self.skin, 1.0 / 0.6),
            self.eyes,
            [0.0; 3],
        ]
    }
}

/// What the lamplighter is doing, each from 0 to 1 where it is a share.
#[derive(Debug, Clone, Copy, Default)]
pub struct Moves {
    /// Which way they face: from north, growing towards east.
    pub heading: f32,
    /// Metres a second along the ground.
    pub speed: f32,
    /// How far through a stride (both steps) they are, 0 to 1.
    pub stride: f32,
    pub air: f32,
    pub glide: f32,
    pub sit: f32,
    /// Knees giving after a landing.
    pub crouch: f32,
    /// Leaning into a turn (radians, to the right).
    pub lean: f32,
    /// Nose down (positive) or up while gliding.
    pub dive: f32,
    pub reach: f32,
    /// In the saddle, and where that is.
    pub ride: f32,
    pub seat: Seat,
    /// Getting on or off: which side of the horse they are on (1 its right,
    /// -1 its left, 0 when they are doing neither), and how far up, 0 to 1.
    pub near: f32,
    pub climb: f32,
    /// The left hand held out, 0 to 1, to somewhere (from their feet), and
    /// whether it is held open.
    pub touch: f32,
    pub touches: V3,
    pub open: bool,
    /// What their hands are about, and how far into it they are, 0 to 1.
    pub doing: Doing,
    pub much: f32,
    /// Where they are drawn from where they stand (getting on and off).
    pub hop: V3,
    pub time: f32,
}

/// What someone on foot is doing with their hands.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Doing {
    /// The lamplighter's own way of standing: a lantern held in the right.
    #[default]
    Lantern,
    /// Both hang by their sides.
    Nothing,
    /// A broom in both hands, back and forth.
    Sweep,
    /// Hand over hand, up out of a well.
    Haul,
    /// A pail in the right hand, or a basket in both.
    Pail,
    Basket,
    /// Talking with the left hand, listening with both behind the back.
    Talk,
    Listen,
    Wave,
    Cheer,
}

/// What a rider sits on, in the horse's own terms (its feet's place, facing
/// where they face): the saddle, the stirrups and where the hands go.
#[derive(Debug, Clone, Copy, Default)]
pub struct Seat {
    pub hips: V3,
    pub tread: [V3; 2],
    pub hands: [V3; 2],
    /// Nose up (radians), with the ground.
    pub pitch: f32,
    /// Out of the saddle: rising to the trot, or up over a gallop.
    pub up: f32,
    pub over: f32,
}

impl Seat {
    pub fn on(s: &Stance, m: &horse::Moves, pitch: f32) -> Seat {
        let chest = |p: V3| s.at(bones::CHEST, p);
        let both = |p: V3| [chest(p), chest([p[0], p[1], -p[2]])];
        // Up with one pair of feet at the trot, down with the other.
        let trot = smoothstep(2.6, 3.4, m.speed) * (1.0 - smoothstep(5.4, 6.6, m.speed));
        let over = (0.30 * smoothstep(6.0, 9.0, m.speed) + 0.70 * smoothstep(11.0, 14.5, m.speed))
            .max(m.air);
        // (The hands go with the head.)
        let give = sub(s.at(bones::HEAD, bones::BIT), bones::BIT);
        let give = [
            give[0].clamp(-0.1, 0.16) * 0.6,
            give[1].clamp(-0.12, 0.06) * 0.35,
            0.0,
        ];
        Seat {
            hips: chest(bones::SEAT),
            tread: both(bones::TREAD),
            hands: both([0.33 + 0.10 * over, 1.80 + 0.02 * over, 0.075]).map(|h| add(h, give)),
            pitch,
            up: trot * (0.5 - 0.5 * (TAU * m.stride).cos()),
            over,
        }
    }
}

pub fn frame(heading: f32, lean: f32) -> Frame {
    let (s, c) = heading.sin_cos();
    Frame {
        pos: [0.0; 3],
        fwd: [s, 0.0, -c],
        up: [0.0, 1.0, 0.0],
        right: [c, 0.0, s],
    }
    .rolled(lean)
}

/// `f` with its nose up by `a` radians.
pub fn pitched(f: &Frame, a: f32) -> Frame {
    let (s, c) = a.sin_cos();
    Frame {
        fwd: add(scale(f.fwd, c), scale(f.up, s)),
        up: sub(scale(f.up, c), scale(f.fwd, s)),
        ..*f
    }
}

/// `f` as a matrix, for [`Stance::set`].
pub fn matrix(f: &Frame) -> M4 {
    let ([a, b, c, d], mut m) = ([f.fwd, f.up, f.right, f.pos], [0.0; 16]);
    for (k, v) in [a, b, c, d].into_iter().enumerate() {
        m[4 * k..4 * k + 3].copy_from_slice(&v);
    }
    m[15] = 1.0;
    m
}

/// A pose in the body's own terms (forward, up, right); the right side's,
/// then the left's.
#[derive(Clone, Copy)]
struct Pose {
    hips: V3,
    /// Bent forward from the hips, and the shoulders turned.
    bend: f32,
    twist: f32,
    ankle: [V3; 2],
    /// Toes down (radians).
    toe: [f32; 2],
    wrist: [V3; 2],
    /// Which way each hand points, and from its index finger to its little
    /// one.
    hand: [V3; 2],
    side: [V3; 2],
    /// The head tipped down.
    nod: f32,
}

fn mix(a: &Pose, b: &Pose, t: f32) -> Pose {
    let f = |x: f32, y: f32| x + (y - x) * t;
    let two = |x: &[V3; 2], y: &[V3; 2]| [lerp(x[0], y[0], t), lerp(x[1], y[1], t)];
    Pose {
        hips: lerp(a.hips, b.hips, t),
        bend: f(a.bend, b.bend),
        twist: f(a.twist, b.twist),
        ankle: two(&a.ankle, &b.ankle),
        toe: [f(a.toe[0], b.toe[0]), f(a.toe[1], b.toe[1])],
        wrist: two(&a.wrist, &b.wrist),
        hand: two(&a.hand, &b.hand),
        side: two(&a.side, &b.side),
        nod: f(a.nod, b.nod),
    }
}

/// Where the shoulders are for a pose's hips and bend.
fn shoulder(hips: V3, bend: f32, side: f32) -> V3 {
    let (s, c) = bend.sin_cos();
    [
        hips[0] + TORSO * s + SHOULDER_AT[0] * c + SHOULDER_AT[1] * s,
        hips[1] + TORSO * c + SHOULDER_AT[1] * c - SHOULDER_AT[0] * s,
        side * SHOULDER_HALF,
    ]
}

/// An arm swung forward by `swing` from hanging down, its elbow bent by
/// `bent`, held `out` from the side: wrist, hand and the hand's side.
fn arm(from: V3, side: f32, swing: f32, bent: f32, out: f32) -> (V3, V3, V3) {
    let d = |a: f32| norm([a.sin(), -a.cos(), side * out]);
    let elbow = add(from, scale(d(swing), UPPER_ARM));
    let along = d(swing + bent);
    let wrist = add(elbow, scale(along, FOREARM));
    let a = swing + bent;
    (wrist, along, [-a.cos(), -a.sin(), 0.0])
}

/// Standing, walking or running.
fn on_foot(m: &Moves) -> Pose {
    let go = smoothstep(0.15, 1.6, m.speed);
    let run = smoothstep(2.4, 6.0, m.speed);
    let fast = smoothstep(6.0, 10.0, m.speed);
    let f = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let breath = (m.time * 1.6).sin();
    // How much of a stride each foot is down for, and how far it goes back
    // while it is.
    let down = f(0.6, f(0.36, 0.28, fast), run);
    let step = go * f(0.62, f(0.86, 1.05, fast), run);
    let lift = go * f(0.07, f(0.26, 0.38, fast), run);
    let mut ankle = [[0.0; 3]; 2];
    let mut toe = [0.0; 2];
    let mut forward = [0.0; 2];
    for k in 0..2 {
        let side = [1.0, -1.0][k];
        let u = (m.stride + 0.5 * k as f32).rem_euclid(1.0);
        let (x, y, t) = if u < down {
            let v = u / down;
            (
                0.5 - v,
                0.0,
                -0.28 * (1.0 - smoothstep(0.0, 0.25, v)) + 0.75 * smoothstep(0.6, 1.0, v),
            )
        } else {
            let v = (u - down) / (1.0 - down);
            // The heel kicks up behind, then the knee brings it through.
            (
                -0.5 + v * v * (3.0 - 2.0 * v),
                (PI * v.powf(0.75)).sin(),
                f(
                    0.75 + 0.5 * run * (PI * v).sin(),
                    -0.28,
                    smoothstep(0.2, 1.0, v),
                ),
            )
        };
        let t = t * go;
        ankle[k] = [
            x * step - 0.03,
            ANKLE + lift * y + 0.11 * t.max(0.0).sin() * (1.0 - y),
            side * f(HIP_HALF * 0.95, 0.055, run),
        ];
        toe[k] = t;
        forward[k] = (TAU * (u - 0.02)).cos() * go;
    }
    let bounce = (2.0 * TAU * (m.stride - 0.5 * down)).cos();
    let bend = f(0.02, f(0.06, f(0.2, 0.32, fast), run), go);
    let hips = [
        -0.02 - 0.06 * run,
        f(0.952, f(0.925, 0.90, run), go) - go * f(0.014, 0.04, run) * bounce
            + 0.003 * breath * (1.0 - go)
            - 0.2 * m.crouch,
        0.012 * go * (TAU * m.stride).sin(),
    ];
    let bend = bend + 0.45 * m.crouch;
    let (mut wrist, mut hand, mut side_of) = ([[0.0; 3]; 2], [[0.0; 3]; 2], [[0.0; 3]; 2]);
    for k in 0..2 {
        let side = [1.0, -1.0][k];
        let from = shoulder(hips, bend, side);
        // The right hand holds the lantern, and swings less.
        let holds = if k == 0 { 1.0 } else { 0.0 };
        let amp = f(0.42, 0.95, run) * (1.0 - 0.72 * holds);
        let swing = -forward[k] * amp + f(0.04, -0.1, run) + 0.22 * holds + 0.9 * m.reach * holds;
        let bent =
            f(0.16, f(0.32, 1.55, run), go) + holds * f(0.75, 0.0, run) - 0.5 * m.reach * holds;
        let (w, h, s) = arm(from, side, swing, bent, f(0.2, 0.26, run) + 0.12 * holds);
        wrist[k] = w;
        hand[k] = h;
        side_of[k] = s;
    }
    Pose {
        hips,
        bend,
        twist: 0.16 * forward[1] * f(0.6, 1.0, run),
        ankle,
        toe,
        wrist,
        hand,
        side: side_of,
        nod: 0.25 * m.crouch,
    }
}

fn in_air(m: &Moves) -> Pose {
    let hips = [0.0, 0.95, 0.0];
    let bend = 0.16;
    let sway = (m.time * 5.0).sin() * 0.03;
    let mut p = on_foot(&Moves { speed: 0.0, ..*m });
    p.hips = hips;
    p.bend = bend;
    p.ankle = [[0.24, 0.36 + sway, 0.1], [-0.34, 0.27 - sway, -0.1]];
    p.toe = [0.3, 0.9];
    for k in 0..2 {
        let side = [1.0, -1.0][k];
        let from = shoulder(hips, bend, side);
        let (w, h, s) = arm(from, side, [0.75, -0.35][k], 0.7, 0.95);
        p.wrist[k] = w;
        p.hand[k] = h;
        p.side[k] = s;
    }
    p
}

/// Hanging from the glider's bar.
fn hanging(m: &Moves) -> Pose {
    let bend = 0.28 + 0.5 * m.dive.max(0.0) - 0.15 * m.dive.min(0.0);
    let hips = [-0.12 - 0.2 * m.dive.max(0.0), 1.0, 0.0];
    let sway = (m.time * 1.7).sin() * 0.05;
    let mut p = in_air(m);
    p.hips = hips;
    p.bend = bend;
    p.nod = -0.2;
    let back = 0.42 + 0.5 * m.dive;
    p.ankle = [
        [-back + sway, 0.24, 0.09],
        [-back - 0.16 - sway, 0.34, -0.09],
    ];
    p.toe = [0.9, 1.1];
    for k in 0..2 {
        let side = [1.0, -1.0][k];
        p.wrist[k] = [BAR[0] - 0.01, BAR[1] - HAND_REACH, side * 0.3];
        p.hand[k] = [0.12, 1.0, 0.0];
        p.side[k] = [0.0, 0.0, side];
    }
    p
}

/// The middle of the glider's bar, from the feet.
const BAR: [f32; 2] = [0.18, 2.0];

fn sitting(m: &Moves) -> Pose {
    let sway = (m.time * 1.3).sin() * 0.02;
    let hips = [-0.12, 0.47, 0.0];
    let bend = 0.12 + sway;
    let mut p = on_foot(&Moves { speed: 0.0, ..*m });
    p.hips = hips;
    p.bend = bend;
    p.ankle = [[0.42, 0.2, 0.15], [0.36, 0.2, -0.15]];
    p.toe = [-0.1, -0.1];
    for k in 0..2 {
        let side = [1.0, -1.0][k];
        let from = shoulder(hips, bend, side);
        let (w, h, s) = arm(from, side, [0.75, 0.35][k], [0.6, 0.95][k], 0.25);
        p.wrist[k] = w;
        p.hand[k] = h;
        p.side[k] = s;
    }
    p
}

/// On the horse: sitting deep at the walk, up and down to the trot, and
/// folded forward over its neck at the gallop.
fn mounted(m: &Moves) -> Pose {
    let s = &m.seat;
    let breath = 0.01 * (m.time * 1.4).sin();
    let hips = add(
        s.hips,
        [
            0.05 * s.up - 0.05 * s.over,
            0.085 * s.up + 0.075 * s.over - 0.08 * m.crouch,
            0.0,
        ],
    );
    // Upright whatever the slope, near enough.
    let bend = 0.06 + breath + 0.16 * s.up + 0.62 * s.over + 0.8 * s.pitch + 0.3 * m.crouch;
    let mut p = on_foot(&Moves { speed: 0.0, ..*m });
    p.hips = hips;
    p.bend = bend;
    p.twist = 0.0;
    p.nod = -0.05;
    // The ball of each foot on its tread, the heel a little down.
    p.toe = [-0.16; 2];
    for k in 0..2 {
        let side = [1.0, -1.0][k];
        p.ankle[k] = add(s.tread[k], [-0.125, 0.068 + 0.02, -side * 0.012]);
        p.hand[k] = [0.90, 0.05, -side * 0.28];
        p.side[k] = [-0.25, -1.0, side * 0.25];
        p.wrist[k] = sub(s.hands[k], scale(norm(p.hand[k]), HAND_REACH));
    }
    p
}

/// Someone about their day, as they would stand or walk without.
fn busy(m: &Moves, plain: &Pose) -> Pose {
    let mut p = *plain;
    let t = m.time;
    let from = |p: &Pose, side: f32| shoulder(p.hips, p.bend, side);
    let put = |p: &mut Pose, k: usize, (w, h, s): (V3, V3, V3)| {
        (p.wrist[k], p.hand[k], p.side[k]) = (w, h, s);
    };
    let go = smoothstep(0.15, 1.6, m.speed);
    let swing = go * (TAU * m.stride).cos();
    let down = |p: &Pose, k: usize, more: f32| {
        let side = [1.0, -1.0][k];
        let swing = [-1.0, 1.0][k] * swing;
        arm(
            from(p, side),
            side,
            0.40 * swing + more,
            0.18 + 0.14 * go,
            0.16,
        )
    };
    let hold = |w: V3, h: V3, s: V3| (w, norm(h), s);
    match m.doing {
        Doing::Lantern => {}
        Doing::Nothing => {
            let a = down(&p, 0, 0.02);
            put(&mut p, 0, a);
        }
        Doing::Sweep => {
            let s = (t * 2.7).sin();
            p.bend = 0.20 + 0.03 * s;
            p.twist = 0.26 * s;
            p.nod = 0.42;
            p.hips[2] += 0.02 * s;
            put(
                &mut p,
                0,
                hold(
                    [0.31, 0.90, 0.02 + 0.13 * s],
                    [0.75, -0.35, -0.35],
                    [-0.3, -0.9, 0.0],
                ),
            );
            put(
                &mut p,
                1,
                hold(
                    [0.24, 1.17, -0.17 + 0.04 * s],
                    [0.75, 0.0, 0.55],
                    [-0.2, -0.9, 0.0],
                ),
            );
        }
        Doing::Haul => {
            let s = (t * 2.3).sin();
            p.bend = 0.24 - 0.09 * s.abs();
            p.nod = 0.35;
            for k in 0..2 {
                let (side, s) = ([1.0, -1.0][k], [s, -s][k]);
                let at = [0.34 - 0.05 * s, 1.12 + 0.17 * s, side * 0.05];
                put(
                    &mut p,
                    k,
                    hold(at, [0.8, 0.25, -0.2 * side], [0.3, -0.9, 0.0]),
                );
            }
        }
        Doing::Pail => {
            let a = arm(from(&p, 1.0), 1.0, 0.03 * swing, 0.05, 0.20);
            put(&mut p, 0, a);
            // (Leaning against the weight, the other arm out.)
            p.hips[2] -= 0.025;
            let b = arm(from(&p, -1.0), -1.0, 0.25 * swing, 0.2, 0.42);
            put(&mut p, 1, b);
        }
        Doing::Basket => {
            p.bend -= 0.05;
            for k in 0..2 {
                let side = [1.0, -1.0][k];
                let at = [0.27, p.hips[1] + 0.10, side * 0.19];
                put(
                    &mut p,
                    k,
                    hold(at, [0.95, 0.0, -0.3 * side], [0.0, -0.5, 0.85 * side]),
                );
            }
        }
        Doing::Talk => {
            let a = down(&p, 0, 0.02);
            put(&mut p, 0, a);
            let (s, c) = ((t * 2.9).sin(), (t * 1.7).sin());
            let up = 0.5 + 0.5 * (t * 0.8).sin();
            let at = [
                0.25 + 0.05 * c,
                0.98 + 0.10 * up + 0.05 * s * up,
                -0.25 + 0.05 * s,
            ];
            put(&mut p, 1, hold(at, [0.75, 0.45, -0.1], [0.25, -0.35, 0.9]));
        }
        Doing::Listen => {
            for k in 0..2 {
                let side = [1.0, -1.0][k];
                let at = [-0.17, p.hips[1] + 0.02 - 0.03 * k as f32, side * 0.10];
                put(
                    &mut p,
                    k,
                    hold(at, [-0.2, -0.5, -0.8 * side], [0.0, -1.0, 0.0]),
                );
            }
        }
        Doing::Wave => {
            let a = down(&p, 0, 0.02);
            put(&mut p, 0, a);
            let s = (t * 8.5).sin();
            let at = [0.17, 1.62, -0.40 - 0.05 * s];
            put(
                &mut p,
                1,
                hold(at, [0.05, 1.0, -0.32 * s], [0.0, -0.2, -1.0]),
            );
        }
        Doing::Cheer => {
            let s = (t * 7.0).sin();
            p.hips[1] += 0.035 * s.abs();
            p.nod = -0.18;
            for k in 0..2 {
                let side = [1.0, -1.0][k];
                let at = [0.12, 1.70 + 0.06 * s, side * (0.32 + 0.04 * s)];
                put(
                    &mut p,
                    k,
                    hold(at, [0.0, 1.0, 0.15 * side], [0.0, 0.0, side]),
                );
            }
        }
    }
    p
}

/// Something to eat, on the palm of the left hand.
pub fn morsel(m: &mut Mesh, j: &Joints, col: V3) {
    m.mat = MAT_MATT;
    let to = norm(sub(j.grip[1], j.wrist[1]));
    let at = add(add(j.grip[1], scale(to, 0.03)), [0.0, 0.045, 0.0]);
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    m.ellipsoid_in(at, axes, [0.036, 0.034, 0.036], 6, 8, col);
    m.tube(
        at,
        add(at, [0.006, 0.05, 0.0]),
        0.004,
        0.003,
        4,
        [0.10, 0.06, 0.03],
    );
}

/// How far from the middle of the horse they stand to get on it, and which
/// way they face there from its own heading (to its right, on its left).
pub const BESIDE: f32 = 0.72;
pub const TOWARDS: f32 = 1.15;

/// A pose in the horse's terms turned into theirs, who face `yaw` to its
/// right, or back again with `-yaw`.
fn faced(p: &Pose, yaw: f32) -> Pose {
    let (s, c) = yaw.sin_cos();
    let v = |a: V3| [a[0] * c + a[2] * s, a[1], a[2] * c - a[0] * s];
    Pose {
        hips: v(p.hips),
        ankle: p.ankle.map(v),
        wrist: p.wrist.map(v),
        hand: p.hand.map(v),
        side: p.side.map(v),
        ..*p
    }
}

/// Up into the saddle from beside the horse: a foot in the stirrup, up to
/// stand in it, and the other leg over behind. The pose, and which way they
/// face from the horse's own heading.
fn climbing(m: &Moves) -> (Pose, f32) {
    // As if from its left; `out` is towards where they stood.
    let out = m.near.signum();
    let (near, away) = if out < 0.0 { (1, 0) } else { (0, 1) };
    let stand = {
        let mut p = faced(&on_foot(m), out * TOWARDS);
        let by = [0.0, 0.0, out * BESIDE];
        p.hips = add(p.hips, by);
        p.ankle = p.ankle.map(|a| add(a, by));
        p.wrist = p.wrist.map(|a| add(a, by));
        p
    };
    let key = |hips: V3, bend: f32, foot: [V3; 2], toe: f32, hand: [V3; 2]| {
        let side = |a: V3| [a[0], a[1], out * a[2]];
        let mut p = stand;
        p.hips = side(hips);
        p.bend = bend;
        p.twist = 0.0;
        p.nod = 0.12;
        for (k, on) in [(near, 0), (away, 1)] {
            p.ankle[k] = side(foot[on]);
            p.wrist[k] = side(hand[on]);
            p.hand[k] = side([0.55, -0.15, -0.6]);
            p.side[k] = [-0.6, -0.6, 0.0];
        }
        (p.toe[near], p.toe[away]) = (0.05, toe);
        p
    };
    let tread = {
        let t = m.seat.tread[near];
        [t[0] - 0.10, t[1] + 0.088, out * t[2] + 0.02]
    };
    let (mane, cantle) = ([0.30, 1.66, 0.10], [-0.16, 1.66, 0.16]);
    let keys = [
        (0.0, stand, TOWARDS),
        (
            0.24,
            key(
                [-0.02, 0.92, 0.66],
                0.12,
                [tread, [-0.12, ANKLE, 0.72]],
                0.1,
                [mane, cantle],
            ),
            TOWARDS,
        ),
        (
            0.50,
            key(
                [-0.04, 1.70, 0.44],
                0.42,
                [tread, [-0.18, 0.99, 0.50]],
                0.7,
                [mane, [0.14, 1.64, 0.06]],
            ),
            0.95,
        ),
        (
            0.70,
            key(
                [-0.03, 1.86, 0.20],
                0.55,
                [tread, [-0.62, 1.66, 0.06]],
                0.9,
                [mane, [0.22, 1.66, -0.06]],
            ),
            0.45,
        ),
        (
            0.86,
            key(
                [-0.02, 1.78, 0.03],
                0.34,
                [tread, [-0.26, 1.36, -0.46]],
                0.4,
                [mane, [0.28, 1.70, -0.08]],
            ),
            0.08,
        ),
        (1.0, mounted(m), 0.0),
    ];
    // Through each of them in turn, without stopping at any.
    let t = m.climb.clamp(0.0, 1.0);
    let last = keys.len() - 1;
    let i = (1..last).find(|&i| t < keys[i].0).unwrap_or(last);
    let at = [i.max(2) - 2, i - 1, i, (i + 1).min(last)].map(|k| keys[k]);
    let mut knot = at.map(|k| k.0);
    if i < 2 {
        knot[0] = knot[1] - 0.24;
    }
    if i == last {
        knot[3] = knot[2] + 0.14;
    }
    let part = |a: usize, b: usize| (t - knot[a]) / (knot[b] - knot[a]);
    let both =
        |a: &(Pose, f32), b: &(Pose, f32), t: f32| (mix(&a.0, &b.0, t), a.1 + (b.1 - a.1) * t);
    let on = at.map(|k| (k.1, k.2));
    let a = both(&on[0], &on[1], part(0, 1));
    let b = both(&on[1], &on[2], part(1, 2));
    let c = both(&on[2], &on[3], part(2, 3));
    let ab = both(&a, &b, part(0, 2));
    let bc = both(&b, &c, part(1, 3));
    let (p, yaw) = both(&ab, &bc, part(1, 2));
    let yaw = -out * yaw;
    (faced(&p, yaw), yaw)
}

/// Where the lantern hangs from the pole behind the saddle.
pub fn crook(on: &Frame, s: &Stance) -> V3 {
    let p = s.at(bones::LOIN, bones::CROOK);
    on.at(p[0], p[1], p[2])
}

/// What better tack has put round its neck.
pub fn collar(m: &mut Mesh, on: &Frame, s: &Stance, dress: &Dress) {
    let at = |p: V3| {
        let p = s.at(bones::NECK_1, p);
        on.at(p[0], p[1], p[2])
    };
    let burns = wares::FLAMES[dress.fit.flame].burns;
    wares::horse_fittings(m, at, dress.fit.tack, burns);
}

/// The reins, from the bit to the rider's hands, or lying on its neck.
pub fn reins(m: &mut Mesh, on: &Frame, s: &Stance, hands: Option<[V3; 2]>, col: V3) {
    m.mat = MAT_MATT;
    let place = |p: V3| on.at(p[0], p[1], p[2]);
    for k in 0..2 {
        let side = [1.0f32, -1.0][k];
        let from = place(s.at(
            bones::HEAD,
            [bones::BIT[0], bones::BIT[1], side * bones::BIT[2]],
        ));
        // Round the neck, and hanging a little.
        let by = place(s.at(bones::NECK_2, [0.80, 1.60, side * 0.17]));
        let to = hands.map_or_else(
            || place(s.at(bones::CHEST, [0.36, 1.70, side * 0.05])),
            |h| h[k],
        );
        let point = |t: f32| {
            let u = 1.0 - t;
            let p = add(
                add(scale(from, u * u), scale(by, 2.0 * u * t)),
                scale(to, t * t),
            );
            add(p, [0.0, -0.10 * u * t, 0.0])
        };
        for i in 0..8 {
            let (a, b) = (i as f32 / 8.0, (i + 1) as f32 / 8.0);
            m.tube(point(a), point(b), 0.0065, 0.0065, 4, col);
        }
    }
    // What is left of them, joined in front of the saddle.
    if let Some([r, l]) = hands {
        let low = add(lerp(r, l, 0.5), scale(on.up, -0.12));
        m.tube(r, low, 0.006, 0.006, 4, col);
        m.tube(low, l, 0.006, 0.006, 4, col);
    }
}

/// Two bones from `a` to `c`, bending towards `hint`: the joint, and `c`
/// brought within reach.
fn bent(a: V3, c: V3, l1: f32, l2: f32, hint: V3) -> (V3, V3) {
    let ac = sub(c, a);
    let far = len(ac);
    let d = far.clamp(0.08, (l1 + l2) * 0.995);
    let dir = scale(ac, 1.0 / far.max(1e-4));
    let c = add(a, scale(dir, d));
    let x = (d * d + l1 * l1 - l2 * l2) / (2.0 * d);
    let h = (l1 * l1 - x * x).max(0.0).sqrt();
    let to = norm(sub(hint, scale(dir, dot(hint, dir))));
    (add(add(a, scale(dir, x)), scale(to, h)), c)
}

pub fn joints(m: &Moves) -> Joints {
    let mut p = on_foot(m);
    if m.much > 0.0 {
        p = mix(&p, &busy(m, &p), m.much.min(1.0));
    }
    p = mix(&p, &in_air(m), m.air.clamp(0.0, 1.0));
    p = mix(&p, &hanging(m), m.glide.clamp(0.0, 1.0));
    p = mix(&p, &sitting(m), m.sit.clamp(0.0, 1.0));
    let mut ride = m.ride.clamp(0.0, 1.0);
    let mut heading = m.heading;
    if m.near != 0.0 {
        let (pose, yaw) = climbing(m);
        p = pose;
        heading += yaw;
        ride = smoothstep(0.55, 1.0, m.climb);
    } else if ride > 0.0 {
        p = mix(&p, &mounted(m), ride);
    }
    let mut body = pitched(&frame(heading, m.lean), m.seat.pitch * ride);
    body.pos = m.hop;
    let at = |v: V3| body.at(v[0], v[1], v[2]);
    let dir = |v: V3| body.dir(v[0], v[1], v[2]);

    let hips = at(p.hips);
    let (bs, bc) = p.bend.sin_cos();
    let spine = dir([bs, bc, 0.0]);
    let shoulders = add(hips, scale(spine, TORSO));
    let ahead = dir([bc, -bs, 0.0]);
    // The shoulders turned about the spine.
    let (ts, tc) = p.twist.sin_cos();
    let across = add(scale(body.right, tc), scale(ahead, ts));
    let ahead = sub(scale(ahead, tc), scale(body.right, ts));

    let mut hip = [[0.0; 3]; 2];
    let mut knee = [[0.0; 3]; 2];
    let mut ankle = [[0.0; 3]; 2];
    let mut ball = [[0.0; 3]; 2];
    let mut foot_fwd = [[0.0; 3]; 2];
    let mut foot_up = [[0.0; 3]; 2];
    let mut shoulder_of = [[0.0; 3]; 2];
    let mut elbow = [[0.0; 3]; 2];
    let mut wrist = [[0.0; 3]; 2];
    let mut grip = [[0.0; 3]; 2];
    let mut hand_side = [[0.0; 3]; 2];
    for (k, side) in [1.0f32, -1.0].into_iter().enumerate() {
        hip[k] = add(hips, scale(body.right, side * HIP_HALF));
        let (kn, an) = bent(
            hip[k],
            at(p.ankle[k]),
            THIGH,
            SHIN,
            dir([1.0, 0.15, side * (0.12 + 0.55 * ride)]),
        );
        knee[k] = kn;
        ankle[k] = an;
        let (s, c) = p.toe[k].sin_cos();
        foot_fwd[k] = dir([c, -s, side * (0.1 + 0.12 * ride)]);
        foot_up[k] = dir([s, c, 0.0]);
        ball[k] = add(
            an,
            add(scale(foot_fwd[k], 0.135), scale(foot_up[k], -0.066)),
        );
        shoulder_of[k] = add(
            shoulders,
            add(
                add(scale(ahead, SHOULDER_AT[0]), scale(spine, SHOULDER_AT[1])),
                scale(across, side * SHOULDER_HALF),
            ),
        );
        let mut hand = dir(p.hand[k]);
        let mut palm = dir(p.side[k]);
        let mut held = at(p.wrist[k]);
        if k == 1 && m.touch > 0.0 {
            // Flat along what it strokes, or open under what it holds.
            let out = sub(m.touches, shoulder_of[k]);
            let to = norm([out[0], 0.3 * out[1], out[2]]);
            let flat = if m.open { body.right } else { [0.0, -1.0, 0.0] };
            held = lerp(held, sub(m.touches, scale(to, HAND_REACH)), m.touch);
            hand = lerp(hand, to, m.touch);
            palm = lerp(palm, flat, m.touch);
        }
        let (el, wr) = bent(
            shoulder_of[k],
            held,
            UPPER_ARM,
            FOREARM,
            dir([-0.7, -0.3, side * 0.45]),
        );
        elbow[k] = el;
        wrist[k] = wr;
        let h = norm(hand);
        grip[k] = add(wr, scale(h, HAND_REACH));
        let s = norm(sub(palm, scale(h, dot(palm, h))));
        // (The left hand's is kept mirrored: `mesh::Joints`.)
        hand_side[k] = scale(s, side);
    }
    let pelvis = sub(hips, scale(ahead, 0.02));
    let neck_base = add(shoulders, scale(spine, 0.02));
    // The head stays up as the body leans.
    let up = norm(add(scale(spine, 0.35), scale(body.up, 0.65)));
    let head = add(
        shoulders,
        add(scale(up, HEAD_ABOVE), scale(body.fwd, 0.035)),
    );
    let (ns, nc) = p.nod.sin_cos();
    let hf = dir([nc, -ns, 0.0]);
    let hr = body.right;
    let hu = cross(hr, hf);
    Joints {
        body,
        bike: body,
        hip,
        knee,
        ankle,
        ball,
        foot_fwd,
        foot_up,
        hips,
        pelvis,
        arch_ctrl: add(lerp(pelvis, shoulders, 0.5), scale(ahead, -0.012)),
        shoulders,
        shoulder: shoulder_of,
        elbow,
        wrist,
        grip,
        hand_side,
        fingers: [[0.0; 3]; 15],
        neck_base,
        head,
        head_axes: [hf, hu, hr],
        chest: 1.0 + 0.012 * (m.time * 1.6).sin(),
    }
}

// --- the cape --------------------------------------------------------------

const COLS: usize = 7;
const ROWS: usize = 9;
const DROP: f32 = 0.105;

/// A cape hung from the shoulders, as cloth: points held apart by threads,
/// pushed out of the body and pulled by the air.
pub struct Cape {
    now: [[V3; COLS]; ROWS],
    was: [[V3; COLS]; ROWS],
    hung: bool,
}

impl Default for Cape {
    fn default() -> Self {
        Cape {
            now: [[[0.0; 3]; COLS]; ROWS],
            was: [[[0.0; 3]; COLS]; ROWS],
            hung: false,
        }
    }
}

/// Half the cape's width at row `r`.
fn half(r: usize) -> f32 {
    0.2 + 0.24 * (r as f32 / (ROWS - 1) as f32).powf(0.8)
}

impl Cape {
    /// The next time it is drawn it hangs straight.
    pub fn drop_straight(&mut self) {
        self.hung = false;
    }

    fn held(j: &Joints, c: usize) -> V3 {
        let x = c as f32 / (COLS - 1) as f32 * 2.0 - 1.0;
        let across = scale(sub(j.shoulder[0], j.shoulder[1]), 0.5);
        let spine = norm(sub(j.shoulders, j.hips));
        let back = norm(cross(across, spine));
        // Round the back of the neck, from one shoulder to the other.
        add(
            j.shoulders,
            add(
                scale(across, x * 0.92),
                add(
                    scale(spine, 0.055 - 0.035 * x * x),
                    scale(back, 0.105 - 0.075 * x * x),
                ),
            ),
        )
    }

    /// Move on by `dt`, the one who wears it having moved by `by` with the
    /// wind `wind` (both in metres, metres a second).
    pub fn step(&mut self, j: &Joints, by: V3, wind: V3, time: f32, dt: f32) {
        let far = len(by) > 6.0;
        if !self.hung || far {
            for r in 0..ROWS {
                for c in 0..COLS {
                    let top = Self::held(j, c);
                    let mid = Self::held(j, COLS / 2);
                    let out = scale(sub(top, mid), half(r) / 0.2);
                    self.now[r][c] = add(add(mid, out), [0.0, -(r as f32) * DROP, 0.0]);
                }
            }
            self.was = self.now;
            self.hung = true;
        } else {
            for r in 0..ROWS {
                for c in 0..COLS {
                    self.now[r][c] = sub(self.now[r][c], by);
                    self.was[r][c] = sub(self.was[r][c], by);
                }
            }
        }
        let steps = ((dt / 0.0085).ceil() as usize).clamp(1, 5);
        let h = (dt / steps as f32).min(0.012);
        let air = sub(wind, scale(by, 1.0 / dt.max(1e-3)));
        for n in 0..steps {
            let t = time + n as f32 * h;
            for r in 1..ROWS {
                for c in 0..COLS {
                    let p = self.now[r][c];
                    let v = scale(sub(p, self.was[r][c]), 1.0 / h);
                    let ripple = (t * 9.0 - r as f32 * 0.9 + c as f32 * 0.7).sin();
                    let gust = 1.0 + 0.45 * ripple;
                    // (The air as the world has it, the cape's speed too.)
                    let drag = scale(sub(air, v), 1.45 * gust);
                    let a = add(drag, [0.0, -13.0 + 0.10 * len(air) * ripple, 0.0]);
                    self.was[r][c] = p;
                    self.now[r][c] = add(p, add(scale(v, h * 0.975), scale(a, h * h)));
                }
            }
            for c in 0..COLS {
                self.now[0][c] = Self::held(j, c);
                self.was[0][c] = self.now[0][c];
            }
            for _ in 0..4 {
                for r in 0..ROWS {
                    for c in 0..COLS {
                        if r + 1 < ROWS {
                            self.pull((r, c), (r + 1, c), DROP);
                        }
                        if c + 1 < COLS && r > 0 {
                            self.pull((r, c), (r, c + 1), 2.0 * half(r) / (COLS - 1) as f32);
                        }
                    }
                }
                // Stiff enough to hang open, not crumple to a scarf.
                for r in 1..ROWS {
                    let w = 2.0 * half(r) / (COLS - 1) as f32;
                    for c in 0..COLS {
                        for far in [2, 3, COLS - 1] {
                            if c + far < COLS {
                                self.part((r, c), (r, c + far), w * far as f32 * 0.88);
                            }
                        }
                        if r + 2 < ROWS {
                            self.part((r, c), (r + 2, c), DROP * 1.75);
                        }
                        if r + 1 < ROWS && c + 1 < COLS {
                            let l = w.hypot(DROP);
                            self.part((r, c), (r + 1, c + 1), l * 0.88);
                            self.part((r, c + 1), (r + 1, c), l * 0.88);
                        }
                    }
                }
                self.clear_of(j);
            }
        }
    }

    fn pull(&mut self, a: (usize, usize), b: (usize, usize), l: f32) {
        let (p, q) = (self.now[a.0][a.1], self.now[b.0][b.1]);
        let d = sub(q, p);
        let far = len(d).max(1e-4);
        let k = scale(d, (far - l) / far);
        if a.0 == 0 {
            self.now[b.0][b.1] = sub(q, k);
        } else {
            self.now[a.0][a.1] = add(p, scale(k, 0.5));
            self.now[b.0][b.1] = sub(q, scale(k, 0.5));
        }
    }

    /// Keep two points at least `l` apart.
    fn part(&mut self, a: (usize, usize), b: (usize, usize), l: f32) {
        let (p, q) = (self.now[a.0][a.1], self.now[b.0][b.1]);
        let d = sub(q, p);
        let far = len(d).max(1e-4);
        if far < l {
            let k = scale(d, 0.5 * (far - l) / far);
            self.now[a.0][a.1] = add(p, k);
            self.now[b.0][b.1] = sub(q, k);
        }
    }

    /// Out of the body: its trunk, thighs and shins.
    fn clear_of(&mut self, j: &Joints) {
        let parts = [
            (j.hips, j.shoulders, 0.185),
            (j.shoulder[0], j.shoulder[1], 0.1),
            (j.hip[0], j.knee[0], 0.125),
            (j.hip[1], j.knee[1], 0.125),
            (j.knee[0], j.ankle[0], 0.09),
            (j.knee[1], j.ankle[1], 0.09),
        ];
        let behind = scale(j.body.fwd, -1.0);
        for r in 1..ROWS {
            for c in 0..COLS {
                let p = &mut self.now[r][c];
                let was = *p;
                for &(a, b, radius) in &parts {
                    let ab = sub(b, a);
                    let t = (dot(sub(*p, a), ab) / dot(ab, ab).max(1e-5)).clamp(0.0, 1.0);
                    let q = add(a, scale(ab, t));
                    let mut d = sub(*p, q);
                    let l = len(d);
                    if l < radius {
                        // Round to the back, never out through the front.
                        d = add(norm(add(d, scale(behind, 0.05))), scale(behind, 0.8));
                        *p = add(q, scale(norm(d), radius));
                    }
                }
                // (Pushed, not thrown.)
                let by = sub(*p, was);
                self.was[r][c] = add(self.was[r][c], by);
            }
        }
    }

    pub fn paint(&self, m: &mut Mesh, dress: &Dress) {
        m.mat = MAT_MATT;
        let n = |r: usize, c: usize| {
            let g = |r: usize, c: usize| self.now[r][c];
            let across = sub(g(r, (c + 1).min(COLS - 1)), g(r, c.saturating_sub(1)));
            let down = sub(g((r + 1).min(ROWS - 1), c), g(r.saturating_sub(1), c));
            norm(cross(down, across))
        };
        let col = |r: usize, c: usize| {
            if r == ROWS - 1 {
                dress.trim
            } else if c == 0 || c == COLS - 1 {
                scale(dress.trim, 0.8)
            } else {
                scale(dress.cape, 1.05 - 0.045 * r as f32)
            }
        };
        for r in 0..ROWS - 1 {
            for c in 0..COLS - 1 {
                let q = [
                    (r, c),
                    (r + 1, c),
                    (r + 1, c + 1),
                    (r, c),
                    (r + 1, c + 1),
                    (r, c + 1),
                ];
                for (r, c) in q {
                    let n = n(r, c);
                    m.push(add(self.now[r][c], scale(n, 0.006)), n, col(r, c));
                }
                for &(r, c) in q.iter().rev() {
                    let n = scale(n(r, c), -1.0);
                    m.push(add(self.now[r][c], scale(n, 0.006)), n, dress.lining);
                }
            }
        }
        // A collar over where it hangs from.
        for c in 0..COLS - 1 {
            let (a, b) = (self.now[0][c], self.now[0][c + 1]);
            m.tube(a, b, 0.021, 0.021, 6, dress.trim);
        }
        if dress.stars {
            self.paint_stars(m, n);
        }
    }

    /// Points of light woven in, on the outside; `n` is which way each
    /// point of the cloth faces.
    fn paint_stars(&self, m: &mut Mesh, n: impl Fn(usize, usize) -> V3) {
        m.mat = MAT_LAMP;
        for r in 1..ROWS - 1 {
            for c in 0..COLS - 1 {
                let k = (r * 7 + c * 11) % 5;
                if k > 2 {
                    continue;
                }
                let n = n(r, c);
                let to = |a: usize, b: usize| sub(self.now[r + a][c + b], self.now[r][c]);
                let off = add(scale(to(1, 0), 0.2 * k as f32), scale(to(0, 1), 0.3));
                let at = add(add(self.now[r][c], off), scale(n, 0.012));
                let (x, y) = (norm(to(0, 1)), norm(to(1, 0)));
                let big = 0.006 + 0.003 * k as f32;
                let p = [
                    add(at, scale(x, big)),
                    add(at, scale(y, big)),
                    sub(at, scale(x, big)),
                    sub(at, scale(y, big)),
                ];
                let light = [0.55, 0.66, 1.0];
                m.quad(p[0], p[1], p[2], p[3], light);
                m.quad(p[3], p[2], p[1], p[0], light);
            }
        }
        m.mat = MAT_MATT;
    }
}

// --- what they wear and carry ----------------------------------------------

/// The skirts of a tunic, belted at the waist: they open as the legs part.
pub fn tunic(m: &mut Mesh, j: &Joints, dress: &Dress) {
    const N: usize = 18;
    m.mat = MAT_MATT;
    let cloth = dress.tunic;
    let spine = norm(sub(j.shoulders, j.hips));
    let right = j.body.right;
    let fwd = norm(cross(spine, right));
    // How far each thigh is out in front.
    let along = |k: usize| sub(lerp(j.hip[k], j.knee[k], 0.72), j.hip[k]);
    let ring = |v: f32, a: f32| -> V3 {
        let (s, c) = a.sin_cos();
        // Each side goes with its own leg, and the front and back with
        // whichever is further that way.
        let side = 0.5 + 0.5 * (s * 1.6).clamp(-1.0, 1.0);
        let (r, l) = (along(0), along(1));
        let own = lerp(l, r, side);
        let far = if dot(r, fwd) * c > dot(l, fwd) * c {
            r
        } else {
            l
        };
        let leg = lerp(own, far, c.abs() * 0.75);
        let waist = add(j.hips, scale(spine, 0.13));
        // Fuller at its corners than an oval, and forward of the hips.
        let full = 1.0 + 0.16 * (2.0 * a).sin().powi(2);
        let out = add(
            scale(right, s * full * (0.16 + 0.085 * v)),
            scale(fwd, 0.022 + c * full * (0.127 + 0.075 * v)),
        );
        let down = add(scale(spine, -0.13 * v.min(0.3) / 0.3), scale(leg, v));
        add(add(waist, down), out)
    };
    let at = |i: usize, k: usize| ring(k as f32 / 5.0, i as f32 / N as f32 * TAU);
    let normal = |i: usize, k: usize| {
        let across = sub(at(i + 1, k), at(i + N - 1, k));
        let down = sub(at(i, (k + 1).min(5)), at(i, k.max(1) - 1));
        norm(cross(across, down))
    };
    let outward = {
        let mid = add(j.hips, scale(spine, 0.05));
        dot(normal(0, 2), sub(at(0, 2), mid)) > 0.0
    };
    let normal = |i: usize, k: usize| scale(normal(i, k), if outward { 1.0 } else { -1.0 });
    for i in 0..N {
        for k in 0..5 {
            let q = [
                (i, k),
                (i + 1, k),
                (i + 1, k + 1),
                (i, k),
                (i + 1, k + 1),
                (i, k + 1),
            ];
            for (i, k) in q {
                m.push(
                    at(i, k),
                    normal(i, k),
                    if k == 5 { dress.trim } else { cloth },
                );
            }
            for &(i, k) in q.iter().rev() {
                let n = normal(i, k);
                m.push(
                    sub(at(i, k), scale(n, 0.006)),
                    scale(n, -1.0),
                    scale(cloth, 0.6),
                );
            }
        }
        let belt = |i: usize| add(at(i, 0), scale(spine, -0.012));
        m.tube(belt(i), belt(i + 1), 0.018, 0.018, 5, dress.strap);
    }
    // A pouch of tinder on the belt.
    let p = add(ring(0.1, 2.2), scale(spine, -0.03));
    m.ellipsoid_in(
        p,
        [fwd, spine, right],
        [0.05, 0.055, 0.035],
        5,
        8,
        scale(dress.strap, 1.5),
    );
}

/// A wide straw hat, down over the ears.
pub fn hat(m: &mut Mesh, j: &Joints, dress: &Dress) {
    if dress.fit.hat > 0 {
        wares::hat(m, j, dress.fit.hat);
        return;
    }
    let straw = dress.hat;
    let [f, u, r] = j.head_axes;
    let at = |up: f32| add(j.head, add(scale(u, up), scale(f, -0.012)));
    let ring = |up: f32, radius: f32, k: usize, n: usize| {
        let a = k as f32 / n as f32 * TAU;
        add(
            at(up),
            add(scale(f, a.cos() * radius), scale(r, a.sin() * radius)),
        )
    };
    m.mat = MAT_MATT;
    const N: usize = 20;
    let rings: [(f32, f32, V3); 6] = [
        (0.015, 0.315, scale(straw, 0.8)),
        (0.055, 0.25, straw),
        (0.095, 0.185, scale(straw, 1.1)),
        (0.125, 0.165, dress.band),
        (0.195, 0.10, scale(straw, 1.15)),
        (0.262, 0.004, scale(straw, 1.25)),
    ];
    for w in rings.windows(2) {
        let ((y0, r0, _), (y1, r1, c)) = (w[0], w[1]);
        for k in 0..N {
            let (a, b) = (ring(y0, r0, k, N), ring(y0, r0, k + 1, N));
            let (d, e) = (ring(y1, r1, k, N), ring(y1, r1, k + 1, N));
            // Plaited: every other strip a shade darker.
            let c = scale(c, if k % 2 == 0 { 1.0 } else { 0.9 });
            m.tri(a, e, b, c);
            m.tri(a, d, e, c);
        }
    }
    for k in 0..N {
        let (a, b) = (ring(0.008, 0.313, k, N), ring(0.008, 0.313, k + 1, N));
        let (d, e) = (ring(0.045, 0.11, k, N), ring(0.045, 0.11, k + 1, N));
        m.quad(a, b, e, d, scale(straw, 0.45));
    }
}

/// The lantern, hung from `from`: where its light is.
pub fn lantern(m: &mut Mesh, from: V3, swing: V3, bright: f32, dress: &Dress) -> V3 {
    let looks = &dress.fit;
    let burns = wares::FLAMES[looks.flame].burns;
    let down = norm(add([0.0, -1.0, 0.0], swing));
    let at = |d: f32| add(from, scale(down, d));
    wares::lamp(m, at, looks.lamp, scale(burns, 0.75 * bright));
    wares::lantern_fittings(m, at, looks.lantern, burns, looks.time);
    at(0.235)
}

/// The glider: a sail of cloth over their head, `open` from 0 to 1.
/// Wider, then swept like a swallow, then with streamers, as it is bettered.
pub fn glider(m: &mut Mesh, moves: &Moves, dress: &Dress) {
    let looks = &dress.fit;
    let (lean, dive, open, time) = (moves.lean, moves.dive, moves.glide, moves.time);
    let heading = moves.heading;
    let level = f32::from(looks.glider);
    let f = frame(heading, lean);
    let bar = |z: f32| f.at(BAR[0], BAR[1], z);
    let wood = [0.2, 0.1, 0.045];
    m.mat = MAT_MATT;
    m.tube(bar(-0.62), bar(0.62), 0.018, 0.018, 6, wood);
    const N: usize = 14;
    const K: usize = 5;
    let tip = (0.1 + 0.9 * open) * (2.35 + 0.22 * level);
    // Swept further back at the tips, and forked behind.
    let sweep = 0.75 + 0.2 * (level - 1.0).max(0.0);
    let fork = 0.32 * (level - 1.0).clamp(0.0, 1.0);
    let (ds, dc) = (0.10 + 0.35 * dive).sin_cos();
    let sail = |i: usize, k: usize| -> V3 {
        let u = i as f32 / N as f32 * 2.0 - 1.0;
        let v = k as f32 / K as f32;
        // Swept back to its tips, bellied along its depth.
        let notch = fork * ((1.0 - 3.0 * u.abs()).max(0.0) - 0.8 * (PI * u).sin().powi(2));
        let chord = 1.55 * (1.0 - 0.62 * u * u) - notch;
        let x = 0.75 - sweep * u * u - chord * v;
        let belly = 0.20 * (PI * v.min(0.98)).sin() * (1.0 - 0.5 * u * u);
        let flap = 0.025 * v * (time * 13.0 + u * 7.0).sin();
        let y = 0.78 - 0.55 * u * u + belly + flap;
        f.at(
            BAR[0] + (x * dc + y * ds) * (0.3 + 0.7 * open),
            BAR[1] + (y * dc - x * ds) * (0.25 + 0.75 * open),
            u * tip,
        )
    };
    for i in 0..N {
        for k in 0..K {
            let across = (i as f32 + 0.5) / N as f32 * 2.0 - 1.0;
            let stripe = wares::sail_colour(looks.sail, across, (k as f32 + 0.5) / K as f32);
            let (a, b, c, d) = (
                sail(i, k),
                sail(i + 1, k),
                sail(i + 1, k + 1),
                sail(i, k + 1),
            );
            let n = norm(cross(sub(d, a), sub(b, a)));
            let n = if dot(n, f.up) < 0.0 {
                scale(n, -1.0)
            } else {
                n
            };
            for p in [a, b, c, a, c, d] {
                m.push(add(p, scale(n, 0.008)), n, stripe);
            }
            for p in [a, c, b, a, d, c] {
                m.push(sub(p, scale(n, 0.008)), scale(n, -1.0), scale(stripe, 0.75));
            }
        }
    }
    for (i, z) in [(1, -0.6), (4, -0.45), (N - 4, 0.45), (N - 1, 0.6)] {
        for k in [0, K - 1] {
            m.tube(bar(z), sail(i, k), 0.006, 0.006, 3, [0.5, 0.45, 0.36]);
        }
    }
    for i in 0..N {
        m.tube(sail(i, 0), sail(i + 1, 0), 0.022, 0.022, 5, wood);
    }
    if looks.glider >= 2 {
        let c = dress.trim;
        let back = scale(f.fwd, -1.0);
        for i in [0, N] {
            let long = open * (1.3 + 0.5 * (level - 2.0));
            wares::streamer(m, sail(i, K), [f.right, f.up, back], long, time, c);
        }
    }
    if looks.glider >= 3 {
        // Lights at its tips and along its front edge.
        m.mat = MAT_LAMP;
        let burns = wares::FLAMES[looks.flame].burns;
        for i in [0, 3, N - 3, N] {
            let at = sail(i, 0);
            m.ellipsoid_in(at, [f.fwd, f.up, f.right], [0.045; 3], 5, 7, burns);
        }
        m.mat = MAT_MATT;
    }
}

/// The boat, with a lantern at its bow: made once, turned as it floats.
pub struct Boat {
    hull: Mesh,
    fit: Looks,
}

impl Default for Boat {
    fn default() -> Self {
        Boat::fitted(&Dress::default())
    }
}

impl Boat {
    /// The boat as she is with what has been bought for her.
    fn fitted(dress: &Dress) -> Boat {
        let fit = dress.fit;
        let mut hull = lakeside::rowboat();
        hull.mat = MAT_MATT;
        let wood = [0.2, 0.1, 0.045];
        hull.tube([1.7, 0.45, 0.0], [1.95, 1.5, 0.0], 0.03, 0.022, 6, wood);
        hull.tube([1.95, 1.5, 0.0], [2.35, 1.55, 0.0], 0.022, 0.016, 6, wood);
        lantern(&mut hull, [2.33, 1.54, 0.0], [0.0; 3], 1.0, dress);
        // A pennant at the stern.
        hull.tube([-2.0, 0.45, 0.0], [-2.1, 1.9, 0.0], 0.02, 0.014, 6, wood);
        let [a, b, c] = [[-2.1, 1.88, 0.0], [-2.1, 1.6, 0.0], [-2.85, 1.72, 0.04]];
        hull.tri(a, b, c, dress.cape);
        hull.tri(a, c, b, scale(dress.cape, 0.8));
        hull.v.extend(wares::boat_fittings(fit.boat, fit.sail).v);
        Boat { hull, fit }
    }

    /// Made afresh when what is fitted to her has changed.
    pub fn fit(&mut self, dress: &Dress) {
        let same = |a: &Looks, b: &Looks| {
            (a.boat, a.sail, a.flame, a.lantern) == (b.boat, b.sail, b.flame, b.lantern)
        };
        if !same(&self.fit, &dress.fit) {
            *self = Boat::fitted(dress);
        }
    }

    pub fn paint(&self, m: &mut Mesh, f: &Frame) {
        for v in self.hull.v.chunks_exact(VERTEX_STRIDE) {
            let p = f.at(v[0], v[1], v[2]);
            let n = f.dir(v[3], v[4], v[5]);
            m.mat = v[9];
            m.push(p, n, [v[6], v[7], v[8]]);
        }
        m.mat = MAT_MATT;
    }
}

/// Where the lantern hangs from: the right hand, or the glider's bar.
pub fn lantern_hook(j: &Joints, m: &Moves) -> V3 {
    let f = frame(m.heading, m.lean);
    let bar = f.at(BAR[0], BAR[1], 0.0);
    let hand = add(j.grip[0], [0.0, -0.01, 0.0]);
    lerp(hand, bar, smoothstep(0.4, 0.8, m.glide))
}
