//! Branch roads and villages: read from the table (`ways_table.rs`), laid on
//! the land as it lies, and what the ground, the game and the shaders ask of
//! them. The worker lays them (`lay`) and sends them on in the land's plan;
//! the page makes its own [`Ways`] from that.

use super::super::terrain::{self as t, RouteGeo};
use super::survey::Place;
use super::ways_table::{Character, Lie, Net, NETS, OWN};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI};
use std::rc::Rc;
use std::sync::Arc;

/// A branch road: points about 3.5 m apart along its middle.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Lane {
    pub points: Vec<Place>,
    /// Half its width (m).
    pub half: f64,
}

/// A place to stand, and which way to face there (radians from north).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Stand {
    pub at: Place,
    pub heading: f64,
}

/// A village, about a street 112 m long with a square in its middle. The
/// order of everything in it never changes: saved games count by it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Village {
    pub name: String,
    /// The middle of its square, and which way its street runs.
    pub at: Place,
    pub heading: f64,
    /// Clear places about the square, off the street, 4 m apart or more;
    /// the first is by the well.
    pub stands: Vec<Stand>,
    /// Before the houses' doors, facing them.
    pub doors: Vec<Stand>,
    /// Where a trader's wagon stands, facing the way its counter does, on
    /// 8 m by 6 m kept clear.
    pub shop: Stand,
    /// What it is known by, across the square from its great house.
    #[serde(default)]
    pub heart: Place,
}

/// A signpost: its fingers' headings and words.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Sign {
    pub at: Place,
    pub fingers: Vec<(f64, String)>,
}

/// Something that stands in a village or by a lane.
pub struct Set {
    pub kind: usize,
    pub x: f64,
    pub z: f64,
    /// The level ground it stands on, for a house.
    pub level: Option<f64>,
    pub rot: f64,
    pub scale: (f64, f64),
    pub tint: [f32; 3],
    pub reach: f64,
}

/// The nearest lane to a place.
#[derive(Debug, Clone, Copy)]
pub struct Near {
    pub lane: usize,
    pub dist: f64,
    /// Metres right of its middle, the way it runs.
    pub off: f64,
    pub heading: f64,
    /// Its height there, and half its width.
    pub h: f64,
    pub half: f64,
    /// Which of its points comes before.
    pub point: usize,
}

/// The ground a village stands on: nearly level, leaning as the land does.
#[derive(Clone, Copy)]
struct Yard {
    at: [f64; 2],
    heading: f64,
    level: f64,
    lean: [f64; 2],
}

/// Half a street's length, and how far a village reaches to either side.
const STREET: f64 = 56.0;
const DEEP: f64 = 27.0;
/// Across a square, from its middle: along the street, and away from it.
const SQUARE: [f64; 2] = [14.0, 13.5];
/// Across the ground about a village's heart, from its middle.
const HEART: f64 = 4.4;
/// How far from a lane it is known of, and across the grid's cells.
const KNOWN: f64 = 18.0;
const CELL: f64 = 16.0;

impl Yard {
    /// Along the street and right of it.
    fn local(&self, x: f64, z: f64) -> (f64, f64) {
        let (dx, dz) = (x - self.at[0], z - self.at[1]);
        let (s, c) = self.heading.sin_cos();
        (dx * s + dz * c, dx * c - dz * s)
    }
    fn world(&self, a: f64, b: f64) -> (f64, f64) {
        let (s, c) = self.heading.sin_cos();
        (self.at[0] + a * s + b * c, self.at[1] + a * c - b * s)
    }
    /// How far outside the village (x, z) is.
    fn outside(&self, x: f64, z: f64) -> f64 {
        let (a, b) = self.local(x, z);
        (a.abs() - STREET).max(0.0).hypot((b.abs() - DEEP).max(0.0))
    }
    fn h(&self, x: f64, z: f64) -> f64 {
        let (a, b) = self.local(x, z);
        self.level
            + self.lean[0] * a.clamp(-STREET - 9.0, STREET + 9.0)
            + self.lean[1] * b.clamp(-DEEP - 9.0, DEEP + 9.0)
    }
}

#[derive(Default)]
pub struct Ways {
    pub lanes: Vec<Lane>,
    /// The villages' lamps and signs: east and north.
    pub lamps: Vec<[f64; 2]>,
    signs: Vec<Sign>,
    /// Lit doorways, and the trodden ground about each village's heart.
    doors: Vec<[f64; 2]>,
    hearts: Vec<[f64; 2]>,
    yards: Vec<Yard>,
    /// Trodden ground at the places to stop beside the lanes, so far across
    /// to each side, and the path there from the lane.
    worn: Vec<([f64; 2], f64, [f64; 2])>,
    grid: HashMap<(i32, i32), Vec<(u32, u32)>>,
}

fn cell(v: f64) -> i32 {
    (v / CELL).floor() as i32
}

fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Ways {
    /// Ways from a plan, on the page's side.
    pub fn of(plan: &super::survey::Plan) -> Ways {
        let mut w = Ways {
            lamps: plan.lamps.clone(),
            signs: plan.signs.clone(),
            doors: (plan.villages.iter().flat_map(|v| &v.doors))
                .map(|d| [d.at[0], d.at[2]])
                .collect(),
            hearts: (plan.villages.iter().map(|v| [v.heart[0], v.heart[2]])).collect(),
            yards: plan
                .villages
                .iter()
                .map(|v| Yard {
                    at: [v.at[0], v.at[2]],
                    heading: v.heading,
                    level: v.at[1],
                    lean: [0.0; 2],
                })
                .collect(),
            ..Default::default()
        };
        for l in &plan.lanes {
            w.add(l.clone());
        }
        w.worn = (plan.wayside.stops.iter())
            .filter_map(|s| {
                let far = |p: &Place| (p[0] - s.at[0]).hypot(p[2] - s.at[2]);
                let lane = plan.lanes.get(s.lane)?.points.iter();
                let from = lane.min_by(|a, b| far(a).total_cmp(&far(b)))?;
                Some(([s.at[0], s.at[2]], s.kind.floor(), [from[0], from[2]]))
            })
            .collect();
        w
    }

    fn add(&mut self, lane: Lane) {
        let k = self.lanes.len() as u32;
        for (i, p) in lane.points.windows(2).enumerate() {
            let span = |a: f64, b: f64| cell(a.min(b) - KNOWN)..=cell(a.max(b) + KNOWN);
            for cx in span(p[0][0], p[1][0]) {
                for cz in span(p[0][2], p[1][2]) {
                    self.grid.entry((cx, cz)).or_default().push((k, i as u32));
                }
            }
        }
        self.lanes.push(lane);
    }

    /// Add the boards of the signposts near `eye` to `out` (a mesh in the
    /// renderer's own space, `to`).
    pub fn boards(
        &self,
        eye: (f64, f64),
        ground: impl Fn(f64, f64) -> Option<f64>,
        to: &dyn Fn(f64, f64, f64) -> [f32; 3],
        out: &mut Vec<super::Placed>,
    ) {
        // (Made as they come near, and kept: each about its post's foot.)
        thread_local! {
            static MADE: RefCell<HashMap<(u64, usize), Arc<super::Mesh>>> = RefCell::default();
        }
        let stamp = HERE.with(|h| h.borrow().stamp);
        for (k, s) in self.signs.iter().enumerate() {
            let [x, _, z] = s.at;
            if (x - eye.0).hypot(z - eye.1) > 110.0 {
                continue;
            }
            let Some(h) = ground(x, z) else { continue };
            let at = to(x, h, z);
            MADE.with(|made| {
                let mut made = made.borrow_mut();
                made.retain(|k, _| k.0 == stamp);
                let mesh = made.entry((stamp, k)).or_insert_with(|| {
                    let mut m = super::Mesh::default();
                    super::crafts::fingers(&mut m, [0.0; 3], &s.fingers);
                    Arc::new(m)
                });
                out.push(super::placed(mesh, at, 0.0, 1.0));
            });
        }
    }

    /// The lane whose edge is nearest (x, z), if one is within `KNOWN` of
    /// its middle.
    pub fn near(&self, x: f64, z: f64) -> Option<Near> {
        let mut best: Option<(f64, Near)> = None;
        for &(k, i) in self.grid.get(&(cell(x), cell(z)))? {
            let lane = &self.lanes[k as usize];
            let (a, b) = (lane.points[i as usize], lane.points[i as usize + 1]);
            let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
            let l2 = (dx * dx + dz * dz).max(1e-9);
            let u = (((x - a[0]) * dx + (z - a[2]) * dz) / l2).clamp(0.0, 1.0);
            let dist = (x - a[0] - dx * u).hypot(z - a[2] - dz * u);
            if dist > KNOWN || best.is_some_and(|b| b.0 <= dist - lane.half) {
                continue;
            }
            let heading = dx.atan2(dz);
            let near = Near {
                lane: k as usize,
                dist,
                off: (x - a[0]) * heading.cos() - (z - a[2]) * heading.sin(),
                heading,
                h: a[1] + (b[1] - a[1]) * u,
                half: lane.half,
                point: i as usize,
            };
            best = Some((dist - lane.half, near));
        }
        best.map(|b| b.1)
    }

    /// Which way a lane heads `along` metres on from its point `from`
    /// (back, if below nought).
    pub fn heading_on(&self, lane: usize, from: usize, along: f64) -> f64 {
        let p = &self.lanes[lane].points;
        let on = from as f64 + along / 3.5;
        let i = (on.round().max(0.0) as usize).min(p.len() - 2);
        (p[i + 1][0] - p[i][0]).atan2(p[i + 1][2] - p[i][2])
    }

    /// How far (x, z) is outside the nearest square, and the nearest
    /// village.
    fn square(&self, x: f64, z: f64) -> f64 {
        let mut out = f64::MAX;
        for y in &self.yards {
            let (a, b) = y.local(x, z);
            // (About right near its edge, which is all that is asked.)
            let r = (a / SQUARE[0]).hypot(b / SQUARE[1]);
            out = out.min((r - 1.0) * 13.7);
        }
        for h in &self.hearts {
            out = out.min((x - h[0]).hypot(z - h[1]) - HEART);
        }
        out
    }
    pub fn outside(&self, x: f64, z: f64) -> f64 {
        self.yards
            .iter()
            .map(|y| y.outside(x, z))
            .fold(f64::MAX, f64::min)
    }

    /// Paved or trodden here: on a lane or a square.
    pub fn on(&self, x: f64, z: f64) -> bool {
        self.square(x, z) < 0.0 || self.near(x, z).is_some_and(|n| n.dist < n.half)
    }

    /// Whether something `r` across from its middle at (x, z) that grew or
    /// was put there before the lanes and villages has to make way.
    pub fn clears(&self, x: f64, z: f64, r: f64) -> bool {
        self.near(x, z).is_some_and(|n| n.dist < n.half + r) || self.outside(x, z) < r + 2.0
    }

    /// The land at (x, z), `dist` from the main road, levelled for the
    /// villages and lanes; and how much of its woods and crops is left.
    pub fn shape(&self, x: f64, z: f64, dist: f64, h: f64) -> (f64, f64, f64) {
        let (mut h, mut wild, mut yard) = (h, 1.0, 0.0);
        if self.lanes.is_empty() {
            return (h, wild, yard);
        }
        for y in &self.yards {
            let out = y.outside(x, z);
            if out < 30.0 {
                let w = 1.0 - smooth(0.0, 30.0, out);
                h += (y.h(x, z) - h) * w * smooth(8.0, 20.0, dist);
                wild *= smooth(0.0, 14.0, out);
                yard = f64::max(yard, 1.0 - smooth(0.0, 9.0, out));
            }
        }
        (h, wild, yard)
    }

    /// The same for its lanes, after the houses' own ground is levelled.
    pub fn bed(&self, x: f64, z: f64, dist: f64, h: f64) -> (f64, f64) {
        match self.near(x, z) {
            Some(n) if dist > 5.0 => {
                let w = 1.0 - smooth(n.half + 1.0, n.half + 10.0, n.dist);
                (
                    h + (n.h - h) * w * smooth(5.0, 9.0, dist),
                    smooth(n.half + 1.0, n.half + 9.0, n.dist),
                )
            }
            _ => (h, 1.0),
        }
    }
}

/// How a house's front (+z) is turned to face `heading`.
fn turned(heading: f64) -> f64 {
    PI - heading
}

/// Deterministic numbers, 0 to 1.
fn chance(a: u64, b: u64, c: u64) -> f64 {
    let mut h = a
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
        .wrapping_add(c.wrapping_mul(0x1656_67B1_9E37_79F9));
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    (h % 100_003) as f64 / 100_003.0
}

/// What a land's villages are built of.
struct Style {
    /// Houses along the street, taken in turn: the kind, how far it reaches
    /// and half its depth.
    houses: &'static [(usize, f64, f64)],
    /// What stands over each village's square.
    great: [(usize, f64, f64); 3],
    /// Roofs (or walls, on the coast), taken in turn.
    paint: &'static [[f32; 3]],
    lamp: usize,
    /// The tree on the square, and its height and width.
    tree: (usize, f64, f64),
    /// Those along the lanes.
    avenue: &'static [(usize, f64, f64)],
}

const PLAIN: &[[f32; 3]] = &[[1.0; 3], [0.92, 0.9, 0.88], [1.06, 1.0, 0.94]];

fn style(land: usize) -> Style {
    use t::*;
    match land {
        0 => Style {
            houses: &[
                (COTTAGE, 7.5, 4.0),
                (BRICK_HOUSE, 7.5, 4.6),
                (COTTAGE, 7.5, 4.0),
                (CART_LODGE, 7.5, 4.0),
            ],
            great: [
                (INN, 8.5, 5.0),
                (OAST_HOUSE, 9.0, 5.0),
                (GREAT_BARN, 11.0, 6.0),
            ],
            paint: PLAIN,
            lamp: LAMP_POST,
            tree: (OAK, 11.0, 1.15),
            avenue: &[(OAK, 9.0, 1.1), (MAPLE, 8.0, 0.9)],
        },
        1 => Style {
            houses: &[
                (LAKE_HOUSE, 8.0, 5.0),
                (LAKE_TOWNHOUSE, 7.5, 5.0),
                (LAKE_HOUSE, 8.0, 5.0),
                (LAKE_SHED, 5.0, 3.2),
            ],
            great: [
                (LAKE_TOWNHOUSE, 7.5, 5.0),
                (LAKE_BARN, 9.0, 5.5),
                (LAKE_TOWNHOUSE, 7.5, 5.0),
            ],
            paint: PLAIN,
            lamp: LAMP_POST,
            tree: (LINDEN, 11.0, 0.85),
            avenue: &[
                (LINDEN, 9.5, 0.8),
                (LAKE_BIRCH, 9.0, 0.55),
                (LAKE_MAPLE, 8.0, 0.9),
            ],
        },
        2 => Style {
            houses: &[
                (CHALET, 7.6, 5.0),
                (LOG_HOUSE, 8.2, 5.0),
                (STONE_HOUSE, 8.2, 5.0),
                (HAY_HUT, 3.7, 2.6),
            ],
            great: [
                (PAINTED_HOUSE, 7.6, 5.2),
                (LOG_HOUSE, 8.2, 5.0),
                (STONE_HOUSE, 8.2, 5.0),
            ],
            paint: &[[0.27, 0.2, 0.14], [0.2, 0.17, 0.14], [0.31, 0.24, 0.17]],
            lamp: LAMP_POST,
            tree: (LARCH, 13.0, 0.42),
            avenue: &[(LARCH, 12.0, 0.4), (BIRCH, 8.0, 0.55)],
        },
        3 => Style {
            houses: &[
                (VILLA_TALL, 5.0, 4.6),
                (VILLA_SMALL, 5.2, 4.2),
                (VILLA_WIDE, 6.4, 4.6),
                (VILLA_TALL, 5.0, 4.6),
            ],
            great: [
                (VILLA_WIDE, 7.4, 5.2),
                (VILLA_WIDE, 7.4, 5.2),
                (VILLA_TALL, 6.0, 5.4),
            ],
            paint: &[
                [0.62, 0.32, 0.16],
                [0.66, 0.5, 0.24],
                [0.68, 0.6, 0.48],
                [0.56, 0.24, 0.17],
                [0.32, 0.45, 0.52],
                [0.64, 0.42, 0.34],
            ],
            lamp: STREET_LAMP,
            tree: (OLIVE, 7.0, 1.2),
            avenue: &[
                (CYPRESS, 9.0, 0.2),
                (OLIVE, 5.5, 1.2),
                (UMBRELLA, 11.0, 0.9),
            ],
        },
        4 => Style {
            houses: &[(MINKA, 9.5, 5.4), (MINKA, 9.5, 5.4), (MINKA, 9.5, 5.4)],
            great: [(PAGODA, 9.0, 5.5), (TORII, 4.5, 1.0), (MINKA, 9.5, 5.4)],
            paint: PLAIN,
            lamp: TORO,
            tree: (SAKURA, 8.5, 1.35),
            avenue: &[(SAKURA, 7.5, 1.35), (MOMIJI, 5.5, 1.3)],
        },
        _ => Style {
            houses: &[
                (RED_HOUSE, 7.4, 5.4),
                (TAR_HOUSE, 6.9, 4.1),
                (RED_HOUSE, 7.4, 5.4),
                (STOREHOUSE, 4.6, 3.5),
                (TAR_HOUSE, 6.9, 4.1),
            ],
            great: [
                (RED_HOUSE, 7.4, 5.4),
                (STAVE_CHURCH, 9.0, 5.6),
                (TAR_HOUSE, 6.9, 4.1),
            ],
            paint: PLAIN,
            lamp: LAMP_POST,
            tree: (SPRUCE, 15.0, 0.9),
            avenue: &[(WINTER_BIRCH, 9.0, 0.95), (SPRUCE, 9.5, 0.9)],
        },
    }
}

/// What was laid: for the ground (`Ways`), the plan, and to be drawn.
#[derive(Default)]
pub struct Laid {
    pub ways: Ways,
    pub villages: Vec<Village>,
    pub signs: Vec<Sign>,
    pub sets: Vec<Set>,
}

/// Lay the lanes and villages of `land` on the land as it lies (`geo`, with
/// none yet).
pub fn lay(geo: &RouteGeo, land: usize) -> Laid {
    let net = &NETS[land];
    let mut out = Laid::default();
    for v in &net.villages {
        out.ways.yards.push(yard(geo, v.1, v.2, v.3));
    }
    lanes(geo, net, &mut out.ways);
    let st = style(land);
    for (k, v) in net.villages.iter().enumerate() {
        village(geo, land, k, v.0, &st, &mut out);
    }
    signs(net, &mut out);
    avenues(geo, land, &st, &mut out);
    out
}

/// The level that suits the ground a village stands on.
fn yard(geo: &RouteGeo, x: f64, z: f64, heading: f64) -> Yard {
    let mut y = Yard {
        at: [x, z],
        heading,
        level: 0.0,
        lean: [0.0; 2],
    };
    let (mut n, mut sum) = (0.0, 0.0);
    let (mut along, mut across) = ([0.0; 2], [0.0; 2]);
    for a in [-50.0, -25.0, 0.0, 25.0, 50.0] {
        for b in [-22.0, -11.0, 0.0, 11.0, 22.0] {
            let (x, z) = y.world(a, b);
            let h = geo.sample(x, z).h;
            n += 1.0;
            sum += h;
            along = [along[0] + a * h, along[1] + a * a];
            across = [across[0] + b * h, across[1] + b * b];
        }
    }
    y.level = sum / n;
    y.lean = [
        (along[0] / along[1]).clamp(-0.06, 0.06),
        (across[0] / across[1]).clamp(-0.06, 0.06),
    ];
    y
}

fn lanes(geo: &RouteGeo, net: &Net, ways: &mut Ways) {
    for (k, line) in net.lanes.iter().enumerate() {
        let p: Vec<[f64; 2]> = line
            .iter()
            .map(|p| [p.0 as f64 / 10.0, p.1 as f64 / 10.0])
            .collect();
        let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
        let mut points: Vec<Place> = Vec::with_capacity(p.len() * 4);
        for i in 0..p.len() - 1 {
            let q: [[f64; 2]; 4] = std::array::from_fn(|j| at(i as isize + j as isize - 1));
            for j in 0..4 {
                let u = j as f64 / 4.0;
                // (A smooth curve through the table's points.)
                let c: [f64; 2] = std::array::from_fn(|k| {
                    let [a, b, c, d] = q.map(|v| v[k]);
                    b + 0.5
                        * u
                        * (c - a
                            + u * (2.0 * a - 5.0 * b + 4.0 * c - d + u * (3.0 * (b - c) + d - a)))
                });
                points.push([c[0], 0.0, c[1]]);
            }
        }
        let last = p[p.len() - 1];
        points.push([last[0], 0.0, last[1]]);

        // Its height: the land's, evened out along it.
        let mut dist = Vec::with_capacity(points.len());
        for q in &mut points {
            let s = geo.sample(q[0], q[2]);
            q[1] = ways.shape(q[0], q[2], s.dist, s.h).0;
            dist.push(s.dist);
        }
        let street = k < 3;
        if !street {
            let mut h: Vec<f64> = points.iter().map(|q| q[1]).collect();
            for _ in 0..3 {
                let was = h.clone();
                for i in 0..h.len() {
                    let r = 4.min(i).min(h.len() - 1 - i);
                    h[i] = was[i - r..=i + r].iter().sum::<f64>() / (2 * r + 1) as f64;
                }
            }
            for (q, h) in points.iter_mut().zip(&h) {
                q[1] = *h;
            }
            // Both ends meet what they join, eased into over 30 m.
            for end in [0, points.len() - 1] {
                let q = points[end];
                let to = if dist[end] < 8.0 {
                    Some(geo.route.at(geo.nearest(q[0], q[2]).d).ele - 0.02)
                } else {
                    ways.near(q[0], q[2]).filter(|n| n.dist < 6.0).map(|n| n.h)
                };
                if let Some(to) = to {
                    let by = to - q[1];
                    for i in 0..points.len() {
                        let away = 3.5 * (i as f64 - end as f64).abs();
                        points[i][1] += by * (1.0 - smooth(4.0, 34.0, away));
                    }
                }
            }
        }
        for q in &mut points {
            *q = q.map(|v| (v * 100.0).round() / 100.0);
        }
        let half = if street { 3.0 } else { 2.0 };
        ways.add(Lane { points, half });
    }
}

fn village(geo: &RouteGeo, land: usize, k: usize, name: &str, st: &Style, out: &mut Laid) {
    let y = out.ways.yards[k];
    let seed = (land * 10 + k) as u64;
    let h = y.heading;
    // Facing the street from the right of it (1) or the left (-1).
    let inward = |side: f64| h - side * FRAC_PI_2;
    let stand = |a: f64, b: f64, heading: f64| {
        let (x, z) = y.world(a, b);
        Stand {
            at: [x, y.h(x, z), z],
            heading: wrap(heading),
        }
    };
    let mut v = Village {
        name: name.to_string(),
        at: [y.at[0], y.level, y.at[1]],
        heading: h,
        shop: stand(-7.0, -9.8, inward(-1.0)),
        ..Default::default()
    };
    for (a, b) in [
        (-3.4, 7.0),
        (8.5, 7.0),
        (9.0, -7.5),
        (17.0, 5.0),
        (-16.5, 5.0),
        (3.5, -8.5),
    ] {
        v.stands.push(stand(a, b, inward(f64::signum(b))));
    }
    // Room on either side, with the main road close by one of them.
    let room = |a: f64, b: f64, reach: f64| {
        let (x, z) = y.world(a, b);
        let s = geo.sample(x, z);
        !s.water && s.dist > reach + 7.5
    };
    let own = &OWN[land][k];
    // The ground each house covers, for what is set out about them: its
    // middle, which way it faces, and its half width and depth.
    let mut built: Vec<([f64; 2], f64, [f64; 2])> = Vec::new();
    let mut house = |v: &mut Village,
                     i: usize,
                     (kind, reach, half): (usize, f64, f64),
                     [a, b, turn]: [f64; 3],
                     size: f64| {
        let side = b.signum();
        if !room(a, b, reach) {
            return;
        }
        let (x, z) = y.world(a, b);
        let skew = if a == 0.0 {
            0.0
        } else {
            0.1 * (chance(seed, i as u64, 3) - 0.5)
        };
        let paint = roof(land, kind, st, i * 5 + k + land);
        let shade = 0.92 + 0.16 * chance(seed, i as u64, 4) as f32;
        let faces = inward(side) + turn;
        out.sets.push(Set {
            kind,
            x,
            z,
            level: Some(y.h(x, z)),
            rot: turned(faces + skew),
            scale: (size, size),
            tint: paint.map(|c| c * shade),
            reach: reach * size,
        });
        built.push(([x, z], faces, [reach * size, half * size]));
        if ![t::TORII, t::PAGODA].contains(&kind) {
            let (s, c) = faces.sin_cos();
            let off = half * size + 1.9;
            let (x, z) = (x + off * s, z + off * c);
            v.doors.push(Stand {
                at: [x, y.h(x, z), z],
                heading: wrap(faces + PI),
            });
        }
    };
    // The square's own house or hall, on whichever side has room.
    let great = st.great[k];
    let back = 14.6 + great.2;
    let far = if room(0.0, back, great.1) {
        back
    } else {
        -back
    };
    house(&mut v, 0, great, [0.0, far, 0.0], 1.0);
    // Houses down the street, the first two pairs by the square.
    let gap = if land == 4 { 20.0 } else { 16.0 };
    let mut i = 1;
    for (row, a) in [21.0, 21.0 + gap].into_iter().enumerate() {
        for (s, b) in [(-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
            // (The last places in the smaller villages are left open.)
            let empty = row == 1 && k > 0 && s * b > 0.0 && b > 0.0;
            let mut what = st.houses[(i * 3 + k) % st.houses.len()];
            if row == 0 && what.1 < 5.0 {
                what = st.houses[0];
            }
            if !empty {
                let jitter = 1.6 * (chance(seed, i as u64, 1) - 0.5);
                let set = 7.2 + what.2 + 1.5 * chance(seed, i as u64, 2);
                // How far out, how far back, and turned how far towards the
                // square.
                let (a, back, turn) = match (own.lie, row) {
                    (Lie::Green, 0) => (a + 0.5, set + 3.4, 0.5),
                    (Lie::Green, _) => (a + 2.5, set, 0.16),
                    (Lie::Yards, 1) => (a + 5.5, 7.4 + what.1, FRAC_PI_2),
                    _ => (a, set, 0.0),
                };
                let size = 0.96 + 0.08 * chance(seed, i as u64, 5);
                let at = [s * a + jitter, b * back, -b * s * turn];
                house(&mut v, i, what, at, size);
            }
            i += 1;
        }
    }

    // What stands about the square and the street.
    let from = out.sets.len();
    let mut thing = |kind: usize, a: f64, b: f64, heading: f64, size: f64, reach: f64| {
        let (x, z) = y.world(a, b);
        out.sets.push(Set {
            kind,
            x,
            z,
            level: None,
            rot: turned(heading),
            scale: (size, size),
            tint: [1.0; 3],
            reach,
        });
    };
    thing(t::WELL, 0.6, 10.2, inward(1.0), 1.0, 1.5);
    thing(t::BENCH, 5.0, 11.2, inward(1.0), 1.0, 1.0);
    thing(t::NOTICE, 13.2, -8.2, inward(-1.0) + 0.5, 1.0, 1.0);
    thing(t::RAIL, 12.5, 8.8, inward(1.0), 1.0, 1.8);
    thing(t::CRATES, -12.6, -7.6, h + 0.4, 1.0, 1.0);
    thing(t::CRATES, 29.0, 6.3, h + 2.1, 0.9, 1.0);
    thing(t::CART, -29.0, 6.6, h + 0.25, 1.0, 1.9);
    if land == 3 {
        thing(t::STALL, 9.0, -12.0, inward(1.0), 1.0, 2.0);
        thing(t::ORANGE_TREE, -11.0, 11.5, h, 1.0, 1.5);
    }
    let lamp = |a: f64, b: f64, out: &mut Laid| {
        let (x, z) = y.world(a, b);
        out.ways.lamps.push([x, z]);
        out.sets.push(Set {
            kind: st.lamp,
            x,
            z,
            level: None,
            rot: turned(inward(b.signum())),
            scale: (1.0, 1.0),
            tint: [1.0; 3],
            reach: 0.8,
        });
    };
    for (a, b) in [
        (-11.0, 5.2),
        (11.5, -5.2),
        (-13.0, -4.6),
        (12.5, 4.6),
        (-29.0, -4.4),
        (29.0, 4.4),
        (-46.0, 4.4),
        (46.0, -4.4),
    ] {
        lamp(a, b, out);
    }
    let (kind, tall, wide) = st.tree;
    let (x, z) = y.world(-7.5, 13.0);
    out.sets.push(Set {
        kind,
        x,
        z,
        level: None,
        rot: chance(seed, 9, 9) * 6.0,
        scale: (tall * wide, tall),
        tint: tree_tint(land, kind, chance(seed, 9, 8)),
        reach: 1.5,
    });
    v.heart = about(geo, land, &y, &v, st, own, far, &built, from, out).unwrap_or(v.at);
    out.villages.push(v);
}

/// How far each of the villages' own things reaches along the ground.
fn girth(kind: usize) -> f64 {
    match kind {
        t::HOPS => 4.6,
        t::GARDEN | t::NETS | t::SALT => 3.6,
        t::HEARTH | t::TREE_SEAT | t::WASHING | t::OAST_HOUSE | t::HAY_HUT => 3.2,
        t::WINDMILL => 4.5,
        t::SHEEP | t::HIVES | t::RUNE_STONE | t::BAMBOO | t::TEA => 1.2,
        t::CAIRN | t::RUSHES | t::OLIVE | t::LARCH | t::PALM => 1.6,
        _ => 2.4,
    }
}

/// What a village has of its own (`OWN`), wherever there is room for it.
/// Its houses are `built`; what stands about its square starts at `from`.
#[allow(clippy::too_many_arguments)]
fn about(
    geo: &RouteGeo,
    land: usize,
    y: &Yard,
    v: &Village,
    st: &Style,
    own: &Character,
    great: f64,
    built: &[([f64; 2], f64, [f64; 2])],
    from: usize,
    out: &mut Laid,
) -> Option<Place> {
    let free = |out: &Laid, x: f64, z: f64, r: f64| {
        let s = geo.sample(x, z);
        let apart = |p: Place, by: f64| (p[0] - x).hypot(p[2] - z) > r + by;
        !s.water
            && s.dist > r + 6.5
            && out
                .ways
                .near(x, z)
                .is_none_or(|n| n.dist > n.half + r + 0.6)
            && v.stands.iter().all(|s| apart(s.at, 1.3))
            && v.doors.iter().all(|s| apart(s.at, 0.9))
            && apart(v.shop.at, 4.6)
            && out.sets[from..].iter().all(|s| {
                let tree = t::is(s.kind, t::Group::Tree);
                apart([s.x, 0.0, s.z], if tree { 1.0 } else { s.reach + 0.3 })
            })
            && out.signs.iter().all(|s| apart(s.at, 1.0))
            && built.iter().all(|(at, faces, half)| {
                let (s, c) = faces.sin_cos();
                let (dx, dz) = (x - at[0], z - at[1]);
                let side = ((dx * c - dz * s).abs() - half[0]).max(0.0);
                let deep = ((dx * s + dz * c).abs() - half[1]).max(0.0);
                side.hypot(deep) > r + 0.4
            })
    };
    let mut stand = |kind: usize, [a, b]: [f64; 2], turn: f64, size: f64, tint: [f32; 3]| {
        let tree = t::is(kind, t::Group::Tree) || t::is(kind, t::Group::Bush);
        let strung = matches!(kind, t::GARLAND | t::PAPER_GARLAND);
        let r = girth(kind) * if tree { 1.0 } else { size };
        let at = [
            [0.0, 0.0],
            [3.0, 0.0],
            [-3.0, 0.0],
            [0.0, 2.5],
            [0.0, -2.5],
            [6.0, 0.0],
            [-6.0, 0.0],
            [6.0, 2.5],
            [-6.0, 2.5],
            [9.0, 0.0],
            [-9.0, 0.0],
        ]
        .into_iter()
        .map(|by| {
            // (Away from the street, not towards it.)
            y.world(a + by[0], b + by[1] * b.signum())
        })
        .find(|p| strung || free(out, p.0, p.1, r));
        let (x, z) = at?;
        let faces = if strung {
            out.ways.lamps.push([x, z]);
            y.heading
        } else {
            y.heading - b.signum() * FRAC_PI_2 + turn
        };
        let c = |n: u64| {
            chance(
                land as u64,
                (x * 10.0) as i64 as u64,
                (z * 10.0) as i64 as u64 + n,
            )
        };
        let built = matches!(kind, t::OAST_HOUSE | t::WINDMILL | t::HAY_HUT | t::BELFRY);
        out.sets.push(Set {
            kind,
            x,
            z,
            level: built.then(|| y.h(x, z)),
            rot: if tree { c(1) * 6.0 } else { turned(faces) },
            scale: match st.avenue.iter().chain([&st.tree]).find(|t| t.0 == kind) {
                _ if !tree => (size, size),
                Some(t) => (size * t.2, size),
                None => (size * spread(kind), size),
            },
            tint: if tree {
                tree_tint(land, kind, c(2))
            } else if kind == t::OAST_HOUSE {
                roof(land, kind, st, 1)
            } else {
                tint
            },
            reach: r,
        });
        Some([x, z])
    };
    // Across from the great house, or as near as there is room.
    let side = -great.signum();
    let (kind, size) = own.heart;
    let tint = if kind == t::BOAT_UP {
        [0.36, 0.06, 0.04]
    } else {
        [0.05, 0.085, 0.22]
    };
    let at = [
        [0.5, 16.8 * side],
        [1.5, -13.0 * side],
        [18.0, 15.0 * side],
        [-18.0, 15.0 * side],
    ]
    .into_iter()
    .find_map(|at| stand(kind, at, 0.0, size, tint));
    for &(kind, a, b, turn, size, tint) in own.about {
        stand(kind, [a, b], turn, size, tint);
    }
    let [x, z] = at?;
    out.ways.lamps.push([x, z]);
    if kind == t::TREE_SEAT {
        let (kind, tall, wide) = st.tree;
        let tall = tall * 1.35;
        out.sets.push(Set {
            kind,
            x,
            z,
            level: None,
            rot: 1.0,
            scale: (tall * wide, tall),
            tint: tree_tint(land, kind, 0.5),
            reach: 1.0,
        });
    }
    Some([x, y.h(x, z), z])
}

/// How wide a tree is for its height, where the land's style does not say.
fn spread(kind: usize) -> f64 {
    match kind {
        t::WILLOW => 1.1,
        t::PALM => 0.75,
        t::BAMBOO => 0.45,
        _ => 1.0,
    }
}

/// What a house is roofed with (on the coast, how it is painted): thatch,
/// slate and clay tiles in the Vale, tiles and shingles by the lake.
fn roof(land: usize, kind: usize, st: &Style, pick: usize) -> [f32; 3] {
    const TILES: &[[f32; 3]] = &[[0.4, 0.155, 0.08], [0.33, 0.13, 0.08], [0.43, 0.2, 0.105]];
    let of = match (land, kind) {
        (0, t::COTTAGE) => &[[0.4, 0.31, 0.18], [0.3, 0.25, 0.175], [0.46, 0.34, 0.17]],
        (0, t::STONE_HOUSE) => &[
            [0.17, 0.175, 0.185],
            [0.2, 0.185, 0.165],
            [0.26, 0.215, 0.16],
        ],
        (0, t::BRICK_HOUSE) => &[[0.16, 0.17, 0.19], [0.38, 0.145, 0.08], [0.33, 0.13, 0.085]],
        (0, _) | (1, t::LAKE_TOWNHOUSE) => TILES,
        (1, _) => &[[0.19, 0.15, 0.12], [0.23, 0.17, 0.12], [0.16, 0.14, 0.13]],
        _ => st.paint,
    };
    of[pick % of.len()]
}

/// Leaves as the land's own trees have them.
fn tree_tint(land: usize, kind: usize, a: f64) -> [f32; 3] {
    let s = 0.86 + 0.28 * a as f32;
    match land {
        0 if kind == t::MAPLE => [1.1 * s, s, 0.8 * s],
        1 => super::super::lakeside::autumn(kind, a as f32, 1.0 - a as f32).unwrap_or([s; 3]),
        _ => [s, s, 0.94 * s],
    }
}

fn signs(net: &Net, out: &mut Laid) {
    for s in net.signs {
        let (x, z) = (s.0 as f64 / 10.0, s.1 as f64 / 10.0);
        out.signs.push(Sign {
            at: [x, 0.0, z],
            fingers: s.2.iter().map(|f| (f.0, f.1.to_string())).collect(),
        });
        out.ways.lamps.push([x, z]);
        out.sets.push(Set {
            kind: t::SIGNPOST,
            x,
            z,
            level: None,
            rot: turned(s.2[0].0),
            scale: (1.0, 1.0),
            tint: [1.0; 3],
            reach: 0.4,
        });
    }
}

/// Trees along stretches of the lanes, both sides in step.
fn avenues(geo: &RouteGeo, land: usize, st: &Style, out: &mut Laid) {
    for k in 3..out.ways.lanes.len() {
        let points = out.ways.lanes[k].points.clone();
        for i in (8..points.len().saturating_sub(8)).step_by(4) {
            // Stretches of 28 points, about 100 m.
            let stretch = (i / 28) as u64;
            let own = |c: u64| chance((land * 100 + k) as u64, stretch, c);
            if own(1) > 0.42 {
                continue;
            }
            let (kind, tall, wide) = st.avenue[(own(2) * st.avenue.len() as f64) as usize];
            let (a, b) = (points[i], points[i + 1]);
            let h = (b[0] - a[0]).atan2(b[2] - a[2]);
            for side in [-1.0, 1.0] {
                let c = |n: u64| {
                    chance(
                        (land * 100 + k) as u64,
                        i as u64 * 2 + (side > 0.0) as u64,
                        n,
                    )
                };
                let off = side * (5.4 + 0.9 * c(3));
                let (x, z) = (a[0] + off * h.cos(), a[2] - off * h.sin());
                let s = geo.sample(x, z);
                let clash = out
                    .signs
                    .iter()
                    .any(|p| (p.at[0] - x).hypot(p.at[2] - z) < 6.0);
                if s.water || s.dist < 13.0 || clash || out.ways.outside(x, z) < 6.0 {
                    continue;
                }
                // (Another lane may run close by.)
                if out.ways.near(x, z).is_some_and(|n| n.dist < n.half + 2.4) {
                    continue;
                }
                let t = tall * (0.85 + 0.3 * c(4));
                out.sets.push(Set {
                    kind,
                    x,
                    z,
                    level: None,
                    rot: c(5) * 2.0 * PI,
                    scale: (t * wide, t),
                    tint: tree_tint(land, kind, 0.6 * own(3) + 0.4 * c(6)),
                    reach: 1.2,
                });
            }
        }
    }
}

/// Across the map of the ways that the shaders read, a texel a metre.
pub const MAP: usize = 2048;

impl Ways {
    /// The south-west corner of the map.
    pub fn corner(&self) -> [f64; 2] {
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in self.lanes.iter().flat_map(|l| &l.points) {
            for (k, v) in [p[0], p[2]].into_iter().enumerate() {
                lo[k] = lo[k].min(v);
                hi[k] = hi[k].max(v);
            }
        }
        std::array::from_fn(|k| ((lo[k] + hi[k] - MAP as f64) / 2.0).round())
    }

    /// The map: how far outside the nearest lane or square a texel is
    /// (from -4 m to 12), how much it is in a village, how much lamplight
    /// falls there, and half the lane's width (of 8 m).
    pub fn map(&self) -> Vec<u8> {
        self.patch([0; 2], [MAP; 2], &[])
    }

    /// The piece of the map `size` texels across from texel `from`, with
    /// `more` lamps burning than there were when the land was laid.
    pub fn patch(&self, from: [usize; 2], size: [usize; 2], more: &[[f64; 2]]) -> Vec<u8> {
        let corner = self.corner();
        let corner = [corner[0] + from[0] as f64, corner[1] + from[1] as f64];
        let mut out = vec![0u8; size[0] * size[1] * 4];
        for px in out.chunks_exact_mut(4) {
            px[0] = 255;
        }
        let mut put = |x0: f64, z0: f64, x1: f64, z1: f64, f: &dyn Fn(f64, f64, &mut [u8])| {
            let span = |a: f64, b: f64, k: usize| {
                ((a - corner[k]).floor().max(0.0) as usize)
                    ..((b - corner[k]).ceil().clamp(0.0, size[k] as f64) as usize)
            };
            for j in span(z0, z1, 1) {
                for i in span(x0, x1, 0) {
                    let at = (j * size[0] + i) * 4;
                    let (x, z) = (corner[0] + i as f64 + 0.5, corner[1] + j as f64 + 0.5);
                    f(x, z, &mut out[at..at + 4]);
                }
            }
        };
        let far = |e: f64| ((e + 4.0) / 16.0 * 255.0).round().clamp(0.0, 255.0) as u8;
        for l in &self.lanes {
            for p in l.points.windows(2) {
                let (a, b) = (p[0], p[1]);
                let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
                let l2 = (dx * dx + dz * dz).max(1e-9);
                let r = l.half + 12.0;
                put(
                    a[0].min(b[0]) - r,
                    a[2].min(b[2]) - r,
                    a[0].max(b[0]) + r,
                    a[2].max(b[2]) + r,
                    &|x, z, px| {
                        let u = (((x - a[0]) * dx + (z - a[2]) * dz) / l2).clamp(0.0, 1.0);
                        let e = (x - a[0] - dx * u).hypot(z - a[2] - dz * u) - l.half;
                        let e = far(e);
                        if e < px[0] || (px[3] == 0 && e < 255) {
                            px[0] = e;
                            px[3] = (l.half * 32.0) as u8;
                        }
                    },
                );
            }
        }
        for &(at, r, from) in &self.worn {
            const HALF: f64 = 0.8;
            let (dx, dz) = (from[0] - at[0], from[1] - at[1]);
            let l2 = (dx * dx + dz * dz).max(1e-9);
            let m = r + 12.0;
            put(
                at[0].min(from[0]) - m,
                at[1].min(from[1]) - m,
                at[0].max(from[0]) + m,
                at[1].max(from[1]) + m,
                &|x, z, px| {
                    let u = (((x - at[0]) * dx + (z - at[1]) * dz) / l2).clamp(0.0, 1.0);
                    let path = (x - at[0] - dx * u).hypot(z - at[1] - dz * u) - HALF;
                    // (Worn unevenly, as ground is.)
                    let (x, z) = (x - at[0], z - at[1]);
                    let a = x.atan2(z);
                    let edge = r * (1.0 + 0.08 * (3.0 * a + at[0]).sin() + 0.06 * (5.0 * a).cos());
                    let e = far(path.min(x.hypot(z) - edge));
                    if e < px[0] {
                        px[0] = e;
                        px[3] = (HALF * 32.0) as u8;
                    }
                },
            );
        }
        for y in &self.yards {
            let r = STREET + 12.0;
            let (x, z) = (y.at[0], y.at[1]);
            put(x - r, z - r, x + r, z + r, &|x, z, px| {
                let e = far(self.square(x, z).min(12.0));
                if e < px[0] {
                    px[0] = e;
                    px[3] = 0;
                }
                px[1] = px[1].max(((1.0 - smooth(0.0, 9.0, y.outside(x, z))) * 255.0) as u8);
            });
        }
        let lamps = self.lamps.iter().chain(more).map(|p| (p, 11.0, 255.0));
        let doors = self.doors.iter().map(|p| (p, 7.5, 110.0));
        for ([x, z], r, most) in lamps.chain(doors) {
            put(x - r, z - r, x + r, z + r, &|px, pz, out| {
                let d = (px - x).hypot(pz - z);
                let light = (1.0 - (d / r).powi(2)).max(0.0).powi(2) / (1.0 + d * d * 0.05);
                out[2] = out[2].saturating_add((light * most) as u8);
            });
        }
        out
    }
}

/// A land's ways as its plan told them, for the renderer: `None` until then.
struct Here {
    stamp: u64,
    land: usize,
    ways: Option<Rc<Ways>>,
    /// Lamps lit since, on their way to the renderer's map.
    lit: Vec<[f64; 2]>,
}

thread_local! {
    static HERE: RefCell<Here> = const {
        RefCell::new(Here {
            stamp: 1,
            land: 0,
            ways: None,
            lit: Vec::new(),
        })
    };
}

/// Have the renderer draw these ways from now on, in `land`.
pub fn show(land: usize, ways: Option<Rc<Ways>>) {
    HERE.with(|h| {
        let mut h = h.borrow_mut();
        *h = Here {
            stamp: h.stamp + 1,
            land,
            ways,
            lit: Vec::new(),
        };
    });
}

/// The ways shown now.
pub fn shown() -> Option<Rc<Ways>> {
    HERE.with(|h| h.borrow().ways.clone())
}

pub struct Newer {
    pub stamp: u64,
    pub land: i32,
    /// The map and its south-west corner.
    pub map: Option<([f64; 2], Vec<u8>)>,
}

/// Have a lamp at (x, z) throw its light on the ground and walls about it,
/// from now until the land is left.
pub fn light(x: f64, z: f64) {
    HERE.with(|h| h.borrow_mut().lit.push([x, z]));
}

/// A square of the map: where it is, how many texels across, and what is in
/// it.
pub type Square = ([usize; 2], usize, Vec<u8>);

/// The squares of the map that changed as lamps were lit, all but the first
/// `known`, as they are now; and how many lamps that makes.
pub fn since(known: usize) -> (Vec<Square>, usize) {
    const ACROSS: usize = 24;
    HERE.with(|h| {
        let h = h.borrow();
        let Some(ways) = h.ways.as_ref().filter(|_| known < h.lit.len()) else {
            return (Vec::new(), known);
        };
        let corner = ways.corner();
        let squares = h.lit[known..].iter().map(|p| {
            let from = std::array::from_fn(|k| {
                let at = p[k] - corner[k] - ACROSS as f64 / 2.0;
                at.round().clamp(0.0, (MAP - ACROSS) as f64) as usize
            });
            (from, ACROSS, ways.patch(from, [ACROSS; 2], &h.lit))
        });
        (squares.collect(), h.lit.len())
    })
}

/// What is shown now, if it is newer than `stamp`.
pub fn newer(stamp: u64) -> Option<Newer> {
    HERE.with(|h| {
        let h = h.borrow();
        (h.stamp != stamp).then(|| Newer {
            stamp: h.stamp,
            land: h.land as i32,
            map: h.ways.as_ref().map(|w| (w.corner(), w.map())),
        })
    })
}
