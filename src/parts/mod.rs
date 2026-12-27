//! The parts of the game besides getting about and the beacons, each in a
//! folder of its own: see DESIGN.md for how they fit together.

use crate::game::Here;
use crate::gfx::roam::character::{self as body, Dress, Moves};
use crate::gfx::roam::hair;
use crate::gfx::roam::math::V3;
use crate::gfx::roam::survey::Place;
use crate::gfx::roam::{sparks, Horse, Mesh, Someone, Stood};
use serde_json::Value;
use std::sync::Arc;

pub mod dares;
mod finds;
mod horse;
pub mod quests;
mod shops;
mod villagers;
mod wayside;
mod wild;

/// In the order they run, and so the order they are offered things in.
pub fn all() -> Vec<Box<dyn Part>> {
    vec![
        Box::<quests::Quests>::default(),
        Box::<shops::Shops>::default(),
        Box::<dares::Dares>::default(),
        Box::<finds::Finds>::default(),
        Box::<horse::Horse>::default(),
        Box::<villagers::Villagers>::default(),
        Box::<wild::Wild>::default(),
        Box::<wayside::Wayside>::default(),
    ]
}

/// One part of the game. Every method but `id` may be left out.
#[allow(unused_variables)]
pub trait Part {
    /// Its name in saves and on the page: never changed.
    fn id(&self) -> &'static str;
    /// What it kept (null the first time, or from an earlier version), and
    /// what it keeps now. Kept for the whole game, not a land.
    fn load(&mut self, kept: Value) {}
    fn save(&self) -> Value {
        Value::Null
    }
    /// They have come to a land: `here.plan()` says what is where.
    fn arrive(&mut self, here: &mut Here) {}
    /// A frame, `here.dt` seconds long.
    fn step(&mut self, here: &mut Here) {}
    /// Something happened: an event as the page gets it ("lit:2:3").
    fn heard(&mut self, here: &mut Here, event: &str) {}
    /// Something was asked for on the page (`game.ask("id", what)`).
    fn does(&mut self, here: &mut Here, what: &Value) -> Result<Value, String> {
        Err("Nothing to do".into())
    }
    /// What it sets in the land: a frame's worth, near the player only.
    fn draw(&mut self, here: &mut Here, set: &mut Set) {}
    /// What it shows on the compass and the map.
    fn signs(&mut self, here: &mut Here) -> Vec<Sign> {
        Vec::new()
    }
    /// What the player is on, if it is this part's: shown before the
    /// beacons.
    fn goal(&mut self, here: &mut Here) -> Option<Goal> {
        None
    }
    /// What its own page code needs each frame: little, or null.
    fn tell(&mut self, here: &mut Here) -> Value {
        Value::Null
    }
}

/// Who says a line: a name, or no one.
pub type Speaker<'a> = Option<&'a str>;

pub struct Sign {
    /// The picture for it: one of `ICON` on the page, or a part's own.
    pub kind: &'static str,
    pub at: Place,
    /// Its name in the map's list; those without are only drawn.
    pub name: Option<String>,
}

pub struct Goal {
    pub title: String,
    pub hint: String,
    /// The picture and place to make for.
    pub at: Option<(&'static str, Place)>,
}

/// A dark patch under something: see `Roam::shades`.
pub type Shade = (Place, f32, [f32; 2]);

/// What is set in the land this frame. Shapes are drawn about where the
/// player arrived: [`Set::rel`] turns a place into one of the mesh's.
pub struct Set {
    pub mesh: Mesh,
    /// Seconds, for things that move.
    #[allow(dead_code)]
    pub t: f32,
    from: Place,
    you: Place,
    people: Vec<Someone>,
    stood: Vec<Stood>,
    /// Horses besides the player's own.
    pub horses: Vec<Horse>,
    shades: Vec<Shade>,
}

/// Someone to draw.
pub struct Person<'a> {
    pub at: Place,
    pub moves: Moves,
    pub dress: &'a Dress,
    pub hat: bool,
}

#[allow(dead_code)]
impl Set {
    pub fn new(mesh: Mesh, from: Place, you: Place, clock: f64) -> Set {
        Set {
            mesh,
            t: (clock % 3600.0) as f32,
            from,
            you,
            people: Vec::new(),
            stood: Vec::new(),
            shades: Vec::new(),
            horses: Vec::new(),
        }
    }

    pub fn done(self) -> (Mesh, Vec<Someone>, Vec<Stood>, Vec<Shade>) {
        (self.mesh, self.people, self.stood, self.shades)
    }

    pub fn rel(&self, p: Place) -> V3 {
        [
            (p[0] - self.from[0]) as f32,
            p[1] as f32,
            -(p[2] - self.from[2]) as f32,
        ]
    }

    pub fn away(&self, p: Place) -> f64 {
        (p[0] - self.you[0]).hypot(p[2] - self.you[2])
    }

    /// A model made once and kept (in the part, in an `Arc`), stood at `p`:
    /// it lies ready on the graphics card and costs next to nothing, however
    /// fine. For all that does not change shape from frame to frame.
    pub fn stand(&mut self, m: &Arc<Mesh>, p: Place, facing: f64, size: f32) {
        self.alight(m, self.rel(p), facing, size);
        self.stood.push(Stood {
            model: m.clone(),
            at: p,
            turn: facing as f32,
            size,
        });
    }

    /// Something made afresh this frame, stood at `p`, turned to face `facing` (its
    /// own front is north) and `size` times as large.
    pub fn model(&mut self, m: &Mesh, p: Place, facing: f64, size: f32) {
        let at = self.rel(p);
        let (s, c) = (facing as f32).sin_cos();
        self.mesh.v.reserve(m.v.len());
        for v in m.v.chunks_exact(10) {
            let turn = |x: f32, z: f32| [c * x - s * z, s * x + c * z];
            let ([x, z], [nx, nz]) = (turn(v[0], v[2]), turn(v[3], v[5]));
            let place = [at[0] + size * x, at[1] + size * v[1], at[2] + size * z];
            self.mesh.v.extend_from_slice(&place);
            self.mesh
                .v
                .extend_from_slice(&[nx, v[4], nz, v[6], v[7], v[8], v[9]]);
        }
        self.alight(m, at, facing, size);
    }

    /// The lights of a model that stands at `at`.
    fn alight(&mut self, m: &Mesh, at: V3, facing: f64, size: f32) {
        let (s, c) = (facing as f32).sin_cos();
        let set = |p: V3| {
            let [x, z] = [c * p[0] - s * p[2], s * p[0] + c * p[2]];
            [at[0] + size * x, at[1] + size * p[1], at[2] + size * z]
        };
        sparks::copy(&mut self.mesh, m, set, size);
    }

    /// Someone on foot, in a tunic and a hat if they have one. (A dozen in
    /// sight at most.)
    pub fn person(&mut self, p: &Person) {
        if self.away(p.at) > 140.0 {
            return;
        }
        let joints = body::joints(&p.moves);
        let mut m = Mesh::default();
        body::tunic(&mut m, &joints, p.dress);
        if p.hat {
            body::hat(&mut m, &joints, p.dress);
        }
        hair::paint(&mut m, &joints, p.dress.worn, p.dress.hair);
        self.model(&m, p.at, 0.0, 1.0);
        self.people.push(Someone {
            at: p.at,
            joints,
            dress: *p.dress,
            tall: 1.0,
        });
    }

    /// The dark under something that stands at `p`, `r` across to each side
    /// and `long` the way it faces.
    pub fn shade(&mut self, p: Place, facing: f64, r: f32, long: f32) {
        let (s, c) = (facing as f32).sin_cos();
        self.shades.push((p, r, [long * s, -long * c]));
    }

    /// Someone whose clothes the part makes itself, in `mesh`.
    pub fn someone(&mut self, s: Someone) {
        self.people.push(s);
    }
}
