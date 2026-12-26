//! What was built in the Midwinter scenery, in metres like the other
//! houses (a building's front, +z, faces the road): the red farmhouse, the
//! tarred log house, the storehouse on its posts, the stave church, the
//! fishing hut on the fjord and its boat. Snow lies thick on their roofs,
//! turf and birch bark showing under its edge.

use super::buildings::{Side, Stuff, FOUNDATION};
use super::math::*;
use super::mesh::{
    noise3, rnd, sheet, Mesh, MAT_BOARDS, MAT_GLOSS, MAT_LAMP, MAT_LOGS, MAT_MATT, MAT_RUBBLE,
    MAT_SHINGLES, MAT_WINDOW,
};
use super::mix3;
use super::winter::SNOW;

/// The oxide red every farm is painted with, from the copper mines' waste.
const RED: V3 = [0.27, 0.042, 0.025];
/// Pine tar: brown where it is new, black where it is old.
const TAR: V3 = [0.062, 0.036, 0.024];
const TAR_LOGS: V3 = [0.1, 0.062, 0.04];
const TRIM: V3 = [0.62, 0.58, 0.49];
const FIELDSTONE: V3 = [0.17, 0.168, 0.172];
const TURF: V3 = [0.115, 0.085, 0.04];
const BARK: V3 = [0.5, 0.42, 0.33];
const LAMPLIGHT: V3 = [1.0, 0.56, 0.19];

impl Mesh {
    /// Snow lying on a gabled roof along x from `x0` to `x1`, reaching
    /// `half` to either side at height `eave`, its ridge at `ridge`: `thick`
    /// deep, sagging over the edges, rounded over the ridge.
    fn snowed(
        &mut self,
        (x0, x1): (f32, f32),
        half: f32,
        eave: f32,
        ridge: f32,
        thick: f32,
        seed: u32,
    ) {
        // (Where across the slope, in shares of `half`, and how much of its
        // depth is there.)
        let across: [(f32, f32); 11] = [
            (-1.0, 0.0),
            (-1.05, 0.45),
            (-0.98, 0.92),
            (-0.72, 1.0),
            (-0.36, 1.0),
            (0.0, 1.0),
            (0.36, 1.0),
            (0.72, 1.0),
            (0.98, 0.92),
            (1.05, 0.45),
            (1.0, 0.0),
        ];
        let n = ((x1 - x0) / 0.95).ceil() as usize + 4;
        let along = |j: usize| -> (f32, f32) {
            match j {
                0 => (x0 + 0.02, 0.0),
                1 => (x0 - 0.06, 0.5),
                2 => (x0 + 0.1, 0.95),
                _ if j + 2 == n => (x1 - 0.1, 0.95),
                _ if j + 1 == n => (x1 + 0.06, 0.5),
                _ if j == n => (x1 - 0.02, 0.0),
                _ => (x0 + (x1 - x0) * (j - 2) as f32 / (n - 4) as f32, 1.0),
            }
        };
        self.mat = MAT_MATT;
        sheet(
            self,
            (across.len() - 1, n),
            false,
            false,
            |i, j| {
                let ((u, a), (x, b)) = (across[i], along(j));
                let deep = a.min(b);
                // (Rounded over the ridge, by the same hand's breadth however
                // steep the roof.)
                let round = 0.12 / (ridge - eave);
                let r = (u * u + round * round).sqrt().min(1.06);
                let lump = 1.0 + 0.34 * noise3([x * 0.55, u * 2.1, 0.5], seed);
                let edge = if a < 0.95 {
                    0.09 * noise3([x * 1.3, u, 3.0], seed + 1)
                } else {
                    0.0
                };
                [
                    x,
                    ridge - (ridge - eave) * r + thick * deep * lump + 0.01 - edge.abs(),
                    half * u + edge * u.signum(),
                ]
            },
            |_, _, _, _| SNOW,
        );
    }

    /// Turf along the edge of a roof, over a strip of birch bark: what shows
    /// under the snow.
    fn turf_edge(&mut self, (x0, x1): (f32, f32), half: f32, eave: f32, ridge: f32) {
        self.mat = MAT_MATT;
        for s in [-1.0f32, 1.0] {
            let z = s * half;
            let n = ((x1 - x0) / 0.5) as usize;
            for k in 0..n {
                let x = x0 + (x1 - x0) * k as f32 / n as f32;
                let w = (x1 - x0) / n as f32;
                let own = rnd(1301, k as u32, (s > 0.0) as u32);
                self.cuboid(
                    [x, eave + 0.02, (z - s * 0.3).min(z)],
                    [x + w, eave + 0.17 + 0.05 * own, (z - s * 0.3).max(z)],
                    scale(TURF, 0.7 + 0.6 * own),
                );
            }
            // The pole that keeps it from sliding off, on its hooks.
            let y = eave + 0.05;
            self.tube(
                [x0 - 0.1, y, z + s * 0.1],
                [x1 + 0.1, y, z + s * 0.1],
                0.06,
                0.055,
                6,
                TAR_LOGS,
            );
            self.cuboid(
                [x0, eave - 0.03, z.min(z + s * 0.05)],
                [x1, eave + 0.02, z.max(z + s * 0.05)],
                BARK,
            );
        }
        // Up the gables, barge boards crossed at the top.
        for x in [x0 - 0.02, x1 + 0.02] {
            for s in [-1.0f32, 1.0] {
                let up = (ridge - eave) / half;
                let (a, b) = (
                    [x, eave + 0.02, s * half],
                    [x, ridge + 0.5 * up + 0.16, -s * 0.38],
                );
                self.tube(a, b, 0.1, 0.085, 4, scale(TAR, 1.3));
            }
        }
    }

    /// Icicles along an edge at height `y`, `z` out, from `x0` to `x1`.
    fn icicles(&mut self, (x0, x1): (f32, f32), y: f32, z: f32, seed: u32) {
        self.mat = MAT_GLOSS;
        let n = ((x1 - x0) * 2.4) as u32;
        for k in 0..n {
            let q = |s: u32| rnd(seed + s, k, 7);
            if q(0) < 0.42 {
                continue;
            }
            let x = x0 + (x1 - x0) * (k as f32 + q(1)) / n as f32;
            let l = 0.12 + 0.42 * q(2) * q(2);
            self.tube([x, y, z], [x, y - l, z], 0.026, 0.002, 4, [0.5, 0.64, 0.74]);
        }
        self.mat = MAT_MATT;
    }

    /// Firewood stacked against the wall on `side`, `d` out, from `u0` to
    /// `u1`: the cut ends of split birch, snow on the top row.
    fn birch_wood(&mut self, side: Side, u0: f32, u1: f32, d: f32) {
        self.block(
            side,
            u0,
            u1,
            0.0,
            1.05,
            d + 0.05,
            d + 0.46,
            [0.06, 0.045, 0.035],
        );
        self.block(
            side,
            u0 - 0.04,
            u1 + 0.04,
            1.05,
            1.24,
            d + 0.02,
            d + 0.56,
            SNOW,
        );
        let r = 0.1;
        for row in 0..6u32 {
            let shift = if row % 2 == 0 { 0.0 } else { r };
            for k in 0..((u1 - u0 - shift) / (2.0 * r)) as u32 {
                let q = |n: u32| rnd(1307 + n, k, row);
                let c = super::buildings::at(
                    side,
                    u0 + shift + r * (2 * k + 1) as f32,
                    0.1 + 0.17 * row as f32,
                    d + 0.47 + 0.05 * q(1),
                );
                let out = super::buildings::at(side, 0.0, 0.0, 1.0);
                self.disc(
                    c,
                    r * (0.82 + 0.18 * q(2)),
                    out,
                    6,
                    scale([0.42, 0.3, 0.18], 0.6 + 0.6 * q(0)),
                );
            }
        }
    }

    /// White corner boards on a house `hx` by `hz`, up to `top`.
    fn corner_boards(&mut self, hx: f32, hz: f32, y: f32, top: f32) {
        for x in [-hx, hx] {
            for z in [-hz, hz] {
                let p = 0.035;
                self.cuboid(
                    [
                        x.min(x - x.signum() * 0.17) - p,
                        y,
                        z.min(z - z.signum() * 0.17) - p,
                    ],
                    [
                        x.max(x - x.signum() * 0.17) + p,
                        top,
                        z.max(z - z.signum() * 0.17) + p,
                    ],
                    TRIM,
                );
            }
        }
    }

    /// Logs crossed at the corners of a house `hx` by `hz`, from `y` to
    /// `top`.
    fn crossed_logs(&mut self, hx: f32, hz: f32, y: f32, top: f32, col: V3) {
        let (h, mut k) = (0.3, (y / 0.3).ceil() as i32);
        while (k as f32 + 1.0) * h < top {
            let at = (k as f32 + 0.5) * h;
            let out = 0.34;
            let r = 0.135;
            for x in [-hx, hx] {
                for z in [-hz, hz] {
                    let (sx, sz) = (x.signum(), z.signum());
                    if k % 2 == 0 {
                        self.tube(
                            [x - sx * 0.1, at, z - sz * 0.04],
                            [x + sx * out, at, z - sz * 0.04],
                            r,
                            r,
                            7,
                            col,
                        );
                        self.disc(
                            [x + sx * out, at, z - sz * 0.04],
                            r,
                            [sx, 0.0, 0.0],
                            7,
                            scale(col, 1.7),
                        );
                    } else {
                        self.tube(
                            [x - sx * 0.04, at, z - sz * 0.1],
                            [x - sx * 0.04, at, z + sz * out],
                            r,
                            r,
                            7,
                            col,
                        );
                        self.disc(
                            [x - sx * 0.04, at, z + sz * out],
                            r,
                            [0.0, 0.0, sz],
                            7,
                            scale(col, 1.7),
                        );
                    }
                }
            }
            k += 1;
        }
    }
}

/// The farmhouse: red boards and white corners, two rows of lit windows, a
/// porch with a bench in it, and snow a foot deep on the turf.
pub fn red_house() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge, over) = (11.0, 6.6, 4.3, 7.2, 0.55);
    let stuff = Stuff {
        walls: MAT_BOARDS,
        roof: MAT_MATT,
        footing: (FIELDSTONE, MAT_RUBBLE),
    };
    m.gabled_in(len, dep, wall, ridge, over, RED, 0.5, &stuff);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    let slope = (ridge - wall) / hz;
    let eave = wall - over * slope + 0.18;
    m.corner_boards(hx, hz, 0.5, wall - 0.05);
    m.turf_edge((-hx - over, hx + over), hz + over, eave, ridge + 0.18);
    m.snowed(
        (-hx - over + 0.05, hx + over - 0.05),
        hz + over - 0.06,
        eave + 0.16,
        ridge + 0.3,
        0.34,
        21,
    );
    for (k, u) in [-4.0f32, -2.2, 2.2, 4.0].into_iter().enumerate() {
        m.window(Side::Front, u, 0.95, 1.2, 2.35, hz, k != 1, None);
        m.window(Side::Front, u, 0.8, 3.0, 3.85, hz, k == 2, None);
        m.window(Side::Back, u, 0.9, 1.25, 2.3, hz, k == 1, None);
    }
    for (side, lit) in [(Side::East, true), (Side::West, false)] {
        m.window(side, -1.3, 0.9, 1.25, 2.3, hx, lit, None);
        m.window(side, 1.3, 0.9, 1.25, 2.3, hx, !lit, None);
        m.window(side, 0.0, 0.85, 4.2, 5.2, hx, lit, None);
    }
    // The porch: posts, a gable of its own, a step.
    let (w, out) = (1.35, hz + 1.7);
    m.mat = MAT_RUBBLE;
    m.cuboid([-w, -FOUNDATION, hz], [w, 0.32, out], FIELDSTONE);
    m.mat = MAT_MATT;
    m.block(
        Side::Front,
        -0.9,
        0.9,
        -FOUNDATION,
        0.16,
        out,
        out + 0.42,
        scale(FIELDSTONE, 1.1),
    );
    for x in [-w + 0.1, w - 0.1] {
        for z in [hz + 0.1, out - 0.1] {
            m.tube([x, 0.3, z], [x, 2.62, z], 0.085, 0.075, 6, TRIM);
        }
        m.cuboid([x - 0.03, 1.0, hz], [x + 0.03, 1.1, out - 0.1], TRIM);
        m.cuboid([x - 0.03, 0.4, hz], [x + 0.03, 0.95, out - 0.1], RED);
    }
    gable_forward(&mut m, |p| {
        p.mat = MAT_BOARDS;
        p.shingled(hz - 0.3, out, w, 2.6, 0.95, 0.25, scale(TAR, 1.4), RED);
        p.snowed((hz - 0.05, out + 0.24), w + 0.22, 2.55, 3.72, 0.24, 23);
    });
    m.icicles((-w, w), 2.62, out + 0.2, 1311);
    door(&mut m, 0.0, 1.05, 2.15, hz, [0.05, 0.12, 0.1], 0.32);
    hanging_lantern(&mut m, [0.0, 2.5, out - 0.25]);
    m.icicles((-hx, -w - 0.4), eave, hz + over + 0.02, 1313);
    m.icicles((w + 0.4, hx), eave, hz + over + 0.02, 1317);
    m.birch_wood(Side::Back, -1.6, 2.4, hz);
    m.chimney(1.2, 0.0, ridge - 1.0, ridge + 1.25);
    m.cuboid([0.8, ridge + 1.39, -0.4], [1.6, ridge + 1.52, 0.4], SNOW);
    m
}

/// The log house, black with tar: low, its turf roof nearly to the ground
/// behind, one door and a few small windows.
pub fn tar_house() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge, over) = (9.4, 6.0, 2.75, 5.0, 0.75);
    let stuff = Stuff {
        walls: MAT_LOGS,
        roof: MAT_MATT,
        footing: (FIELDSTONE, MAT_RUBBLE),
    };
    m.gabled_in(len, dep, wall, ridge, over, TAR_LOGS, 0.4, &stuff);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    let slope = (ridge - wall) / hz;
    let eave = wall - over * slope + 0.18;
    m.crossed_logs(hx, hz, 0.4, wall, scale(TAR_LOGS, 1.1));
    // Boards up the gables, over a beam.
    m.mat = MAT_MATT;
    for side in [Side::East, Side::West] {
        m.block(
            side,
            -hz,
            hz,
            wall - 0.06,
            wall + 0.14,
            hx,
            hx + 0.1,
            scale(TAR, 1.1),
        );
        m.window(side, 0.0, 0.6, 3.25, 3.9, hx, side == Side::East, None);
    }
    m.turf_edge((-hx - over, hx + over), hz + over, eave, ridge + 0.18);
    m.snowed(
        (-hx - over + 0.05, hx + over - 0.05),
        hz + over - 0.06,
        eave + 0.16,
        ridge + 0.3,
        0.42,
        29,
    );
    for (k, u) in [-3.3f32, -1.75, 2.0, 3.45].into_iter().enumerate() {
        m.window(Side::Front, u, 0.75, 1.15, 1.9, hz + 0.05, k != 3, None);
    }
    for u in [-2.4f32, 2.4] {
        m.window(Side::Back, u, 0.7, 1.2, 1.85, hz + 0.05, u > 0.0, None);
    }
    door(&mut m, 0.0, 1.0, 1.95, hz + 0.05, [0.25, 0.045, 0.03], 0.1);
    m.lamp(Side::Front, 0.85, 1.95, hz + 0.05);
    m.icicles((-hx, hx), eave, hz + over + 0.02, 1327);
    m.birch_wood(Side::West, -1.7, 1.2, hx + 0.05);
    // Skis and a sledge leaning by the door.
    m.mat = MAT_MATT;
    for (x, l) in [(-0.95f32, 2.1f32), (-1.1, 2.05)] {
        m.tube(
            [x, 0.0, hz + 0.75],
            [x - 0.12, l, hz + 0.2],
            0.045,
            0.035,
            4,
            [0.33, 0.2, 0.1],
        );
    }
    m.chimney(-1.4, 0.0, ridge - 0.9, ridge + 1.0);
    m.cuboid([-1.8, ridge + 1.14, -0.4], [-1.0, ridge + 1.27, 0.4], SNOW);
    m
}

/// The storehouse, on posts capped with flat stones so that no mouse climbs
/// in: the upper floor wider than the lower.
pub fn storehouse() -> Mesh {
    let mut m = Mesh::default();
    let (hx, hz) = (2.1f32, 1.95f32);
    let base = 0.95;
    for x in [-hx + 0.25, hx - 0.25] {
        for z in [-hz + 0.25, hz - 0.25] {
            m.tube([x, -1.5, z], [x, base - 0.2, z], 0.21, 0.15, 6, TAR_LOGS);
            m.boulder(
                [x, base - 0.12, z],
                [0.42, 0.1, 0.4],
                3,
                7,
                FIELDSTONE,
                1331,
            );
        }
    }
    let logs = |m: &mut Mesh, hx: f32, hz: f32, y0: f32, y1: f32, c: V3| {
        m.mat = MAT_LOGS;
        m.cuboid([-hx, y0, -hz], [hx, y1, hz], c);
        m.mat = MAT_MATT;
    };
    logs(&mut m, hx, hz, base, 2.75, TAR_LOGS);
    m.crossed_logs(hx, hz, base, 2.7, scale(TAR_LOGS, 1.15));
    // The upper floor, on beams.
    let (ux, uz, top, ridge) = (2.75f32, 2.6f32, 4.35f32, 6.3f32);
    m.mat = MAT_MATT;
    for x in [-1.8f32, 0.0, 1.8] {
        m.cuboid(
            [x - 0.12, 2.6, -uz - 0.15],
            [x + 0.12, 2.82, uz + 0.15],
            scale(TAR, 1.2),
        );
    }
    m.mat = MAT_BOARDS;
    m.cuboid([-ux, 2.82, -uz], [ux, top, uz], scale(TAR_LOGS, 1.35));
    for (x, s) in [(-ux, -1.0f32), (ux, 1.0)] {
        m.facing(
            vec![[x, top, -uz], [x, top, uz], [x, ridge, 0.0]],
            [s, 0.0, 0.0],
            scale(TAR_LOGS, 1.35),
        );
    }
    m.mat = MAT_MATT;
    let (over, slope) = (0.5, (ridge - top) / uz);
    let (a, e, ye) = (ux + over, uz + over, top - over * slope);
    for s in [-1.0f32, 1.0] {
        m.facing(
            vec![
                [-a, ye, s * e],
                [a, ye, s * e],
                [a, ridge, 0.0],
                [-a, ridge, 0.0],
            ],
            [0.0, -1.0, 0.0],
            scale(TAR, 0.9),
        );
    }
    m.turf_edge((-a, a), e, ye, ridge);
    m.snowed(
        (-a + 0.05, a - 0.05),
        e - 0.06,
        ye + 0.16,
        ridge + 0.14,
        0.36,
        31,
    );
    m.icicles((-ux, ux), ye, e + 0.02, 1337);
    // The door, at the top of a ladder of logs.
    door(&mut m, 0.0, 0.9, 1.6, hz, [0.2, 0.12, 0.07], base + 0.02);
    for k in 0..3 {
        let y = 0.08 + 0.3 * k as f32;
        m.cuboid(
            [-0.62, y - 0.4, hz + 0.95 - 0.33 * k as f32],
            [0.62, y, hz + 1.27 - 0.33 * k as f32],
            scale(TAR_LOGS, 1.3),
        );
    }
    m.window(Side::Front, 0.0, 0.5, 3.35, 3.85, uz, false, None);
    m
}

/// A door on the front, centred at `u`, its foot at `y`: boards on iron
/// straps, in a plain frame.
fn door(m: &mut Mesh, u: f32, w: f32, h: f32, d: f32, col: V3, y: f32) {
    m.mat = MAT_MATT;
    m.block(
        Side::Front,
        u - w / 2.0 - 0.13,
        u + w / 2.0 + 0.13,
        y,
        y + h + 0.13,
        d - 0.02,
        d + 0.05,
        TRIM,
    );
    m.mat = MAT_BOARDS;
    m.block(
        Side::Front,
        u - w / 2.0,
        u + w / 2.0,
        y,
        y + h,
        d,
        d + 0.09,
        col,
    );
    m.mat = MAT_MATT;
    for v in [0.28f32, 0.74] {
        let v = y + h * v;
        m.block(
            Side::Front,
            u - w / 2.0,
            u + w * 0.3,
            v,
            v + 0.07,
            d + 0.09,
            d + 0.115,
            [0.03; 3],
        );
    }
    m.block(
        Side::Front,
        u + w * 0.34,
        u + w * 0.42,
        y + h * 0.46,
        y + h * 0.52,
        d + 0.09,
        d + 0.17,
        [0.3, 0.18, 0.05],
    );
}

/// A lantern on a hook at `p`.
fn hanging_lantern(m: &mut Mesh, p: V3) {
    let [x, y, z] = p;
    let iron = [0.035, 0.033, 0.032];
    m.mat = MAT_MATT;
    m.tube(p, [x, y - 0.16, z], 0.012, 0.012, 4, iron);
    m.tube([x, y - 0.26, z], [x, y - 0.14, z], 0.13, 0.03, 6, iron);
    m.tube([x, y - 0.58, z], [x, y - 0.53, z], 0.11, 0.11, 6, iron);
    m.mat = MAT_LAMP;
    m.tube(
        [x, y - 0.53, z],
        [x, y - 0.26, z],
        0.08,
        0.075,
        6,
        LAMPLIGHT,
    );
    m.mat = MAT_MATT;
}

/// Something built along x, turned so its +x end faces front (+z).
fn gable_forward(m: &mut Mesh, build: impl Fn(&mut Mesh)) {
    let mut part = Mesh::default();
    build(&mut part);
    super::buildings::gable_to_front(&mut part);
    m.v.extend(part.v);
}

/// How far the stave church reaches from its middle (m).
pub const CHURCH_REACH: f32 = 9.0;

/// The stave church: roof over steep roof, black with six hundred years of
/// tar, dragons on its gables, and a bell in the turret. Its long side, with
/// the carved door, faces the road.
pub fn stave_church() -> Mesh {
    let mut m = Mesh::default();
    let boards = scale(TAR, 1.75);
    let shingle = scale(TAR, 1.2);
    // The nave is round x = -1.1, the choir east of it.
    let nx = -1.1f32;
    m.mat = MAT_RUBBLE;
    m.cuboid(
        [nx - 5.9, -FOUNDATION, -4.35],
        [nx + 5.9, 0.35, 4.35],
        FIELDSTONE,
    );
    m.cuboid([4.4, -FOUNDATION, -2.6], [8.3, 0.35, 2.6], FIELDSTONE);

    // The gallery all round: a low wall, open above it between posts.
    let (gx, gz) = (5.7f32, 4.2f32);
    m.mat = MAT_BOARDS;
    for s in [-1.0f32, 1.0] {
        for (a, b) in [(nx - gx, nx - 0.9), (nx + 0.9, nx + gx)] {
            m.cuboid(
                [a, 0.35, (s * gz).min(s * (gz - 0.1))],
                [b, 1.35, (s * gz).max(s * (gz - 0.1))],
                boards,
            );
        }
        let x = nx + s * gx;
        m.cuboid(
            [x.min(x - s * 0.1), 0.35, -gz],
            [x.max(x - s * 0.1), 1.35, gz],
            boards,
        );
    }
    // The dark behind, and the nave's own wall.
    m.cuboid(
        [nx - 4.6, 0.35, -3.1],
        [nx + 4.6, 5.3, 3.1],
        scale(TAR, 1.2),
    );
    m.mat = MAT_MATT;
    let mut posts = Vec::new();
    for k in 0..=9 {
        let x = nx - gx + 2.0 * gx * k as f32 / 9.0;
        posts.extend([[x, gz - 0.05], [x, 0.05 - gz]]);
    }
    for k in 1..7 {
        let z = -gz + 2.0 * gz * k as f32 / 7.0;
        posts.extend([[nx - gx + 0.05, z], [nx + gx - 0.05, z]]);
    }
    for [x, z] in posts {
        m.tube([x, 0.3, z], [x, 2.35, z], 0.085, 0.07, 6, scale(TAR, 1.9));
    }
    for s in [-1.0f32, 1.0] {
        m.cuboid(
            [nx - gx, 2.2, s * gz - 0.07],
            [nx + gx, 2.38, s * gz + 0.07],
            boards,
        );
        m.cuboid(
            [nx + s * gx - 0.07, 2.2, -gz],
            [nx + s * gx + 0.07, 2.38, gz],
            boards,
        );
    }
    // Its roof, leaning on the nave; the nave's lower roof; and the walls
    // of the raised middle, small round lights in them.
    m.hipped(
        nx,
        (gx + 0.55, gz + 0.55),
        2.1,
        (4.55, 3.05),
        3.55,
        shingle,
        0.24,
        41,
    );
    m.hipped(nx, (5.2, 3.75), 5.0, (3.55, 2.0), 7.0, shingle, 0.26, 43);
    m.mat = MAT_BOARDS;
    m.cuboid([nx - 3.6, 6.4, -2.05], [nx + 3.6, 8.5, 2.05], boards);
    m.mat = MAT_WINDOW;
    for s in [-1.0f32, 1.0] {
        for k in 0..4 {
            let x = nx - 2.55 + 1.7 * k as f32;
            m.disc(
                [x, 7.75, s * 2.09],
                0.19,
                [0.0, 0.0, s],
                8,
                [0.05, 0.05, 0.06],
            );
        }
    }
    // The steep main roof.
    let (y0, ridge) = (8.35f32, 12.2f32);
    m.mat = MAT_BOARDS;
    m.shingled(
        nx - 3.6,
        nx + 3.6,
        2.05,
        y0,
        ridge - y0,
        0.42,
        shingle,
        boards,
    );
    let eave = y0 - 0.42 * (ridge - y0) / 2.05 + 0.34;
    m.snowed((nx - 3.95, nx + 3.95), 2.42, eave, ridge + 0.36, 0.24, 47);
    // The choir, a smaller church built on to it, with a round end.
    m.mat = MAT_BOARDS;
    m.cuboid([4.4, 0.35, -2.1], [7.2, 4.3, 2.1], boards);
    m.shingled(4.4, 7.2, 2.1, 4.3, 3.0, 0.4, shingle, boards);
    m.snowed((4.5, 7.55), 2.45, 4.02, 7.56, 0.22, 53);
    m.mat = MAT_BOARDS;
    m.tube([7.2, 0.35, 0.0], [7.2, 3.3, 0.0], 1.45, 1.45, 10, boards);
    m.mat = MAT_SHINGLES;
    m.tube([7.2, 3.2, 0.0], [7.2, 5.4, 0.0], 1.8, 0.05, 10, shingle);
    m.mat = MAT_MATT;
    m.tube([7.2, 3.36, 0.0], [7.2, 5.6, 0.0], 1.78, 0.08, 10, SNOW);
    m.window(Side::Front, 5.7, 0.6, 1.7, 2.9, 2.1, true, None);
    m.window(Side::Back, -5.7, 0.6, 1.7, 2.9, 2.1, true, None);
    // The turret astride the ridge: louvred for the bell, then the spire.
    let t = |m: &mut Mesh, y0: f32, y1: f32, r: f32| {
        m.mat = MAT_BOARDS;
        m.cuboid([nx - r, y0, -r], [nx + r, y1, r], boards);
    };
    t(&mut m, 11.4, 13.5, 0.8);
    m.mat = MAT_MATT;
    for side in [[0.0, 1.0], [0.0, -1.0], [1.0, 0.0], [-1.0f32, 0.0]] {
        let (cx, cz) = (nx + side[0] * 0.83, side[1] * 0.83);
        let (wx, wz) = (side[1].abs() * 0.38 + 0.01, side[0].abs() * 0.38 + 0.01);
        m.cuboid(
            [cx - wx, 12.55, cz - wz],
            [cx + wx, 13.3, cz + wz],
            [0.006; 3],
        );
    }
    m.hipped(nx, (1.25, 1.25), 13.35, (0.5, 0.5), 14.7, shingle, 0.14, 59);
    t(&mut m, 14.4, 15.3, 0.46);
    m.hipped(nx, (0.82, 0.82), 15.2, (0.05, 0.05), 18.3, shingle, 0.1, 61);
    m.mat = MAT_GLOSS;
    m.tube(
        [nx, 18.2, 0.0],
        [nx, 19.1, 0.0],
        0.035,
        0.02,
        5,
        [0.42, 0.27, 0.07],
    );
    m.disc(
        [nx, 18.75, 0.0],
        0.13,
        [0.0, 0.0, 1.0],
        6,
        [0.42, 0.27, 0.07],
    );
    m.disc(
        [nx, 18.75, 0.0],
        0.13,
        [0.0, 0.0, -1.0],
        6,
        [0.42, 0.27, 0.07],
    );
    // Dragons, rearing off the ends of the ridges.
    m.mat = MAT_MATT;
    for (x, y, s, k) in [
        (nx + 3.95, ridge + 0.2, 1.0f32, 1.0f32),
        (nx - 3.95, ridge + 0.2, -1.0, 1.0),
        (7.5, 7.5, 1.0, 0.72),
    ] {
        m.dragon([x, y, 0.0], [s, 0.0], k);
    }
    // The porch, over the carved door on its long side, and a smaller one
    // behind it.
    for back in [false, true] {
        let mut p = Mesh::default();
        gable_forward(&mut p, |p| {
            p.mat = MAT_BOARDS;
            for s in [-1.0f32, 1.0] {
                let z = s * 0.95;
                p.cuboid(
                    [gz - 0.3, 0.35, z - 0.06],
                    [gz + 0.95, 1.3, z + 0.06],
                    boards,
                );
                p.mat = MAT_MATT;
                p.tube(
                    [gz + 0.9, 0.3, z],
                    [gz + 0.9, 2.7, z],
                    0.11,
                    0.09,
                    6,
                    scale(TAR, 1.9),
                );
                p.mat = MAT_BOARDS;
            }
            p.shingled(gz - 0.6, gz + 0.95, 1.1, 2.65, 1.75, 0.3, shingle, boards);
            p.snowed((gz - 0.5, gz + 1.25), 1.36, 2.35, 4.54, 0.18, 67);
            p.dragon([gz + 1.25, 4.6, 0.0], [1.0, 0.0], 0.6);
        });
        let (sx, sz) = if back { (-1.0, -1.0) } else { (1.0, 1.0) };
        for v in p.v.chunks_mut(super::mesh::VERTEX_STRIDE) {
            v[0] = v[0] * sx + nx;
            v[2] *= sz;
            v[3] *= sx;
            v[5] *= sz;
        }
        m.v.extend(p.v);
    }
    // The door itself, deep in the porch, pale carving round it.
    m.mat = MAT_BOARDS;
    m.cuboid(
        [nx - 0.6, 0.35, 3.1],
        [nx + 0.6, 2.55, 3.18],
        [0.16, 0.085, 0.045],
    );
    m.mat = MAT_MATT;
    let carved = [0.25, 0.15, 0.08];
    for s in [-1.0f32, 1.0] {
        let turns = 9;
        for k in 0..turns {
            let y = 0.45 + 2.3 * k as f32 / turns as f32;
            let side = if k % 2 == 0 { 0.1 } else { -0.1 };
            let x = nx + s * 0.78;
            m.tube(
                [x - side, y, 3.2],
                [x + side, y + 0.3, 3.2],
                0.045,
                0.045,
                5,
                carved,
            );
            m.tube(
                [x + side, y, 3.17],
                [x - side, y + 0.3, 3.17],
                0.035,
                0.035,
                5,
                scale(carved, 0.7),
            );
        }
    }
    hanging_lantern(&mut m, [nx, 2.72, gz + 0.55]);
    m.block(
        Side::Front,
        nx - 0.95,
        nx + 0.95,
        -FOUNDATION,
        0.2,
        gz + 0.9,
        gz + 1.35,
        scale(FIELDSTONE, 1.1),
    );
    m
}

impl Mesh {
    /// Four slopes round x = `cx`, from a rectangle of half sizes `foot` at
    /// height `y0` up to one of `head` at `y1`: shingles, their underside,
    /// and snow `deep` on them.
    #[allow(clippy::too_many_arguments)]
    fn hipped(
        &mut self,
        cx: f32,
        foot: (f32, f32),
        y0: f32,
        head: (f32, f32),
        y1: f32,
        col: V3,
        deep: f32,
        seed: u32,
    ) {
        let corner = |k: usize, (hx, hz): (f32, f32), y: f32| -> V3 {
            let (sx, sz) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][k % 4];
            [cx + sx * hx, y, sz * hz]
        };
        let outward = [
            [0.0, 0.6, 1.0],
            [-1.0, 0.6, 0.0],
            [0.0, 0.6, -1.0],
            [1.0, 0.6, 0.0],
        ];
        let t = 0.13;
        for (k, out) in outward.into_iter().enumerate() {
            let (a, b) = (corner(k, foot, y0), corner(k + 1, foot, y0));
            let (c, d) = (corner(k + 1, head, y1), corner(k, head, y1));
            let up = |p: V3, h: f32| [p[0], p[1] + h, p[2]];
            self.mat = MAT_SHINGLES;
            self.facing(vec![up(a, t), up(b, t), up(c, t), up(d, t)], out, col);
            self.mat = MAT_MATT;
            self.facing(vec![a, b, c, d], [0.0, -1.0, 0.0], scale(col, 0.7));
            self.facing(
                vec![a, b, up(b, t), up(a, t)],
                [out[0], 0.0, out[2]],
                scale(col, 1.3),
            );
            // The snow: a cloth of it over the slope, drawn in from the
            // corners, its foot rounded.
            let n = (2.0 * foot.0.max(foot.1) / 0.8).ceil().max(3.0) as usize;
            let rows = [
                (0.02f32, 0.0f32),
                (-0.03, 0.55),
                (0.06, 0.95),
                (0.4, 1.0),
                (0.8, 0.9),
                (1.0, 0.7),
            ];
            let flat = |u: f32, v: f32| {
                let lo = mix3(a, b, u);
                let hi = mix3(d, c, u);
                mix3(lo, hi, v)
            };
            sheet(
                self,
                (n, rows.len() - 1),
                false,
                true,
                |i, j| {
                    let (v, h) = rows[j];
                    let p = flat(i as f32 / n as f32, v);
                    let lump = 1.0 + 0.4 * noise3([p[0] * 0.8, p[1], p[2] * 0.8], seed);
                    let sag = if j < 2 {
                        0.07 * noise3([p[0] * 1.7, 5.0, p[2] * 1.7], seed + 1).abs()
                    } else {
                        0.0
                    };
                    [p[0], p[1] + t + 0.01 + deep * h * lump - sag, p[2]]
                },
                |_, _, _, _| SNOW,
            );
        }
    }

    /// A carved dragon's head on the end of a ridge at `p`, rearing the way
    /// `way` points, `k` times its size.
    fn dragon(&mut self, p: V3, way: [f32; 2], k: f32) {
        let at = |f: f32, u: f32| [p[0] + way[0] * f * k, p[1] + u * k, p[2] + way[1] * f * k];
        let wood = scale(TAR, 1.9);
        self.sweep(
            &[
                (at(-0.6, -0.12), 0.13 * k),
                (at(0.1, 0.05), 0.12 * k),
                (at(0.5, 0.45), 0.1 * k),
                (at(0.55, 0.95), 0.095 * k),
                (at(0.85, 1.25), 0.1 * k),
                (at(1.3, 1.2), 0.055 * k),
                (at(1.5, 1.32), 0.02 * k),
            ],
            6,
            |_, _| wood,
        );
        // Its open jaw, crest and tongue.
        self.tube(at(0.85, 1.15), at(1.25, 0.92), 0.06 * k, 0.02 * k, 5, wood);
        self.tube(at(0.75, 1.3), at(0.4, 1.62), 0.05 * k, 0.01 * k, 5, wood);
        self.tube(at(0.6, 1.1), at(0.22, 1.25), 0.045 * k, 0.01 * k, 5, wood);
        self.tube(
            at(1.0, 1.08),
            at(1.62, 1.02),
            0.02 * k,
            0.008 * k,
            4,
            scale(wood, 0.8),
        );
    }
}

/// How far a fishing hut reaches (m), and how far out its jetty goes.
pub const HUT_REACH: f32 = 11.0;

/// A fishing hut on the fjord: red, on legs at the water's edge (its middle
/// there, the land towards -x), a jetty out from it, stockfish hung to dry.
pub fn fishing_hut() -> Mesh {
    let mut m = Mesh::default();
    let floor = 1.25f32;
    m.deck(-4.0, 9.0, 1.1, floor, -2.9);
    m.deck(-3.6, 3.8, 2.6, floor - 0.02, 0.8);
    let (x0, x1, hz) = (-3.3f32, 2.6f32, 1.75f32);
    let zc = 1.0f32;
    let (wall, ridge) = (floor + 2.4, floor + 4.3);
    let mut house = Mesh {
        mat: MAT_BOARDS,
        ..Default::default()
    };
    house.cuboid([x0, floor, -hz], [x1, wall, hz], RED);
    house.shingled(x0, x1, hz, wall, ridge - wall, 0.4, scale(TAR, 1.4), RED);
    let slope = (ridge - wall) / hz;
    house.turf_edge(
        (x0 - 0.4, x1 + 0.4),
        hz + 0.4,
        wall - 0.4 * slope + 0.12,
        ridge + 0.12,
    );
    house.snowed(
        (x0 - 0.36, x1 + 0.36),
        hz + 0.35,
        wall - 0.4 * slope + 0.28,
        ridge + 0.26,
        0.32,
        71,
    );
    house.icicles((x0, x1), wall - 0.4 * slope + 0.1, -hz - 0.42, 1361);
    for (k, x) in [-2.3f32, 1.6].into_iter().enumerate() {
        let v = (floor + 1.0, floor + 1.8);
        house.window(Side::Back, -x, 0.75, v.0, v.1, hz, k == 0, None);
        house.window(Side::Front, x, 0.75, v.0, v.1, hz, k == 1, None);
    }
    house.window(
        Side::East,
        0.0,
        0.8,
        floor + 1.0,
        floor + 1.85,
        x1,
        true,
        None,
    );
    // Its door, on the jetty.
    house.mat = MAT_MATT;
    house.cuboid([-0.95, floor, -hz - 0.05], [0.25, floor + 2.05, -hz], TRIM);
    house.mat = MAT_BOARDS;
    house.cuboid(
        [-0.82, floor, -hz - 0.1],
        [0.12, floor + 1.93, -hz],
        [0.05, 0.12, 0.1],
    );
    hanging_lantern(&mut house, [0.65, floor + 2.2, -hz - 0.35]);
    for v in house.v.chunks_mut(super::mesh::VERTEX_STRIDE) {
        v[2] += zc;
    }
    m.v.extend(house.v);
    // The drying rack, fish in rows.
    m.mat = MAT_MATT;
    let pole = [0.3, 0.25, 0.2];
    for x in [4.6f32, 8.2] {
        for s in [-1.0f32, 1.0] {
            m.tube(
                [x, floor, -2.9 + s * 0.95],
                [x, floor + 2.5, -2.9 - s * 0.12],
                0.05,
                0.04,
                5,
                pole,
            );
        }
    }
    for (z, y) in [(-2.9f32, 2.32f32), (-3.35, 1.5), (-2.45, 1.5)] {
        m.tube(
            [4.4, floor + y, z],
            [8.4, floor + y, z],
            0.035,
            0.035,
            5,
            pole,
        );
        for k in 0..13u32 {
            let q = |n: u32| rnd(1367 + n, k, (y * 10.0) as u32 + (z < -3.0) as u32);
            let x = 4.75 + 0.27 * k as f32;
            let l = 0.5 + 0.2 * q(1);
            let c = scale([0.42, 0.36, 0.27], 0.7 + 0.6 * q(2));
            let (a, b) = ([x, floor + y, z], [x, floor + y - l, z + 0.04]);
            m.tube(a, mix3(a, b, 0.6), 0.012, 0.06, 4, c);
            m.tube(mix3(a, b, 0.6), b, 0.06, 0.03, 4, c);
        }
    }
    // Barrels, and rope over a post.
    for (x, z, h) in [(3.1f32, -0.4f32, 0.85f32), (3.15, 0.55, 0.8)] {
        m.tube(
            [x, floor, z],
            [x, floor + h * 0.5, z],
            0.28,
            0.34,
            9,
            [0.2, 0.12, 0.065],
        );
        m.tube(
            [x, floor + h * 0.5, z],
            [x, floor + h, z],
            0.34,
            0.28,
            9,
            [0.2, 0.12, 0.065],
        );
        m.disc([x, floor + h, z], 0.27, [0.0, 1.0, 0.0], 9, SNOW);
    }
    m
}

/// A fisherman's boat, sharp at both ends, clinker built and tarred, moored
/// with its mast down.
pub fn faering() -> Mesh {
    let mut m = Mesh::default();
    let (l, w) = (3.1f32, 0.82f32);
    let n = 12;
    // At `t` along it (-1 to 1): half its width, and its side's height.
    let st = |t: f32| {
        (
            w * (1.0 - t.abs().powf(2.2)).max(0.0).powf(0.8),
            0.42 + 0.62 * t.abs().powf(2.6),
        )
    };
    for i in 0..n {
        let (ta, tb) = (
            -1.0 + 2.0 * i as f32 / n as f32,
            -1.0 + 2.0 * (i + 1) as f32 / n as f32,
        );
        for s in [-1.0f32, 1.0] {
            // Four planks a side, each lapping over the one below.
            for k in 0..4 {
                let (f0, f1) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
                let p = |t: f32, f: f32, out: f32| {
                    let (hw, h) = st(t);
                    let v = -0.22 + (h + 0.22) * f;
                    [
                        t * l,
                        v,
                        s * (hw * (1.0 - (1.0 - f).powi(2)).max(0.0).sqrt() + out),
                    ]
                };
                m.facing(
                    vec![
                        p(ta, f0, 0.03),
                        p(tb, f0, 0.03),
                        p(tb, f1, 0.0),
                        p(ta, f1, 0.0),
                    ],
                    [0.0, -0.3, s],
                    scale(
                        TAR_LOGS,
                        1.2 + 0.5 * rnd(1373, k, i as u32) + 0.2 * k as f32,
                    ),
                );
                m.facing(
                    vec![
                        p(ta, f0, -0.03),
                        p(tb, f0, -0.03),
                        p(tb, f1, -0.03),
                        p(ta, f1, -0.03),
                    ],
                    [0.0, 0.4, -s],
                    scale(TAR_LOGS, 1.0),
                );
            }
            let (a, b) = (st(ta), st(tb));
            m.tube(
                [ta * l, a.1, s * a.0],
                [tb * l, b.1, s * b.0],
                0.035,
                0.035,
                5,
                [0.26, 0.16, 0.085],
            );
        }
    }
    // Tall stems, the thwarts, oars laid in, snow in the bottom.
    for s in [-1.0f32, 1.0] {
        m.sweep(
            &[
                ([s * l * 0.93, -0.1, 0.0], 0.05),
                ([s * l, 0.75, 0.0], 0.05),
                ([s * (l + 0.1), 1.35, 0.0], 0.03),
            ],
            5,
            |_, _| scale(TAR_LOGS, 1.3),
        );
    }
    for x in [-1.3f32, 0.0, 1.3] {
        let hw = st(x / l).0 * 0.93;
        m.cuboid(
            [x - 0.12, 0.24, -hw],
            [x + 0.12, 0.29, hw],
            [0.24, 0.15, 0.08],
        );
    }
    for s in [-1.0f32, 1.0] {
        m.tube(
            [-1.9, 0.36, s * 0.22],
            [1.8, 0.4, s * 0.3],
            0.024,
            0.024,
            4,
            [0.36, 0.24, 0.13],
        );
    }
    m.facing(
        vec![
            [-2.2, 0.05, -0.3],
            [2.2, 0.05, -0.3],
            [2.2, 0.05, 0.3],
            [-2.2, 0.05, 0.3],
        ],
        [0.0, 1.0, 0.0],
        SNOW,
    );
    m
}
