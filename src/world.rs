//! What the 3D world is asked to draw, in the web game (VeloForge
//! has its own): the same hours and weather, other riders on the road,
//! and one who roams.

use crate::gfx::roam::Roam;
use crate::route::Route;
use eframe::egui::{Color32, Painter, Pos2};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimeOfDay {
    #[default]
    Day,
    Evening,
    Night,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(dead_code)]
pub enum Weather {
    #[default]
    Clear,
    Cloudy,
    Fog,
    Rain,
    /// White over the low ground, the sky clear above it.
    Mist,
    /// Rain with the sun still out, and a rainbow.
    Shower,
    /// Dark, wet and loud.
    Storm,
    /// Wind off the sea, the clouds torn by it.
    Gale,
    /// Petals (or leaves) torn loose by the wind.
    Blossom,
    /// Snow falling thick.
    Snow,
    /// Ice in clear air: a ring round the sun, and a false sun to each side.
    Glitter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sky {
    pub time: TimeOfDay,
    pub weather: Weather,
}

/// The view: wherever the game puts it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Camera {
    pub eye: [f64; 3],
    pub target: [f64; 3],
}

impl Camera {
    pub fn rig(self, _route: &Route, _d: f64, _lane: f64) -> ([f64; 3], [f64; 3]) {
        (self.eye, self.target)
    }
}

pub const LANE: f64 = 1.4;

/// Someone riding along the road.
#[derive(Debug, Clone)]
pub struct Figure {
    pub key: u32,
    pub d: f64,
    pub lateral: f64,
    pub crank: f32,
    pub speed: f64,
    pub effort: f32,
    pub pedalling: bool,
    pub jersey: Color32,
    pub tag: Option<String>,
}

pub struct Scene<'a> {
    pub route: &'a Route,
    pub riders: Vec<Figure>,
    pub sky: Sky,
    pub camera: Camera,
    pub dt: f64,
    pub roam: Roam,
}

/// (The page writes its own names over the view.)
pub fn name_tag(_: &Painter, _: Pos2, _: &str, _: f64) {}
