//! The web game's part of the 3D world, inside `src/gfx` so it can draw with
//! the app's own models: a figure who may leave the road, seen from any side,
//! at any hour between two of the app's.

pub mod bones;
pub mod bridge;
pub mod character;
pub mod courses;
pub mod crafts;
pub mod finds;
pub mod gloom;
pub mod greens;
pub mod guides;
pub mod hair;
pub mod haunts;
pub mod hoard;
pub mod horse;
pub mod people;
pub mod props;
pub mod rests;
pub mod sparks;
pub mod survey;
pub mod wares;
pub mod ways;
#[allow(clippy::approx_constant)]
mod ways_table;
pub mod wayside;
pub mod wild;

pub(crate) use super::math;
pub use super::mesh::{Frame, Joints, Mesh, MAT_GLOSS, MAT_LAMP, MAT_MATT};
pub(crate) use super::terrain::{self, TerrainData};
pub(crate) use super::wonders;

use super::{body, figure, mesh, road_cuts, srgb, GpuWorld, Look, Posed};
use crate::route::Route;
use crate::world::{Sky, Weather};
use math::*;
use std::sync::Arc;

/// Everything the 3D world is told about the one who roams it, each frame.
pub struct Roam {
    /// How far along the route the nearest road is.
    pub d: f64,
    /// Where their feet (or their horse's) are: east, up, north.
    pub at: [f64; 3],
    pub eye: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    /// How tall the view is (radians).
    pub fovy: f32,
    /// How they move, as drawn (metres a second): the rain slants by it.
    pub velocity: V3,
    /// The figure, about `at`, and whether they are on a horse: then it is
    /// the first of the horses.
    pub walker: Option<Joints>,
    pub mounted: bool,
    pub horses: Vec<Horse>,
    pub dress: character::Dress,
    /// Everyone else on foot.
    pub people: Vec<Someone>,
    /// The dark under whatever else stands about: where, how far across,
    /// and which way it is long (east and south, m).
    pub shades: Vec<([f64; 3], f32, [f32; 2])>,
    /// How far the lantern shines, 1 as it comes.
    pub shine: f32,
    /// The colour of its light.
    pub flame: V3,
    /// Triangles about `at` (x east, y up, z south).
    pub near: Vec<f32>,
    /// Triangles about `base` (east, north), with their true height.
    pub base: (f64, f64),
    pub loose: Vec<f32>,
    /// Models made once and kept on the graphics card.
    pub stood: Vec<Stood>,
    /// Fire, glow and sparks, about `base` too (`sparks.rs`).
    pub glows: Vec<f32>,
    /// The light they carry, and the nearest fire.
    pub lantern: [f64; 3],
    pub fire: [f64; 3],
    /// How bright that fire is, 1 being a beacon; and the light that goes
    /// out over the land when one catches: how far it has come (m), and how
    /// bright it still is.
    pub blaze: V3,
    /// The sky turns from the scene's own to this one.
    pub sky_to: Sky,
    /// The weather, how much of it there is, and lightning.
    pub weather: (Weather, f32),
    pub flash: f32,
    pub turned: f32,
}

/// A model made once, standing in the land: only its place is sent each
/// frame. (Its own front is north; `turn` is the way it faces, `size` how
/// many times as large as it was made.)
pub struct Stood {
    pub model: Arc<Mesh>,
    pub at: [f64; 3],
    pub turn: f32,
    pub size: f32,
}

/// A kept model and where it is drawn this frame.
pub type Placed = (Arc<Mesh>, [f32; 9]);

/// Kept model `m` at `at`, as an instance of it.
pub fn placed(m: &Arc<Mesh>, at: V3, turn: f32, size: f32) -> Placed {
    let one = [at[0], at[1], at[2], -turn, size, size, 1.0, 1.0, 1.0];
    (m.clone(), one)
}

/// Someone standing or walking about, `joints` about their feet at `at`.
pub struct Someone {
    pub at: [f64; 3],
    pub joints: Joints,
    pub dress: character::Dress,
    /// How tall, 1 being the player.
    pub tall: f32,
}

/// A horse, its bones set about its place at `at`.
pub struct Horse {
    pub at: [f64; 3],
    pub bones: Vec<M4>,
    pub slots: [V3; 12],
}

/// What a frame's figures are added to.
pub struct Drawn<'a> {
    pub riders: &'a mut Vec<Posed>,
    pub horses: &'a mut Vec<Posed>,
    pub shadow: &'a mut Vec<f32>,
    pub loose: &'a mut Vec<f32>,
    pub stood: &'a mut Vec<Placed>,
    pub glows: &'a mut Vec<f32>,
}

/// Add triangles moved by `by`.
fn moved(from: &[f32], by: V3, to: &mut Vec<f32>) {
    to.reserve(from.len());
    for v in from.chunks_exact(mesh::VERTEX_STRIDE) {
        to.extend_from_slice(&[v[0] + by[0], v[1] + by[1], v[2] + by[2]]);
        to.extend_from_slice(&v[3..]);
    }
}

impl Roam {
    pub(super) fn place(
        &self,
        rest: &[M4; body::BONES],
        rp: &dyn Fn(f64, f64, f64) -> V3,
        to: &mut Drawn,
    ) {
        let at = rp(self.at[0], self.at[1], self.at[2]);
        moved(&self.near, at, to.loose);
        let base = rp(self.base.0, 0.0, self.base.1);
        moved(&self.loose, base, to.loose);
        to.glows.extend_from_slice(&self.glows);
        for g in to.glows.chunks_exact_mut(sparks::STRIDE) {
            for (v, by) in g.iter_mut().zip(base) {
                *v += by;
            }
        }
        for s in &self.stood {
            let at = rp(s.at[0], s.at[1], s.at[2]);
            to.stood.push(placed(&s.model, at, s.turn, s.size));
        }
        if let Some(j) = &self.walker {
            let mut bones = body::skinning(rest, j).to_vec();
            shift(&mut bones, at);
            to.riders.push(Posed {
                bones,
                slots: self.dress.slots(),
                face: self.dress.face,
                lod: 0,
            });
        }
        let eye = rp(self.eye[0], self.eye[1], self.eye[2]);
        for h in &self.horses {
            let at = rp(h.at[0], h.at[1], h.at[2]);
            let off = sub(at, eye);
            // The way it faces, for the dark under it.
            let m = &h.bones[bones::CHEST];
            let along = [m[0], m[2]];
            let mut bones = h.bones.clone();
            shift(&mut bones, at);
            to.horses.push(Posed {
                bones,
                slots: h.slots,
                face: 0,
                lod: super::figure_lod(dot(off, off).sqrt() * 0.7),
            });
            to.shadow.extend_from_slice(&[
                at[0],
                at[1] + 0.03,
                at[2],
                0.42,
                along[0] * 1.1,
                along[1] * 1.1,
            ]);
        }
        for (at, r, long) in &self.shades {
            let at = rp(at[0], at[1], at[2]);
            to.shadow
                .extend_from_slice(&[at[0], at[1] + 0.03, at[2], *r, long[0], long[1]]);
        }
        for s in &self.people {
            let at = rp(s.at[0], s.at[1], s.at[2]);
            let off = sub(at, eye);
            let mut bones = body::skinning(rest, &s.joints).to_vec();
            for m in &mut bones {
                for (k, v) in m.iter_mut().enumerate() {
                    if k % 4 < 3 {
                        *v *= s.tall;
                    }
                }
            }
            shift(&mut bones, at);
            to.riders.push(Posed {
                bones,
                slots: s.dress.slots(),
                face: s.dress.face,
                lod: super::figure_lod(dot(off, off).sqrt()),
            });
            to.shadow
                .extend_from_slice(&[at[0], at[1] + 0.03, at[2], 0.33, 0.3, 0.0]);
        }
        if self.walker.is_some() && !self.mounted {
            to.shadow
                .extend_from_slice(&[at[0], at[1] + 0.03, at[2], 0.33, 0.3, 0.0]);
        }
    }

    /// The lantern and the fire, where the shaders look for a
    /// headlight and which way it points (see [`by_lantern`]).
    pub(super) fn lamp(&self, rp: &dyn Fn(f64, f64, f64) -> V3) -> (V3, V3) {
        let [a, b] = [self.lantern, self.fire].map(|p| rp(p[0], p[1], p[2]));
        (a, b)
    }
}

fn shift(bones: &mut [M4], by: V3) {
    for m in bones {
        for i in 0..3 {
            m[12 + i] += by[i];
        }
    }
}

/// The app's shaders light what a bike's headlight falls on; here the light
/// is a lantern's, all round it, and a great fire's.
pub(super) fn by_lantern(source: &str) -> String {
    const HEAD: &str = "vec3 lamp_light(vec3 p, vec3 n) {\n    if (u_lamp <= 0.0)";
    let Some(from) = source.find(HEAD) else {
        return source.to_string();
    };
    let to = from + source[from..].find("\n}\n").expect("the end of lamp_light") + 3;
    let ours = "uniform vec3 u_lantern_col;
uniform float u_shine;
uniform vec3 u_blaze;
// (Night drains the colours out of what is seen; not out of fire.)
vec3 vivid(vec3 c) {
    return max((c - u_desat * dot(c, vec3(0.3, 0.6, 0.1))) / (1.0 - u_desat), vec3(0.0));
}
vec3 glow_from(vec3 at, vec3 p, vec3 n, float reach, vec3 col) {
    vec3 l = at - p;
    float d2 = dot(l, l);
    float near = max(1.0 - d2 / (reach * reach), 0.0);
    float facing = max(dot(n, l / sqrt(max(d2, 0.01))) * 0.75 + 0.25, 0.0);
    // (By night, no brighter close by than the eye can take: it is still a
    // colour. By day and at dusk, in a wood, all there is of it.)
    return col * near * near * facing / (mix(1.0, 3.0, u_lamp) + d2 * mix(0.12, 0.075, u_lamp));
}
vec3 lamp_light(vec3 p, vec3 n) {
    if (u_lamp <= 0.0) return vec3(0.0);
    vec3 c = u_lamp * (glow_from(u_lamp_pos, p, n, 16.0 * u_shine, u_lantern_col * min(u_shine, 1.6))
                     + glow_from(u_lamp_dir, p, n, 80.0, vec3(2.7, 0.98, 0.22) * u_blaze.x));
    if (u_blaze.z > 0.0) {
        // The first light of a beacon, going out over the land.
        float d = length(p.xz - u_lamp_dir.xz) - u_blaze.y;
        float wide = 5.0 + 0.07 * u_blaze.y;
        float front = d > 0.0 ? exp(-d * d / (wide * wide)) : exp(d / (wide * 4.0));
        c += vec3(0.75, 0.30, 0.08) * u_blaze.z * front * (0.35 + 0.65 * u_lamp) * (0.55 + 0.45 * n.y);
    }
    return mix(c, vivid(c), 0.7);
}
";
    format!("{}{ours}{}", &source[..from], &source[to..])
}

/// The light part of the way from one hour's to another's.
pub(super) fn between(a: &Look, b: &Look, t: f32) -> Look {
    let v = |x: V3, y: V3| lerp(x, y, t);
    let f = |x: f32, y: f32| x + (y - x) * t;
    Look {
        sky_top: v(a.sky_top, b.sky_top),
        sky_hor: v(a.sky_hor, b.sky_hor),
        sky_anti: v(a.sky_anti, b.sky_anti),
        sun_col: v(a.sun_col, b.sun_col),
        sun_dir: norm(v(a.sun_dir, b.sun_dir)),
        fog: f(a.fog, b.fog),
        fog_falloff: f(a.fog_falloff, b.fog_falloff),
        mountains: a.mountains || b.mountains,
        clouds: f(a.clouds, b.clouds),
        cloud_lit: v(a.cloud_lit, b.cloud_lit),
        cloud_dark: v(a.cloud_dark, b.cloud_dark),
        glow: f(a.glow, b.glow),
        disk: v(a.disk, b.disk),
        stars: f(a.stars, b.stars),
        exposure: f(a.exposure, b.exposure),
        desat: f(a.desat, b.desat),
        wet: f(a.wet, b.wet),
        lamp: f(a.lamp, b.lamp).max(0.12),
        shadow: f(a.shadow, b.shadow),
        night: f(a.night, b.night),
        bloom: f(a.bloom, b.bloom),
        rays: f(a.rays, b.rays),
        grade: v(a.grade, b.grade),
        tint_shadow: v(a.tint_shadow, b.tint_shadow),
        tint_light: v(a.tint_light, b.tint_light),
        grass: std::array::from_fn(|k| v(a.grass[k], b.grass[k])),
        wind: f(a.wind, b.wind),
        aurora: f(a.aurora, b.aurora),
        snowfall: f(a.snowfall, b.snowfall),
        bow: f(a.bow, b.bow),
        halo: f(a.halo, b.halo),
        meteors: f(a.meteors, b.meteors),
        loose: f(a.loose, b.loose),
    }
}

/// Lightning, `k` of it, over the light there is.
pub(super) fn lightning(l: &mut Look, k: f32) {
    let k = k * k * 0.5 / l.exposure;
    for (c, by) in [
        (&mut l.sky_top, [0.5, 0.56, 0.72]),
        (&mut l.sky_hor, [0.6, 0.66, 0.8]),
        (&mut l.cloud_lit, [0.9, 0.98, 1.2]),
        (&mut l.cloud_dark, [0.5, 0.55, 0.7]),
        (&mut l.sun_col, [0.9, 1.0, 1.25]),
    ] {
        *c = add(*c, scale(by, k));
    }
}

/// The roads in view, all round: worked out afresh only once you have moved
/// a little way (in the app the road ahead is, every frame).
#[derive(Default)]
pub struct Roads {
    from: Option<(String, i64, i64, u64, u64)>,
    fresh: bool,
    road: Arc<Vec<f32>>,
    walls: Arc<Mesh>,
}

/// How far off roads are drawn (m).
const ROAD_VIEW: f64 = 1300.0;

impl Roads {
    /// Where the road is cut into pieces, for each stretch of it in view;
    /// none if those kept last time still do.
    pub(super) fn stretches(
        &mut self,
        route: &Route,
        d: f64,
        eye: (f64, f64),
        origin: (f64, f64),
    ) -> Vec<Vec<f64>> {
        let cell = |v: f64| (v / 12.0).round() as i64;
        let key = (
            route.id.clone(),
            cell(eye.0),
            cell(eye.1),
            origin.0.to_bits(),
            origin.1.to_bits(),
        );
        self.fresh = self.from.as_ref() != Some(&key);
        if !self.fresh {
            return Vec::new();
        }
        self.from = Some(key);
        // Round the whole loop, half of it each way.
        let half = route.length / 2.0;
        let here = 900f64.min(half);
        let heading = |s: f64| route.at(s).heading;
        let mut out = vec![road_cuts(d - here, d + here, d, heading)];
        let step = 50.0;
        let mut open: Option<f64> = None;
        let n = ((route.length - 2.0 * here) / step).floor() as i64;
        for k in 0..=n {
            let s = d + here + k as f64 * step;
            let p = route.at(s);
            let seen = k < n && (p.x - eye.0).hypot(p.z - eye.1) < ROAD_VIEW;
            match (seen, open) {
                (true, None) => open = Some(s),
                (false, Some(from)) => {
                    let near = (from..s).contains(&d);
                    let to = s.min(d + route.length - here);
                    if !near && to - from > 20.0 {
                        out.push(road_cuts(from, to, d, heading));
                    }
                    open = None;
                }
                _ => {}
            }
        }
        out
    }

    /// Keep what was just worked out, or give back what was kept.
    pub(super) fn keep(&mut self, road: Vec<f32>, walls: Mesh) -> (Arc<Vec<f32>>, Arc<Mesh>) {
        if self.fresh {
            (self.road, self.walls) = (Arc::new(road), Arc::new(walls));
        }
        (self.road.clone(), self.walls.clone())
    }
}

/// Unpack the figure (0) or the horse (1): each takes a moment.
pub fn unpack(which: u32) {
    let _ = if which == 0 {
        super::RIDER.set(figure::RIDER.load())
    } else {
        super::HORSE.set(figure::HORSE.load())
    };
}

pub fn colour([r, g, b]: [u8; 3]) -> V3 {
    srgb(r, g, b)
}

impl GpuWorld {
    /// The land drawn now, and the great things that stand in it.
    pub fn land(&self) -> Option<Arc<TerrainData>> {
        self.terrain.as_ref().and(self.land.clone())
    }
    /// Whether the far land has come too, and the great things with it.
    pub fn all_there(&self) -> bool {
        self.terrain.is_some() && self.far_there
    }
    pub fn great_things(&self) -> Arc<Vec<wonders::Wonder>> {
        self.wonders.clone()
    }
    pub fn clock(&self) -> f64 {
        self.time
    }
}
