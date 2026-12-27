//! What leads the way on some of the quests, and what answers from the sea:
//! a jackdaw with something shiny, its nest, a silk moth, the rings a sound
//! makes, and boats that talk with a light.

use super::super::mesh::{Mesh, MAT_GLOSS, MAT_LAMP, MAT_MATT, MAT_PAPER};
use super::super::riviera;
use super::math::*;
use std::f32::consts::{PI, TAU};

const UPRIGHT: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const GOLD: V3 = [1.0, 0.62, 0.20];

/// Which way something faces: forward, up and to its right, heading from
/// north towards east (north is -z).
fn facing(heading: f32) -> [V3; 3] {
    let (s, c) = heading.sin_cos();
    [[s, 0.0, -c], [0.0, 1.0, 0.0], [c, 0.0, s]]
}

fn put(p: V3, [f, u, r]: [V3; 3], at: V3) -> V3 {
    add(
        p,
        add(add(scale(f, at[0]), scale(u, at[1])), scale(r, at[2])),
    )
}

/// A jackdaw at `p`: `fly` is 1 on the wing and 0 on its feet, `hoard`
/// whether it has something in its beak.
pub fn jackdaw(m: &mut Mesh, p: V3, heading: f32, fly: f32, hoard: bool, t: f32) {
    let axes = facing(heading);
    // (Larger than life, for it is dark, and it is small.)
    let k = 1.5;
    let hop = (1.0 - fly) * 0.05 * (t * 5.0).sin().max(0.0);
    let at = |x: f32, y: f32, z: f32| put(p, axes, [k * x, k * (y + hop), k * z]);
    let [f, u, r] = axes;
    let body = [
        norm(add(f, scale(u, 0.34 * (1.0 - fly)))),
        norm(add(u, scale(f, -0.34 * (1.0 - fly)))),
        r,
    ];
    let (coal, cowl) = ([0.030, 0.032, 0.045], [0.105, 0.112, 0.135]);
    m.mat = MAT_GLOSS;
    m.ellipsoid_in(
        at(0.0, 0.16, 0.0),
        body,
        [0.15 * k, 0.075 * k, 0.07 * k],
        7,
        10,
        coal,
    );
    // It looks one way, and then the other.
    let look = (1.0 - fly) * 0.6 * ((t * 0.9).sin() * 3.0).clamp(-1.0, 1.0);
    let head = at(0.13, 0.25 - 0.06 * fly, 0.02 * look);
    m.ellipsoid_in(head, body, [0.058 * k, 0.05 * k, 0.05 * k], 6, 9, cowl);
    let beak = norm(add(f, scale(r, look)));
    m.tube(
        add(head, scale(beak, 0.04 * k)),
        add(head, scale(beak, 0.115 * k)),
        0.018 * k,
        0.004 * k,
        6,
        coal,
    );
    m.mat = MAT_LAMP;
    for z in [-1.0, 1.0] {
        let eye = add(head, add(scale(beak, 0.03 * k), scale(r, 0.044 * k * z)));
        m.ellipsoid_in(eye, UPRIGHT, [0.010 * k; 3], 3, 5, [0.62, 0.72, 0.78]);
    }
    m.mat = MAT_MATT;
    let both = |m: &mut Mesh, a: V3, b: V3, c: V3, colour: V3| {
        m.tri(a, b, c, colour);
        m.tri(c, b, a, scale(colour, 0.8));
    };
    // Tail and wings.
    both(
        m,
        at(-0.12, 0.15, 0.0),
        at(-0.31, 0.11, 0.05),
        at(-0.31, 0.11, -0.05),
        coal,
    );
    let beat = (t * 17.0).sin();
    for z in [-1.0, 1.0] {
        if fly > 0.3 {
            let (tip, mid) = (0.20 * beat, 0.09 * beat);
            let wrist = at(0.09, 0.2 + mid, 0.22 * z);
            both(
                m,
                at(0.08, 0.19, 0.04 * z),
                wrist,
                at(-0.10, 0.18, 0.05 * z),
                coal,
            );
            both(
                m,
                wrist,
                at(-0.07, 0.2 + mid, 0.24 * z),
                at(-0.10, 0.18, 0.05 * z),
                coal,
            );
            both(
                m,
                wrist,
                at(-0.03, 0.2 + tip, 0.46 * z),
                at(-0.07, 0.2 + mid, 0.24 * z),
                coal,
            );
        } else {
            both(
                m,
                at(0.07, 0.21, 0.066 * z),
                at(-0.22, 0.12, 0.03 * z),
                at(-0.02, 0.10, 0.076 * z),
                coal,
            );
            m.tube(
                at(0.01, 0.10, 0.03 * z),
                at(0.02, 0.0, 0.035 * z),
                0.008 * k,
                0.007 * k,
                4,
                coal,
            );
        }
    }
    if hoard {
        let shiny = add(head, scale(beak, 0.13 * k));
        m.mat = MAT_LAMP;
        m.torus(shiny, r, 0.045 * k, 0.014 * k, 10, 5, GOLD);
        m.mat = MAT_MATT;
    }
}

/// Where a jackdaw keeps what it likes: `full` with the mill's cogs in it.
pub fn nest(m: &mut Mesh, p: V3, full: bool, t: f32) {
    m.mat = MAT_MATT;
    let twig = [0.13, 0.085, 0.045];
    for k in 0..46 {
        let a = k as f32 * 2.399;
        let (r, y) = (0.42 + 0.09 * (a * 3.1).sin(), 0.05 + 0.06 * (k % 5) as f32);
        let to = a + 0.75 + 0.2 * (a * 5.0).cos();
        let from = add(p, [r * a.cos(), y, r * a.sin()]);
        let end = add(
            p,
            [
                r * 1.06 * to.cos(),
                y + 0.05 * (a * 7.0).sin(),
                r * 1.06 * to.sin(),
            ],
        );
        m.tube(
            from,
            end,
            0.014,
            0.008,
            4,
            scale(twig, 0.8 + 0.35 * (a * 1.7).sin().abs()),
        );
    }
    m.ellipsoid_in(
        add(p, [0.0, 0.05, 0.0]),
        UPRIGHT,
        [0.4, 0.07, 0.4],
        4,
        14,
        [0.09, 0.075, 0.045],
    );
    // Buttons, a spoon, half a spectacle.
    m.mat = MAT_GLOSS;
    for k in 0..7 {
        let a = k as f32 * 2.1;
        let at = add(p, [0.22 * a.cos(), 0.125, 0.22 * a.sin()]);
        let c = [[0.5, 0.33, 0.1], [0.4, 0.42, 0.45], [0.34, 0.08, 0.06]][k % 3];
        m.ellipsoid_in(at, UPRIGHT, [0.035, 0.012, 0.035], 3, 8, c);
    }
    if full {
        for k in 0..3 {
            let a = k as f32 * TAU / 3.0 + 0.4;
            let lean = norm([0.5 * a.cos(), 1.0, 0.5 * a.sin()]);
            let at = add(p, [0.16 * a.cos(), 0.2 + 0.03 * k as f32, 0.16 * a.sin()]);
            m.torus(at, lean, 0.13, 0.028, 16, 5, [0.46, 0.27, 0.07]);
        }
        m.mat = MAT_LAMP;
        for k in 0..4 {
            let a = t * 0.9 + k as f32 * PI / 2.0;
            let at = add(
                p,
                [
                    0.34 * a.cos(),
                    0.42 + 0.08 * (a * 2.0).sin(),
                    0.34 * a.sin(),
                ],
            );
            m.ellipsoid_in(at, UPRIGHT, [0.016; 3], 3, 5, GOLD);
        }
    }
    m.mat = MAT_MATT;
}

/// A silk moth that carries its own light, as bright as `glow`.
pub fn moth(m: &mut Mesh, p: V3, heading: f32, fly: f32, glow: f32, t: f32) {
    let axes = facing(heading);
    let float = 0.9 + 0.13 * (t * 1.9).sin() + 0.06 * (t * 5.3).sin() * fly;
    let at = |x: f32, y: f32, z: f32| put(p, axes, [x, y + float, z]);
    let pale = [0.86, 0.80, 0.66];
    m.mat = MAT_MATT;
    m.ellipsoid_in(at(0.0, 0.0, 0.0), axes, [0.11, 0.04, 0.04], 5, 8, pale);
    // (Slowly, at rest: open and shut.)
    let beat = if fly > 0.3 {
        (t * 11.0).sin()
    } else {
        0.35 + 0.45 * (t * 1.5).sin()
    };
    let lift = 0.55 * beat;
    m.mat = MAT_PAPER;
    let wing = scale(pale, 0.35 + 0.95 * glow);
    let edge = scale([0.80, 0.46, 0.33], 0.35 + 0.85 * glow);
    for z in [-1.0, 1.0] {
        let up = |x: f32, out: f32| at(x, out * lift, out * z);
        let mut two = |a: V3, b: V3, c: V3, colour: V3| {
            m.tri(a, b, c, colour);
            m.tri(c, b, a, colour);
        };
        two(up(0.05, 0.02), up(0.20, 0.36), up(0.02, 0.30), wing);
        two(up(0.05, 0.02), up(0.02, 0.30), up(-0.05, 0.03), wing);
        two(up(0.20, 0.36), up(0.13, 0.40), up(0.02, 0.30), edge);
        two(up(-0.02, 0.02), up(-0.03, 0.27), up(-0.21, 0.22), wing);
        two(up(-0.02, 0.02), up(-0.21, 0.22), up(-0.10, 0.03), wing);
        two(up(-0.03, 0.27), up(-0.16, 0.28), up(-0.21, 0.22), edge);
    }
    m.mat = MAT_LAMP;
    for k in 0..5 {
        // The dust it sheds.
        let age = (t * 0.6 + k as f32 / 5.0).fract();
        let a = k as f32 * 2.6;
        let at = at(-0.12 - 0.5 * age * fly, -0.75 * age, 0.12 * a.sin());
        let r = 0.022 * (1.0 - age) * glow;
        m.ellipsoid_in(at, UPRIGHT, [r; 3], 3, 5, [1.0, 0.82, 0.52]);
    }
    let r = 0.05 + 0.03 * glow;
    m.ellipsoid_in(
        at(0.0, 0.0, 0.0),
        axes,
        [r * 1.8, r, r],
        4,
        7,
        scale([1.0, 0.8, 0.5], 0.15 + glow),
    );
    m.mat = MAT_MATT;
}

/// A sound going out over the ground, `age` seconds after it was made.
pub fn sounding(m: &mut Mesh, p: V3, age: f32) {
    m.mat = MAT_LAMP;
    for k in 0..3 {
        let s = age - 0.24 * k as f32;
        if s <= 0.0 || s >= 1.3 {
            continue;
        }
        let gone = s / 1.3;
        let c = scale([0.62, 0.80, 0.92], 0.9 * (1.0 - gone));
        let thick = 0.028 * (1.0 - gone) + 0.004;
        m.torus(
            add(p, [0.0, 0.35, 0.0]),
            [0.0, 1.0, 0.0],
            0.4 + 4.6 * gone,
            thick,
            36,
            4,
            c,
        );
    }
    m.mat = MAT_MATT;
}

/// A fishing boat at sea, and how its lamp burns when it speaks.
pub fn boat(m: &mut Mesh, p: V3, k: usize, heading: f32, lit: bool, t: f32) {
    thread_local! {
        static BOATS: [Mesh; 2] = [riviera::fishing_boat(true), riviera::fishing_boat(false)];
    }
    let own = t + 2.1 * k as f32;
    let p = add(p, [0.0, 0.10 * (own * 1.1).sin(), 0.0]);
    BOATS.with(|b| super::people::set(m, &b[k % 2], p, heading, 1.0));
    let lamp = add(p, [0.0, 4.5, 0.0]);
    m.mat = MAT_LAMP;
    let (r, c) = if lit {
        (1.5, [1.0, 0.86, 0.56])
    } else {
        (0.16, [0.30, 0.20, 0.09])
    };
    m.ellipsoid_in(lamp, UPRIGHT, [r; 3], 8, 12, c);
    if lit {
        // Its track on the water.
        for k in 0..6 {
            let at = add(
                p,
                [
                    0.35 * (own * 2.0 + k as f32).sin(),
                    0.05,
                    1.6 + 1.5 * k as f32,
                ],
            );
            m.ellipsoid_in(
                at,
                UPRIGHT,
                [0.6, 0.02, 0.35],
                3,
                8,
                scale(c, 0.7 - 0.09 * k as f32),
            );
        }
    }
    m.mat = MAT_MATT;
}

/// The lamp at the lighthouse's foot, turned to the sea when `lit`.
pub fn shutter(m: &mut Mesh, p: V3, heading: f32, lit: bool) {
    let axes = facing(heading);
    let at = |x: f32, y: f32, z: f32| put(p, axes, [x, y, z]);
    let (wood, brass) = ([0.20, 0.10, 0.045], [0.46, 0.27, 0.07]);
    m.mat = MAT_MATT;
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0;
        m.tube(
            at(0.42 * a.cos(), -0.2, 0.42 * a.sin()),
            at(0.0, 1.05, 0.0),
            0.035,
            0.028,
            6,
            wood,
        );
    }
    m.mat = MAT_GLOSS;
    m.tube(
        at(-0.24, 1.25, 0.0),
        at(0.2, 1.25, 0.0),
        0.2,
        0.24,
        16,
        brass,
    );
    m.torus(at(0.2, 1.25, 0.0), axes[0], 0.25, 0.025, 18, 5, brass);
    m.tube(
        at(-0.05, 1.45, 0.0),
        at(-0.05, 1.6, 0.0),
        0.07,
        0.05,
        8,
        brass,
    );
    m.mat = MAT_LAMP;
    let (r, c) = if lit {
        (0.23, [1.0, 0.84, 0.5])
    } else {
        (0.2, [0.12, 0.10, 0.08])
    };
    m.ellipsoid_in(at(0.21, 1.25, 0.0), axes, [0.05, r, r], 5, 14, c);
    if lit {
        let far = |s: f32, k: f32| at(0.3 + 34.0 * k, 1.25 + 1.3 * k * s, 0.0);
        // A thread of light, out to sea.
        m.tube(far(0.0, 0.0), far(0.6, 1.0), 0.06, 0.012, 6, scale(c, 0.8));
    }
    m.mat = MAT_MATT;
}
