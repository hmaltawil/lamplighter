//! What stands in the way: the trees, rocks, houses and great things of the
//! land drawn now, made from their own models so an arch can be walked
//! through and a roof stood on.

use crate::gfx::roam::terrain::{self, Group, TerrainData, INSTANCE_STRIDE, OBJECTS};
use crate::gfx::roam::{wonders, Mesh};
use std::collections::HashMap;
use std::rc::Rc;

/// Across a cell of a model's shape, and the height of each of its layers
/// (metres, times its scale).
const CELL: f64 = 0.5;
const LAYERS: usize = 64;
/// Across the squares of land solids are sorted into.
const SQUARE: f64 = 24.0;
/// How high a step is taken without a jump.
const STEP: f64 = 0.55;

/// A model as columns of filled layers.
struct Shape {
    x0: i32,
    z0: i32,
    nx: i32,
    nz: i32,
    cells: Vec<u64>,
    /// Layers with walls all round them: the rooms of a house. No one goes
    /// in, but nothing is stood on there either.
    rooms: Vec<u64>,
    /// How far any of it reaches from its middle.
    reach: f64,
}

impl Shape {
    fn new(m: &Mesh) -> Shape {
        let tris: Vec<[[f32; 3]; 3]> =
            m.v.chunks_exact(30)
                // (Leaves, smoke and films of light stop no one.)
                .filter(|t| t[9] < 4.5)
                .map(|t| std::array::from_fn(|k| [t[k * 10], t[k * 10 + 1], t[k * 10 + 2]]))
                .collect();
        let (mut lo, mut hi) = ([0.0f32; 2], [0.0f32; 2]);
        for p in tris.iter().flatten() {
            for (k, v) in [p[0], p[2]].into_iter().enumerate() {
                lo[k] = lo[k].min(v);
                hi[k] = hi[k].max(v);
            }
        }
        let cell = |v: f32| (v as f64 / CELL).floor() as i32;
        let (x0, z0) = (cell(lo[0]), cell(lo[1]));
        let (nx, nz) = (cell(hi[0]) - x0 + 1, cell(hi[1]) - z0 + 1);
        let mut s = Shape {
            x0,
            z0,
            nx,
            nz,
            cells: vec![0; (nx * nz) as usize],
            rooms: vec![0; (nx * nz) as usize],
            reach: lo
                .iter()
                .chain(&hi)
                .fold(0.0f32, |a, v| a.max(v.abs()))
                .into(),
        };
        for [a, b, c] in &tris {
            let far = |p: &[f32; 3], q: &[f32; 3]| {
                (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f32>().sqrt()
            };
            let longest = far(a, b).max(far(b, c)).max(far(a, c));
            let n = ((longest as f64 / (CELL * 0.7)).ceil() as usize).clamp(1, 80);
            for i in 0..=n {
                for j in 0..=n - i {
                    let (u, v) = (i as f32 / n as f32, j as f32 / n as f32);
                    let p: [f32; 3] =
                        std::array::from_fn(|k| a[k] + (b[k] - a[k]) * u + (c[k] - a[k]) * v);
                    let y = (p[1] as f64 / CELL).floor();
                    if (0.0..LAYERS as f64).contains(&y) {
                        // (Rounding may put a point a hair past the edge.)
                        let i = (cell(p[0]) - x0).clamp(0, nx - 1);
                        let j = (cell(p[2]) - z0).clamp(0, nz - 1);
                        let at = (j * nx + i) as usize;
                        s.cells[at] |= 1 << y as u32;
                    }
                }
            }
        }
        s
    }

    /// The same of a house, its rooms closed.
    fn house(m: &Mesh) -> Shape {
        let mut s = Shape::new(m);
        let (nx, nz) = (s.nx as usize, s.nz as usize);
        // (A sill or a step in a wall is no way in.)
        let wall: Vec<u64> = s.cells.iter().map(|c| c | c << 1 | c >> 1).collect();
        s.rooms = vec![u64::MAX; nx * nz];
        // From each of the four sides, what has been met with so far.
        let mut sweep = |line: &mut dyn Iterator<Item = usize>| {
            let mut met = 0;
            for at in line {
                met |= wall[at];
                s.rooms[at] &= met;
            }
        };
        for j in 0..nz {
            sweep(&mut (0..nx).map(|i| j * nx + i));
            sweep(&mut (0..nx).rev().map(|i| j * nx + i));
        }
        for i in 0..nx {
            sweep(&mut (0..nz).map(|j| j * nx + i));
            sweep(&mut (0..nz).rev().map(|j| j * nx + i));
        }
        s
    }

    fn at(&self, x: f64, z: f64) -> Option<usize> {
        let (i, j) = (
            (x / CELL).floor() as i32 - self.x0,
            (z / CELL).floor() as i32 - self.z0,
        );
        let within = i >= 0 && j >= 0 && i < self.nx && j < self.nz;
        within.then(|| (j * self.nx + i) as usize)
    }
}

enum Form {
    /// Round, `r` across from its middle, `top` high; whether it can be
    /// stood on.
    Round {
        r: f64,
        top: f64,
        firm: bool,
    },
    Model(Rc<Shape>),
}

struct Solid {
    form: Form,
    at: [f64; 3],
    turn: (f64, f64),
    scale: [f64; 2],
}

impl Solid {
    fn reach(&self) -> f64 {
        match &self.form {
            Form::Round { r, .. } => *r,
            Form::Model(s) => s.reach * std::f64::consts::SQRT_2 * self.scale[0],
        }
    }

    /// The filled layers over (x, z), those of its rooms, and a layer's
    /// height.
    fn column(&self, s: &Shape, x: f64, z: f64) -> (u64, u64, f64) {
        // (The render's z runs south.)
        let (px, pz) = (x - self.at[0], self.at[2] - z);
        let (sin, cos) = self.turn;
        let k = self.scale[0].max(1e-3);
        let at = s.at((cos * px - sin * pz) / k, (sin * px + cos * pz) / k);
        let (col, rooms) = at.map_or((0, 0), |at| (s.cells[at], s.rooms[at]));
        (col, rooms, CELL * self.scale[1].max(1e-3))
    }

    fn stops(&self, [x, y, z]: [f64; 3], girth: f64, tall: f64) -> bool {
        match &self.form {
            Form::Round { r, top, .. } => {
                let up = y - self.at[1];
                up < *top - STEP && up > -4.0 && (x - self.at[0]).hypot(z - self.at[2]) < r + girth
            }
            Form::Model(s) => {
                let up = y - self.at[1];
                [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
                    .iter()
                    .any(|(a, b)| {
                        let (col, rooms, h) = self.column(s, x + a * girth, z + b * girth);
                        let col = col | rooms;
                        if col == 0 {
                            return false;
                        }
                        let from = ((up + STEP) / h).ceil().max(0.0) as u32;
                        let to = ((up + tall) / h).ceil();
                        if to <= from as f64 || from >= LAYERS as u32 {
                            return false;
                        }
                        let n = (to as u32).min(LAYERS as u32) - from;
                        let mask = if n >= 64 { u64::MAX } else { (1 << n) - 1 };
                        col >> from & mask != 0
                    })
            }
        }
    }

    /// The top of it under someone at (x, y, z).
    fn holds(&self, [x, y, z]: [f64; 3]) -> Option<f64> {
        let up = y - self.at[1] + STEP;
        match &self.form {
            Form::Round { r, top, firm } => {
                (*firm && up >= *top && (x - self.at[0]).hypot(z - self.at[2]) < *r)
                    .then_some(self.at[1] + top)
            }
            Form::Model(s) => {
                let (col, _, h) = self.column(s, x, z);
                let below = (up / h).floor();
                if col == 0 || below < 1.0 {
                    return None;
                }
                let n = (below as u32).min(LAYERS as u32);
                let mask = if n >= 64 { u64::MAX } else { (1 << n) - 1 };
                let under = col & mask;
                (under != 0).then(|| self.at[1] + (64 - under.leading_zeros()) as f64 * h - 0.5 * h)
            }
        }
    }
}

#[derive(Default)]
pub struct Solids {
    /// Shapes made so far, by model (great things after the land's own).
    shapes: HashMap<usize, Rc<Shape>>,
    all: Vec<Solid>,
    squares: HashMap<(i32, i32), Vec<u32>>,
    built_for: Option<(u64, u64, usize)>,
    /// What the game itself has set down: where, how far round, how high.
    pub set: Vec<([f64; 3], f64, f64)>,
}

/// Great things that no one runs into: afloat and moving, or only light.
fn passes(k: usize) -> bool {
    use wonders::*;
    k == LANTERNS
        || k == LILIES
        || k == FESTOON
        || k == SWANS
        || k == LANE_LAMPS
        || k >= FISHER
        || [BOAT, ROWBOAT, SAILBOAT, FAERING].contains(&k)
}

impl Solids {
    fn shape(&mut self, id: usize, of: impl Fn() -> Shape) -> Rc<Shape> {
        self.shapes
            .entry(id)
            .or_insert_with(|| Rc::new(of()))
            .clone()
    }

    /// Take in the land drawn now, if it is not the one already in here.
    pub fn take(&mut self, land: &TerrainData, great: &[wonders::Wonder]) {
        let key = (land.ox.to_bits(), land.oz.to_bits(), great.len());
        if self.built_for == Some(key) {
            return;
        }
        self.built_for = Some(key);
        self.all.clear();
        self.squares.clear();
        for (k, list) in land.instances.iter().enumerate() {
            if list.is_empty() || k == terrain::PAVEMENT {
                continue;
            }
            let group = OBJECTS[k].group;
            let shape = match group {
                Group::Building => Some(self.shape(k, || Shape::house(&(OBJECTS[k].model)()))),
                Group::Still if k != terrain::ROCK => {
                    Some(self.shape(k, || Shape::new(&(OBJECTS[k].model)())))
                }
                Group::Bush => continue,
                _ => None,
            };
            for i in list.chunks_exact(INSTANCE_STRIDE) {
                let (sx, sy) = (i[4] as f64, i[5] as f64);
                let form = match (&shape, group) {
                    (Some(s), _) => Form::Model(s.clone()),
                    (None, Group::Tree) => Form::Round {
                        r: 0.12 + 0.018 * sy,
                        top: sy * 0.8,
                        firm: false,
                    },
                    _ => Form::Round {
                        r: 0.42 * sx,
                        top: 0.55 * sy,
                        firm: true,
                    },
                };
                self.add(Solid {
                    form,
                    at: [land.ox + i[0] as f64, i[1] as f64, land.oz - i[2] as f64],
                    turn: (i[3] as f64).sin_cos(),
                    scale: [sx, sy],
                });
            }
        }
        for w in great {
            let near = (w.at[0] - land.ox).hypot(w.at[2] - land.oz) < 1500.0;
            if passes(w.model) || !near {
                continue;
            }
            let s = self.shape(1000 + w.model, || Shape::new(&wonders::model(w.model)));
            self.add(Solid {
                form: Form::Model(s),
                at: w.at,
                turn: (w.rot as f64).sin_cos(),
                scale: [w.scale[0] as f64, w.scale[1] as f64],
            });
        }
    }

    /// A beacon of stone (`props::beacon`) at `p`, `size` times as large: its
    /// steps to go up, and the pillar in the middle.
    pub fn beacon(&mut self, p: [f64; 3], size: f64) {
        // (Each a hair lower than it is drawn, so that none is too high a
        // step for the largest.)
        for (r, top) in [(2.3, 0.22), (1.75, 0.455), (1.2, 0.69), (0.6, 3.0)] {
            self.set.push((p, r * size, top * size));
        }
    }

    fn add(&mut self, s: Solid) {
        let r = s.reach() + 1.0;
        let sq = |v: f64| (v / SQUARE).floor() as i32;
        let n = self.all.len() as u32;
        for i in sq(s.at[0] - r)..=sq(s.at[0] + r) {
            for j in sq(s.at[2] - r)..=sq(s.at[2] + r) {
                self.squares.entry((i, j)).or_default().push(n);
            }
        }
        self.all.push(s);
    }

    fn near(&self, x: f64, z: f64) -> impl Iterator<Item = &Solid> {
        let sq = |v: f64| (v / SQUARE).floor() as i32;
        self.squares
            .get(&(sq(x), sq(z)))
            .into_iter()
            .flatten()
            .map(|&k| &self.all[k as usize])
    }

    /// Whether someone `girth` round and `tall` cannot be at `p`.
    pub fn stop(&self, p: [f64; 3], girth: f64, tall: f64) -> bool {
        self.near(p[0], p[2]).any(|s| s.stops(p, girth, tall))
            || self.set.iter().any(|(at, r, top)| {
                let up = p[1] - at[1];
                up < top - STEP && up > -4.0 && (p[0] - at[0]).hypot(p[2] - at[2]) < r + girth
            })
    }

    /// Which way is out, for someone caught in something at `p`.
    pub fn out(&self, p: [f64; 3], girth: f64, tall: f64) -> Option<[f64; 2]> {
        (1..=30).find_map(|k| {
            let r = 0.2 * f64::from(k);
            (0..16).find_map(|i| {
                let (s, c) = (f64::from(i) * std::f64::consts::TAU / 16.0).sin_cos();
                let q = [p[0] + r * s, p[1], p[2] + r * c];
                (!self.stop(q, girth, tall)).then_some([s, c])
            })
        })
    }

    /// The highest thing to stand on under someone at `p`.
    pub fn floor(&self, p: [f64; 3]) -> Option<f64> {
        self.near(p[0], p[2])
            .filter_map(|s| s.holds(p))
            .chain(self.set.iter().filter_map(|(at, r, top)| {
                let on = p[1] - at[1] + STEP >= *top && (p[0] - at[0]).hypot(p[2] - at[2]) < *r;
                on.then_some(at[1] + top)
            }))
            .max_by(f64::total_cmp)
    }

    /// Whether a wall is at `p` (for the camera: trees do not count).
    pub fn wall(&self, p: [f64; 3]) -> bool {
        self.near(p[0], p[2]).any(|s| {
            matches!(s.form, Form::Model(_)) && s.stops([p[0], p[1] - 0.6, p[2]], 0.2, 0.8)
        }) || self.set.iter().any(|(at, r, top)| {
            // (What is as thick and as high as a wall.)
            let up = p[1] - at[1];
            *r > 0.8 && *top > 3.0 && up < *top && (p[0] - at[0]).hypot(p[2] - at[2]) < r + 0.2
        })
    }
}
