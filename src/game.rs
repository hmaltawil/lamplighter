//! Lamplighter: the land is dark, and its beacons are out. How you get about
//! (on foot, by glider, horse and boat), what you light and find, and what the
//! page is told of it.

use crate::gfx::roam::character::{self as body, Boat, Cape, Dress, Moves, Seat};
use crate::gfx::roam::math::{scale, V3};
use crate::gfx::roam::survey::{Place, Plan};
use crate::gfx::roam::terrain::{Group, INSTANCE_STRIDE, OBJECTS};
use crate::gfx::roam::wares;
use crate::gfx::roam::ways::Ways;
use crate::gfx::roam::{self, props, sparks, Mesh, Roam, MAT_MATT};
use crate::gfx::{Detail, GpuWorld, Graphics, Quality};
use crate::horse::{HorseLook, Steed, COATS};
use crate::lands::{self, Kind, LANDS};
use crate::parts::{self, Goal, Part, Set};
use crate::route::Route;
use crate::solid::Solids;
use crate::world::{Camera, Scene, Sky, TimeOfDay, Weather};
use eframe::egui::{Painter, Pos2, Rect, Vec2};
use lamplighter_rules::pack::{self, Given, Pack, Reward};
use lamplighter_rules::{Stat, Stats};
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

mod glow;
mod ground;
mod here;
mod ride;
mod skies;
mod ways;
pub use here::{Here, Show};

/// The six beacons of a land, by what lighting them takes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Trial {
    Hearth,
    Hill,
    /// Out on the water, or deep in the woods.
    Far,
    Sky,
    Courier,
    Wisps,
}

const TRIALS: [Trial; 6] = [
    Trial::Hearth,
    Trial::Hill,
    Trial::Far,
    Trial::Sky,
    Trial::Courier,
    Trial::Wisps,
];

/// Beacons lit for the night to turn to dusk, and dusk to day.
const DUSK: usize = 1;
const DAY: usize = 4;
/// Seconds for the sky to turn.
const TURNING: f64 = 7.0;
/// How near a lit beacon the lantern fills, and how fast (each second).
const BY_FIRE: f64 = 16.0;
const FILLS: f64 = 45.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    Foot,
    Glide,
    Horse,
    Boat,
}

/// What the player asks for this frame.
#[derive(Clone, Copy, Default)]
pub struct Wish {
    /// Right and forward, -1 to 1.
    pub go: [f64; 2],
    /// The view turned by (radians).
    pub look: [f64; 2],
    pub jump: bool,
    pub fast: bool,
    pub act: bool,
    pub ride: bool,
    /// Whatever is offered on [Q].
    pub tool: bool,
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Saved {
    #[serde(default)]
    pub lit: [bool; 6],
    #[serde(default)]
    pub notes: [bool; 5],
    #[serde(default)]
    pub rings: Vec<bool>,
    #[serde(default)]
    pub wisps: Vec<bool>,
    /// Where they last stood on dry ground: they come back there.
    #[serde(default)]
    pub at: Option<[f64; 2]>,
    /// The player's own mark on the map: east and north.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin: Option<[f64; 2]>,
}

/// Where the nearest road is, seen from a place: the main road or a lane.
#[derive(Clone, Copy, Default)]
struct Road {
    /// How far along the main road (the nearest of it, from a lane).
    d: f64,
    /// Metres right of its middle, and half its width.
    off: f64,
    half: f64,
    heading: f64,
    /// Which lane it is, and which of its points comes before.
    lane: Option<(usize, usize)>,
}

struct You {
    way: Way,
    at: [f64; 3],
    v: [f64; 3],
    heading: f64,
    /// Horse, glider and boat: along where they face.
    speed: f64,
    turning: f64,
    grounded: bool,
    /// Seconds since the ground was left.
    aloft: f64,
    /// Whether they jumped off it, and how long a jump asked for in the air
    /// is still kept for the ground.
    leapt: bool,
    soon: f64,
    stride: f64,
    /// Eased for the pose.
    air: f32,
    glide: f32,
    sit: f32,
    crouch: f32,
    lean: f32,
    dive: f32,
    reach: f32,
    gusts: f64,
    lift: f64,
    /// Seconds the sail has been held right back.
    reined: f64,
    pitch: f32,
    ride: f32,
    seat: Seat,
    /// Where they are still drawn from where they are, getting on or off.
    hop: [f64; 3],
    climb: Option<ride::Climb>,
    fuss: Option<ride::Fuss>,
    /// Whether they last steered by looking where to go.
    by_eye: bool,
}

#[derive(Serialize)]
struct Mark {
    kind: &'static str,
    /// On the screen, 0 to 1 from the top left, if it is in front.
    x: f32,
    y: f32,
    ahead: bool,
    /// Which way it lies from where you look (radians, right positive).
    bearing: f64,
    away: f64,
    at: [f64; 2],
    goal: bool,
    /// What the map calls it, if it is one of a part's.
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
}

#[derive(Serialize)]
struct Told<'a> {
    ready: bool,
    error: Option<String>,
    way: &'static str,
    speed: f64,
    height: f64,
    gusts: f64,
    at: [f64; 2],
    up: f64,
    facing: f64,
    view: f64,
    prompt: Option<String>,
    goal: String,
    hint: String,
    timer: Option<f64>,
    marks: Vec<Mark>,
    lit: [bool; 6],
    notes: [bool; 5],
    hour: usize,
    events: Vec<String>,
    glims: u32,
    renown: u32,
    rank: u32,
    light: f64,
    holds: f64,
    holds_gusts: f64,
    /// What breath the horse has left to gallop with, 0 to 1, while it is
    /// ridden; and whether it must rest first.
    #[serde(skip_serializing_if = "Option::is_none")]
    wind: Option<(f64, bool)>,
    tool: Option<String>,
    parts: &'a serde_json::Map<String, serde_json::Value>,
}

pub struct Game {
    pub pack: Pack,
    stats: Stats,
    /// The parts of the game besides the beacons: taken out while they run.
    parts: Vec<Box<dyn Part>>,
    dress: Dress,
    /// What parts asked for: what this frame offers, to be held still, to
    /// go slower, to be pushed, and a time to show.
    offered: Option<String>,
    showing: Option<Show>,
    tool: Option<String>,
    held: bool,
    slowed: f64,
    shoved: [f64; 2],
    shown_time: Option<f64>,
    /// Against the clock: held back, the sail slows but does not stop.
    hurried: bool,
    /// The same, for the dares: beacons that will not light yet, whether the
    /// dark is back over a lit land, light thrown somewhere, a view from
    /// further off, and the part whose goal comes before the others'.
    kept_dark: [usize; 6],
    benighted: bool,
    thrown: Option<Place>,
    /// Air that goes up here (m/s), this frame; and the nearest thing
    /// still hidden.
    rising: f64,
    scent: Option<Place>,
    /// Lamps and fires of the lanes that shades keep away from.
    lamplight: Vec<Place>,
    /// Sat down somewhere: for a frame; and until they are up again.
    seated: bool,
    ashore: bool,
    far_view: bool,
    pressing: Option<&'static str>,
    /// Where they are to be put down when the land is there.
    back_to: Option<[f64; 2]>,
    /// The ring last flown through, until it is left behind.
    through: Option<usize>,
    /// Whether [Q] is held down, and where the lantern was last drawn.
    using: bool,
    lantern: Place,
    /// Where a part would have them see from, and at what; and where the
    /// view was from last.
    watched: Option<[Place; 2]>,
    eye: Place,
    /// How much of that is left once it is over, as the view goes back.
    parting: f64,
    /// Whether the parts know of the land they are in.
    arrived: bool,
    world: GpuWorld,
    land: usize,
    route: Route,
    plan: Option<Rc<Plan>>,
    ways: Rc<Ways>,
    pub saved: Saved,
    solids: Solids,
    you: You,
    road: Road,
    was: Wish,
    view: [f64; 2],
    /// Which side things in the way were last gone round by.
    side: f64,
    /// Seconds since the player last turned the view.
    let_be: f64,
    /// As the player has it: how many times as far off the view stands, and
    /// whether it comes round behind them by itself.
    pub sight: (f64, bool),
    eye_back: f64,
    eye_up: f64,
    /// How much more level than `view` the camera looks, under a roof.
    eye_dip: f64,
    cape: Cape,
    boat: Boat,
    clock: f64,
    /// How bright each beacon burns (it takes a moment to catch).
    burning: [f32; 6],
    carrying: Option<f64>,
    hour: TimeOfDay,
    turned: f64,
    pub skies: skies::Skies,
    /// Bursts of light, and what glimmers after dark.
    glow: glow::Glow,
    freed: Option<f64>,
    others: Vec<ride::Traveller>,
    steed: Steed,
    pub look: HorseLook,
    events: Vec<String>,
    /// Something to write down nearby: which note, and where it is.
    near_note: Option<(usize, f64)>,
    frames: u64,
    pub detail: Detail,
    /// Whether the player holds the camera's look at a set angle (pictures).
    pub posed: Option<[f64; 5]>,
}

fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

fn ease(from: f64, to: f64, rate: f64, dt: f64) -> f64 {
    from + (to - from) * (1.0 - (-rate * dt).exp())
}

fn ease32(from: f32, to: f32, rate: f32, dt: f64) -> f32 {
    from + (to - from) * (1.0 - (-rate * dt as f32).exp())
}

fn far(a: [f64; 3], b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

fn hour_for(lit: usize) -> TimeOfDay {
    match lit {
        n if n >= DAY => TimeOfDay::Day,
        n if n >= DUSK => TimeOfDay::Evening,
        _ => TimeOfDay::Night,
    }
}

impl Game {
    pub fn new(land: usize, saved: Saved, pack: Pack) -> Game {
        let mut parts = parts::all();
        for p in &mut parts {
            p.load(pack.parts.get(p.id()).cloned().unwrap_or_default());
        }
        Game {
            stats: pack.stats(),
            pack,
            parts,
            ..Game::on(GpuWorld::default(), land, saved)
        }
    }

    fn on(world: GpuWorld, land: usize, saved: Saved) -> Game {
        roam::ways::show(land, None);
        let route = lands::route(land);
        let from = LANDS[land].from;
        let p = route.at(from);
        let hour = hour_for(saved.lit.iter().filter(|l| **l).count());
        let others = Game::travellers(land, from);
        // Waiting on the grass, where the road begins.
        let beside = {
            let (s, c) = (p.heading + 0.9).sin_cos();
            [p.x + 7.0 * s, p.ele, p.z + 7.0 * c]
        };
        Game {
            world,
            land,
            plan: None,
            ways: Rc::default(),
            solids: Solids::default(),
            you: You {
                way: Way::Foot,
                at: [p.x, p.ele + 0.05, p.z],
                v: [0.0; 3],
                heading: p.heading,
                speed: 0.0,
                turning: 0.0,
                grounded: true,
                aloft: 0.0,
                leapt: false,
                soon: 0.0,
                stride: 0.0,
                ride: 0.0,
                seat: Seat::default(),
                hop: [0.0; 3],
                climb: None,
                fuss: None,
                by_eye: false,
                air: 0.0,
                glide: 0.0,
                sit: 0.0,
                crouch: 0.0,
                lean: 0.0,
                dive: 0.0,
                reach: 0.0,
                gusts: 9.0,
                lift: 0.0,
                reined: 0.0,
                pitch: 0.0,
            },
            road: Road::default(),
            was: Wish::default(),
            view: [p.heading, -0.1],
            side: 1.0,
            let_be: 9.0,
            sight: (1.0, true),
            eye_back: 5.4,
            eye_up: p.ele + 1.5,
            eye_dip: 0.0,
            cape: Cape::default(),
            boat: Boat::default(),
            clock: 40.0,
            burning: saved.lit.map(|l| if l { 1.0 } else { 0.0 }),
            carrying: None,
            hour,
            turned: 1.0,
            skies: skies::Skies::default(),
            glow: glow::Glow::default(),
            freed: None,
            others,
            steed: Steed::new(beside, p.heading - 0.6),
            look: HorseLook::default(),
            events: Vec::new(),
            near_note: None,
            frames: 0,
            detail: Detail {
                level: Quality::High,
                graphics: Quality::High.graphics(),
                render_scale: 1.0,
            },
            posed: None,
            saved,
            route,
            pack: Pack::default(),
            stats: Stats::default(),
            parts: Vec::new(),
            dress: Dress::default(),
            offered: None,
            showing: None,
            tool: None,
            held: false,
            slowed: 1.0,
            shoved: [0.0; 2],
            shown_time: None,
            hurried: false,
            kept_dark: [0; 6],
            benighted: false,
            thrown: None,
            rising: 0.0,
            scent: None,
            lamplight: Vec::new(),
            seated: false,
            ashore: false,
            far_view: false,
            pressing: None,
            back_to: None,
            through: None,
            using: false,
            lantern: [p.x, p.ele + 1.0, p.z],
            watched: None,
            eye: [p.x, p.ele + 1.6, p.z],
            parting: 0.0,
            arrived: false,
        }
    }

    /// Another land, on the same graphics.
    pub fn go_to(&mut self, land: usize, saved: Saved) {
        let world = std::mem::take(&mut self.world);
        let mut solids = std::mem::take(&mut self.solids);
        solids.set.clear();
        let detail = self.detail;
        *self = Game {
            solids,
            detail,
            skies: self.skies.afresh(),
            pack: std::mem::take(&mut self.pack),
            stats: self.stats.clone(),
            parts: std::mem::take(&mut self.parts),
            dress: self.dress,
            look: self.look,
            ..Game::on(world, land, saved)
        };
    }

    pub fn set_plan(&mut self, plan: Plan) {
        self.saved.rings.resize(plan.rings.len(), false);
        self.saved.wisps.resize(plan.wisps.len(), false);
        if far(self.you.at, plan.start) > 200.0 {
            self.you.at = plan.start;
        }
        // Back to where they last stood, once the land is there to stand on.
        self.back_to = self
            .saved
            .at
            .filter(|a| self.lit() > 0 && far(plan.start, [a[0], 0.0, a[1]]) < 3000.0);
        if let Some([x, z]) = self.back_to {
            self.put(x, z);
            // (Whatever land is drawn now may be the last one's.)
            self.back_to = Some([x, z]);
        }
        self.solids.set.clear();
        for (k, b) in plan.beacons.iter().enumerate() {
            if k != 2 || !plan.afloat {
                self.solids.beacon(*b, 1.0);
            }
        }
        let places = plan.beacons.iter().chain([&plan.ember]);
        let mut places: Vec<_> = places.map(|b| (b[0], b[2])).collect();
        // Room to take off from the hill, too.
        if let (Some(hill), Some(ring)) = (plan.beacons.get(1), plan.rings.first()) {
            for t in [0.33, 0.66, 1.0] {
                let at = |k: usize| hill[k] + (ring[k] - hill[k]) * t;
                places.push((at(0), at(2)));
            }
        }
        places.extend(plan.places.kept_clear().map(|p| (p[0], p[2])));
        // (The First Lamp's ring is wider than the rest.)
        if let Some(ring) = plan.places.ring {
            places.extend((0..8).map(|k| {
                let (s, c) = (f64::from(k) * std::f64::consts::TAU / 8.0).sin_cos();
                (ring[0] + 9.0 * s, ring[2] + 9.0 * c)
            }));
        }
        places.extend(plan.dares.kept_clear().into_iter().map(|p| (p[0], p[2])));
        places.extend(plan.hoard.places().map(|p| (p[0], p[2])));
        places.extend(plan.wayside.kept_clear().map(|p| (p[0], p[2])));
        roam::bridge::keep_clear(places);
        self.ways = Rc::new(Ways::of(&plan));
        roam::ways::show(self.land, Some(self.ways.clone()));
        self.plan = Some(Rc::new(plan));
    }

    pub fn quality(&mut self, level: u32, scale: f32) {
        let level = match level {
            0 => Quality::Low,
            1 => Quality::Medium,
            _ => Quality::High,
        };
        let mut graphics = level.graphics();
        if level == Quality::Low {
            graphics.shadows = Graphics::SOFT;
            graphics.grass = Graphics::SOME;
        }
        self.detail = Detail {
            level,
            graphics,
            render_scale: scale,
        };
    }

    pub fn error(&self) -> Option<String> {
        self.world.error()
    }

    fn lit(&self) -> usize {
        self.saved.lit.iter().filter(|l| **l).count()
    }

    /// For looking at the game while building it.
    pub fn happens(&mut self, what: &str) {
        match what {
            "coins" => self.give(&pack::BEACON[0], ""),
            _ => self.say(what),
        }
    }

    fn say(&mut self, what: impl Into<String>) {
        self.events.push(what.into());
    }

    // --- getting about -----------------------------------------------------

    fn step(&mut self, wish: &Wish, dt: f64) {
        let jump = wish.jump && !self.was.jump;
        let ride = wish.ride && !self.was.ride;
        let dt = dt * self.slowed;
        if self.shoved != [0.0; 2] {
            self.shift(self.shoved.map(|v| v * dt), 0.32, 1.7);
            let left = (-3.5 * dt).exp();
            self.shoved = self.shoved.map(|v| v * left);
            if self.shoved[0].hypot(self.shoved[1]) < 0.2 {
                self.shoved = [0.0; 2];
            }
        }
        let fast = wish.fast && !self.was.fast;
        self.road = self.find_road(self.you.at[0], self.you.at[2]);
        match self.you.way {
            Way::Foot => self.walk(wish, jump, ride, dt),
            Way::Glide => self.glide(wish, jump, fast, dt),
            Way::Horse => self.ride(wish, jump, ride, dt),
            Way::Boat => self.sail(wish, jump, dt),
        }
        if !self.riding() {
            self.alone(dt);
        }
        let p = self.you.at;
        let dry = self.water().is_none_or(|w| w < p[1] + 0.05);
        let there = self.plan.is_some() && self.back_to.is_none() && self.world.land_ready();
        if there && self.you.grounded && dry && matches!(self.you.way, Way::Foot | Way::Horse) {
            self.saved.at = Some([p[0], p[2]]);
        }
        let most = self.stats.get(Stat::Gusts);
        let every = self.stats.get(Stat::GustEvery);
        let y = &mut self.you;
        if y.grounded {
            y.gusts += dt / every;
        }
        y.gusts = y.gusts.min(most);
    }

    // --- the view ----------------------------------------------------------

    fn look(&mut self, wish: &Wish, dt: f64) -> Camera {
        let [lx, ly] = wish.look;
        if lx != 0.0 || ly != 0.0 {
            self.let_be = 0.0;
        } else {
            self.let_be += dt;
        }
        self.view[0] = wrap(self.view[0] + lx);
        self.view[1] = (self.view[1] + ly).clamp(-1.25, 0.6);
        let y = &self.you;
        let going = y.v[0].hypot(y.v[2]).max(y.speed.abs());
        if self.sight.1 && self.let_be > 0.9 && going > 1.5 {
            // Left alone, the view comes round behind.
            let off = wrap(y.heading - self.view[0]);
            let rate = match y.way {
                Way::Foot => 0.9 * (1.0 - (off.abs() / PI).powi(2)).max(0.0),
                Way::Boat => 1.6,
                _ => 2.4,
            };
            self.view[0] = wrap(self.view[0] + off * (1.0 - (-rate * dt).exp()));
            let level = match y.way {
                Way::Foot if self.far_view => 0.05,
                Way::Foot => -0.12,
                Way::Horse => -0.13 + 0.45 * f64::from(y.pitch).atan().clamp(-0.4, 0.4),
                Way::Glide => -0.24 - 0.22 * f64::from(y.dive),
                Way::Boat => -0.16,
            };
            self.view[1] = ease(self.view[1], level, 0.9, dt);
        }
        let (back, up) = match y.way {
            Way::Foot => (4.6 + 0.12 * going, 1.62),
            Way::Horse => (5.7 + 0.10 * going, 2.1),
            Way::Glide => (8.6 + 0.08 * going, 2.1),
            Way::Boat => (8.2, 1.9),
        };
        let (back, up) = if self.far_view {
            // (Something tall stands there: from lower, and looking up.)
            (back + 4.4, up + 1.7)
        } else {
            (back * self.sight.0, up)
        };
        self.eye_up = ease(self.eye_up, y.at[1] + up, 14.0, dt);
        if (self.eye_up - y.at[1] - up).abs() > 3.0 {
            self.eye_up = y.at[1] + up;
        }
        let aside = y.climb.map_or([0.0; 2], |c| c.aside(y.heading));
        let target = [
            y.at[0] + y.hop[0] + aside[0],
            self.eye_up,
            y.at[2] + y.hop[2] + aside[1],
        ];
        let (sy, cy) = self.view[0].sin_cos();
        // In front of any wall between.
        let room = |pitch: f64| {
            let (sp, cp) = pitch.sin_cos();
            let mut k = 0.8;
            while k < back {
                let p = [
                    target[0] - sy * cp * k,
                    target[1] - sp * k,
                    target[2] - cy * cp * k,
                ];
                if self.solids.wall(p) {
                    return (k - 0.4).max(0.7);
                }
                k += 0.4;
            }
            back
        };
        // Under a low roof, lower rather than close against it.
        let (mut dip, mut most) = (0.0, room(self.view[1]));
        let mut by = 0.08;
        while most < 3.4 && self.view[1] + by < 0.1 {
            let r = room(self.view[1] + by);
            if r > most + 0.6 {
                (dip, most) = (by, r);
            }
            by += 0.08;
        }
        self.eye_dip = ease(self.eye_dip, dip, if dip > 0.0 { 6.0 } else { 1.5 }, dt);
        let pitch = self.view[1] + self.eye_dip;
        let room = room(pitch);
        let (sp, cp) = pitch.sin_cos();
        let rate = if room < self.eye_back { 18.0 } else { 2.5 };
        self.eye_back = ease(self.eye_back, room, rate, dt);
        let b = self.eye_back;
        let mut eye = [
            target[0] - sy * cp * b,
            target[1] - sp * b,
            target[2] - cy * cp * b,
        ];
        let least = self
            .ground(eye[0], eye[2])
            .unwrap_or(-1e9)
            .max(self.water().unwrap_or(-1e9))
            + 0.45;
        eye[1] = eye[1].max(least);
        Camera { eye, target }
    }

    // --- beacons, wisps and notes ------------------------------------------

    fn play(&mut self, wish: &Wish, dt: f64) -> Option<String> {
        let act = wish.act && !self.was.act;
        let p = self.you.at;
        if let Some([x, z]) = self.saved.pin {
            if (x - p[0]).hypot(z - p[2]) < 10.0 {
                self.saved.pin = None;
                self.say("pinned");
                self.say("save");
            }
        }
        let plan = self.plan.take()?;
        let mut prompt = None;
        let slow = self.you.way != Way::Glide;
        for (k, trial) in TRIALS.iter().enumerate() {
            if self.saved.lit[k] {
                continue;
            }
            let b = plan.beacons[k];
            let reach = if *trial == Trial::Far && plan.afloat {
                9.0
            } else {
                5.0
            };
            let here = far(p, b) < reach && (p[1] - b[1]).abs() < 7.0;
            if here && self.kept_dark[k] > 0 && *trial != Trial::Courier {
                prompt = Some(match self.kept_dark[k] {
                    1 => "Too dark: a shade keeps it".into(),
                    n => format!("Too dark: {n} shades keep it"),
                });
                continue;
            }
            match trial {
                Trial::Courier => {
                    if self.carrying.is_some() && far(p, b) < 9.0 && (p[1] - b[1]).abs() < 9.0 {
                        self.carrying = None;
                        self.light(k, &plan);
                    } else if here && self.carrying.is_none() {
                        prompt =
                            Some("It needs a flame brought from the brazier up the road".into());
                    }
                    if self.carrying.is_none() && far(p, plan.ember) < 5.0 && slow {
                        prompt = Some("[E] Take the flame, and hurry".into());
                        if act {
                            self.carrying = Some(self.stats.get(Stat::Ember));
                            self.say("carry");
                            self.say("sound:light");
                        }
                    }
                }
                Trial::Sky if here => {
                    let left = self.saved.rings.iter().filter(|r| !**r).count();
                    if left > 0 {
                        prompt = Some(format!(
                            "{left} ring{} still dark. Glide through them from the hill",
                            if left == 1 { "" } else { "s" }
                        ));
                    } else {
                        prompt = Some("[E] Light the beacon".into());
                        if act {
                            self.light(k, &plan);
                        }
                    }
                }
                Trial::Wisps if here => {
                    let left = self.saved.wisps.iter().filter(|r| !**r).count();
                    if left > 0 {
                        prompt = Some(format!("Bring it the wisps: {left} still wandering"));
                    } else {
                        prompt = Some("[E] Light the beacon".into());
                        if act {
                            self.light(k, &plan);
                        }
                    }
                }
                _ if here => {
                    prompt = Some("[E] Light the beacon".into());
                    if act {
                        self.light(k, &plan);
                    }
                }
                _ => {}
            }
        }
        // The flame burns down as it is carried.
        if let Some(t) = &mut self.carrying {
            *t -= dt;
            if *t <= 0.0 {
                self.carrying = None;
                self.say("out");
                self.say("sound:out");
            }
        }
        for (k, r) in plan.rings.iter().enumerate() {
            let d = [p[0] - r[0], p[1] + 1.4 - r[1], p[2] - r[2]];
            let away = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            let within = away < f64::from(props::RING) + 1.5;
            if self.through == Some(k) && away > 14.0 {
                self.through = None;
            }
            if within && self.saved.rings[k] && self.through != Some(k) {
                // One lit before still carries whoever flies through it.
                if self.you.way == Way::Glide && !self.saved.lit[3] {
                    self.you.v[1] = self.you.v[1].max(0.0) + 3.0;
                    self.you.speed += 2.0;
                    self.say(format!("sound:ring{}", k + 1));
                }
                self.through = Some(k);
            }
            if !self.saved.rings[k] && within {
                self.through = Some(k);
                self.saved.rings[k] = true;
                if self.you.way == Way::Glide {
                    self.you.v[1] = self.you.v[1].max(0.0) + 4.0;
                    self.you.speed += 3.0;
                    self.you.gusts += 1.0;
                }
                let done = self.saved.rings.iter().filter(|r| **r).count();
                self.say(format!("ring:{done}:{}", plan.rings.len()));
                self.say(format!("sound:ring{done}"));
                self.give_once(&format!("ring:{}:{k}", self.land), &pack::TRIFLE, "");
                self.say("save");
            }
        }
        for (k, w) in plan.wisps.iter().enumerate() {
            if !self.saved.wisps[k] && far(p, *w) < 2.0 && (p[1] - w[1]).abs() < 4.0 {
                self.saved.wisps[k] = true;
                self.you.gusts = 9.0;
                let done = self.saved.wisps.iter().filter(|r| **r).count();
                self.say(format!("wisp:{done}:{}", plan.wisps.len()));
                self.say(format!("sound:wisp{done}"));
                self.give_once(&format!("wisp:{}:{k}", self.land), &pack::TRIFLE, "");
                self.say("save");
            }
        }
        self.plan = Some(plan);
        if act && prompt.is_some() {
            self.you.reach = 1.0;
        }
        prompt
    }

    /// What there is to write down, when nothing else is offered.
    fn jot(&mut self, act: bool, prompt: Option<String>) -> Option<String> {
        let slow = self.you.way != Way::Glide;
        if self.frames.is_multiple_of(12) {
            self.near_note = self.find_note();
        }
        if let (None, Some((n, _)), true) = (&prompt, self.near_note, slow) {
            let prompt = format!("[E] Write down: {}", LANDS[self.land].notes[n].name);
            if act {
                self.saved.notes[n] = true;
                self.near_note = None;
                self.say(format!("note:{n}"));
                self.say("sound:note");
                self.give_once(&format!("note:{}:{n}", self.land), &pack::NOTE, "");
                self.say("save");
                self.you.reach = 1.0;
            }
            return Some(prompt);
        }
        prompt
    }

    fn light(&mut self, k: usize, plan: &Plan) {
        self.saved.lit[k] = true;
        let n = self.lit();
        let hour = hour_for(n);
        if hour != self.hour_now() {
            self.turned = 0.0;
        }
        self.say(format!("lit:{k}:{n}"));
        self.say(format!("sound:beacon{n}"));
        self.give_once(&format!("lit:{}:{k}", self.land), &pack::BEACON[k], "");
        self.say("save");
        if n == plan.beacons.len() {
            self.freed = Some(self.clock);
            self.say("free");
            self.give_once(&format!("free:{}", self.land), &pack::FREED, "");
        }
    }

    fn hour_now(&self) -> TimeOfDay {
        if self.turned >= 1.0 {
            self.hour
        } else {
            self.hour_due()
        }
    }

    /// The hour it is to be: night again while the dark is back.
    fn hour_due(&self) -> TimeOfDay {
        if self.benighted {
            TimeOfDay::Night
        } else {
            hour_for(self.lit())
        }
    }

    /// The things of note `n` (see [`LANDS`]) as far as the land drawn now
    /// reaches, and how near each is looked at from.
    fn things_of(&self, n: usize) -> Vec<(Place, f64)> {
        let mut all = Vec::new();
        let Some(land) = self.world.land() else {
            return all;
        };
        let great = self.world.great_things();
        for kind in LANDS[self.land].notes[n].kinds {
            match *kind {
                Kind::Thing(k) => {
                    let within = match OBJECTS[k].group {
                        Group::Building => 13.0,
                        _ => 5.0,
                    };
                    for i in land.instances[k].chunks_exact(INSTANCE_STRIDE) {
                        let p = [land.ox + i[0] as f64, i[1] as f64, land.oz - i[2] as f64];
                        all.push((p, within));
                    }
                }
                Kind::Great(k) => {
                    for w in great.iter().filter(|w| w.model == k) {
                        all.push((w.at, f64::from(w.reach).min(60.0) + 9.0));
                    }
                }
            }
        }
        all
    }

    /// The nearest thing of each note: how far off the spot it is looked at
    /// from, and where it is.
    pub fn nearest_of(&self, n: usize) -> Option<(f64, [f64; 2])> {
        self.things_of(n)
            .into_iter()
            .map(|(p, within)| (far(self.you.at, p) - within, [p[0], p[2]]))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The nearest thing not yet written down, close enough to look at.
    fn find_note(&self) -> Option<(usize, f64)> {
        (0..LANDS[self.land].notes.len())
            .filter(|&n| !self.saved.notes[n])
            .filter_map(|n| Some((n, self.nearest_of(n)?.0)))
            .filter(|(_, away)| *away < 0.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The beacon to make for next: the nearest still out, the hearth first.
    fn goal(&self) -> Option<usize> {
        if self.carrying.is_some() {
            return Some(4);
        }
        if !self.saved.lit[0] {
            return Some(0);
        }
        if !self.saved.lit[1] {
            return Some(1);
        }
        let plan = self.plan.as_ref()?;
        let from = |k: usize| match TRIALS[k] {
            Trial::Courier => plan.ember,
            Trial::Sky if self.saved.rings.iter().any(|r| !r) => plan.beacons[1],
            _ => plan.beacons[k],
        };
        (2..6)
            .filter(|&k| !self.saved.lit[k])
            .min_by(|&a, &b| far(self.you.at, from(a)).total_cmp(&far(self.you.at, from(b))))
    }

    fn goal_words(&self, k: Option<usize>) -> (&'static str, String) {
        let plan = self.plan.as_ref();
        let Some(k) = k else {
            return (
                "The land is lit",
                "Every beacon burns. Wander, fill the notebook, or travel on.".into(),
            );
        };
        match TRIALS[k] {
            Trial::Hearth => (
                "Light the first beacon",
                "Follow the blue light, just up the road.".into(),
            ),
            Trial::Hill => (
                "Light the hilltop beacon",
                "Your horse will take you up. From the top, jump and jump again to open the glider.".into(),
            ),
            Trial::Far if plan.is_some_and(|p| p.afloat) => (
                "Light the beacon on the water",
                "Wade in where it is deep and a boat will carry you.".into(),
            ),
            Trial::Far => (
                "Light the beacon in the woods",
                "It stands among the trees, away from any road.".into(),
            ),
            Trial::Sky => {
                let left = self.saved.rings.iter().filter(|r| !**r).count();
                if left == 0 {
                    (
                        "Light the beacon beyond the rings",
                        "The rings are lit. The flame will take now.".into(),
                    )
                } else {
                    (
                        "Glide through the rings of light",
                        format!("Start from the hilltop beacon. {left} to go; a lit beacon's warm air lifts you."),
                    )
                }
            }
            Trial::Courier if self.carrying.is_some() => (
                "Carry the flame down the road",
                "Before it burns out! Your horse (F) is fastest.".into(),
            ),
            Trial::Courier => (
                "Fetch the travelling flame",
                "Take it from the brazier by the road.".into(),
            ),
            Trial::Wisps => {
                let left = self.saved.wisps.iter().filter(|r| !**r).count();
                if left == 0 {
                    (
                        "Light the wisps' beacon",
                        "They are all with you. Bring them home.".into(),
                    )
                } else {
                    (
                        "Gather the wandering wisps",
                        format!("{left} still drift round their beacon."),
                    )
                }
            }
        }
    }

    // --- what is earned, and the lantern's light ----------------------------

    /// Tell the page what came of a reward, and `why`.
    fn given(&mut self, given: &Given, why: &str) {
        let g = serde_json::json!({ "why": why, "given": given });
        self.say(format!("given:{g}"));
        self.say("save");
    }

    fn give(&mut self, r: &Reward, why: &str) {
        let g = self.pack.give(r, self.land);
        self.given(&g, why);
    }

    fn give_once(&mut self, key: &str, r: &Reward, why: &str) -> bool {
        let g = self.pack.give_once(key, r, self.land);
        if let Some(g) = &g {
            self.given(g, why);
        }
        g.is_some()
    }

    /// The lantern fills by a lit beacon; when it goes out, a flask of oil
    /// fills it, or they wake by the last fire they lit.
    fn keep_light(&mut self, dt: f64) {
        let holds = self.stats.get(Stat::Light);
        let p = self.you.at;
        let Some(plan) = self.plan.clone() else {
            return;
        };
        let lit = plan.beacons.iter().zip(self.saved.lit);
        let fire = lit
            .filter(|(_, on)| *on)
            .map(|(b, _)| *b)
            .min_by(|a, b| far(p, *a).total_cmp(&far(p, *b)));
        if fire.is_some_and(|b| far(p, b) < BY_FIRE) {
            self.pack.light += FILLS * dt;
        }
        if self.pack.light < 0.5 * holds {
            self.pack.light += self.stats.get(Stat::Kindle) * dt;
        }
        self.pack.light = self.pack.light.min(holds);
        if self.pack.light > 0.0 {
            return;
        }
        self.pack.light = holds;
        if self.pack.take("oil", 1) {
            self.say("sound:light");
            self.say("oil");
            return;
        }
        let to = fire.unwrap_or(plan.start);
        let lost = self.pack.snuffed();
        self.carrying = None;
        self.put(to[0] + 3.4, to[2] + 1.0);
        self.say(format!("snuffed:{lost}"));
        self.say("sound:out");
        self.say("save");
    }

    /// Step into the light of one beacon and out by another that burns.
    fn go_by_fire(&mut self, k: usize) -> Result<serde_json::Value, String> {
        let plan = self.plan.clone().ok_or("Not yet")?;
        if !self.saved.lit.get(k).is_some_and(|l| *l) {
            return Err("That one is not lit".into());
        }
        if self.carrying.is_some() || self.shown_time.is_some() || self.pressing.is_some() {
            return Err("Finish what you are at first".into());
        }
        if self.benighted {
            return Err("No beacon burns while the dark is back".into());
        }
        let b = plan.beacons[k];
        if k == 2 && plan.afloat {
            self.put(b[0] + 14.0, b[2]);
            self.you.heading = PI / 2.0;
            self.view[0] = PI / 2.0;
        } else {
            // On the side the road is.
            let r = self.find_road(b[0], b[2]);
            let q = self.route.at(r.d);
            let a = (q.x - b[0]).atan2(q.z - b[2]);
            self.put(b[0] + 9.0 * a.sin(), b[2] + 9.0 * a.cos());
            self.you.heading = a;
            self.view[0] = a;
        }
        self.say("sound:light");
        self.say("save");
        Ok(serde_json::Value::Null)
    }

    // --- the other parts of the game ----------------------------------------

    /// Run `f` on every part, with the rest of the game in their hands.
    fn with_parts(&mut self, dt: f64, act: [bool; 2], mut f: impl FnMut(&mut dyn Part, &mut Here)) {
        let mut parts = std::mem::take(&mut self.parts);
        for p in &mut parts {
            f(p.as_mut(), &mut Here::new(self, dt, act));
        }
        self.parts = parts;
        self.stats = self.pack.stats();
    }

    fn run_parts(&mut self, wish: &Wish, was: &Wish, prompt: Option<String>, dt: f64) {
        self.offered = prompt;
        self.tool = None;
        (self.held, self.slowed, self.shown_time) = (false, 1.0, None);
        self.seated = false;
        (self.kept_dark, self.thrown, self.far_view) = ([0; 6], None, false);
        (self.pressing, self.using) = (None, wish.tool);
        self.watched = None;
        self.hurried = false;
        // (What the beacons take up is not also for a part.)
        let act = [
            wish.act && !was.act && self.offered.is_none(),
            wish.tool && !was.tool,
        ];
        if !self.arrived {
            self.arrived = true;
            self.scent = None;
            self.lamplight.clear();
            self.with_parts(0.0, [false; 2], |p, here| p.arrive(here));
        }
        self.with_parts(dt, act, |p, here| p.step(here));
        self.pass_on(0);
        let n = self.events.len();
        self.keep_light(dt);
        self.pass_on(n);
    }

    /// Let every part hear what has happened from event `from` on, and what
    /// that makes happen.
    fn pass_on(&mut self, from: usize) {
        let mut k = from;
        while k < self.events.len().min(from + 200) {
            let e = self.events[k].clone();
            k += 1;
            if !e.starts_with("sound:") && e != "save" {
                self.with_parts(0.0, [false; 2], |p, here| p.heard(here, &e));
            }
        }
    }

    /// Something asked for on the page: `part` is one of the parts, or
    /// "pack" for what the pack itself does. What came of it, as JSON.
    pub fn does(&mut self, part: &str, what: &str) -> String {
        let what: serde_json::Value = serde_json::from_str(what).unwrap_or_default();
        let from = self.events.len();
        let mut said = Err(format!("No part called {part}"));
        if part == "fire" {
            said = self.go_by_fire(what.as_u64().unwrap_or(9) as usize);
        } else if part == "pack" {
            said = self.with_pack(&what);
        } else {
            self.with_parts(0.0, [false; 2], |p, here| {
                if p.id() == part {
                    said = p.does(here, &what);
                }
            });
        }
        self.pass_on(from);
        self.stats = self.pack.stats();
        let events = self.events.split_off(from);
        let (said, no) = match said {
            Ok(v) => (v, None),
            Err(why) => (serde_json::Value::Null, Some(why)),
        };
        serde_json::json!({ "said": said, "no": no, "events": events }).to_string()
    }

    /// Buying, selling, improving and using, the same wherever it is asked.
    fn with_pack(&mut self, what: &serde_json::Value) -> Result<serde_json::Value, String> {
        let text = |k: &str| what[k].as_str();
        let n = what["n"].as_u64().unwrap_or(1).min(999) as u32;
        let (said, did) = if let Some(id) = text("improve") {
            let step = self.pack.improve(id)?;
            (step, format!("improved:{id}:{step}"))
        } else if let Some(id) = text("buy") {
            self.pack.buy(id, n)?;
            (n, format!("bought:{id}:{n}"))
        } else if let Some(id) = text("sell") {
            (self.pack.sell(id, n)?, format!("sold:{id}:{n}"))
        } else if text("use") == Some("oil") {
            if !self.pack.take("oil", 1) {
                return Err("You have no oil".into());
            }
            self.pack.light = self.stats.get(Stat::Light);
            (1, "sound:light".into())
        } else {
            return Err("Nothing to do".into());
        };
        self.say(did);
        self.say("save");
        Ok(said.into())
    }

    /// The pack as it is saved, each part's memory with it.
    pub fn packed(&mut self) -> String {
        for p in &self.parts {
            self.pack.parts.insert(p.id().into(), p.save());
        }
        serde_json::to_string(&self.pack).unwrap_or_default()
    }

    // --- a frame -----------------------------------------------------------

    pub fn frame(&mut self, painter: &Painter, size: [f32; 2], wish: Wish, dt: f64) -> String {
        let dt = dt.clamp(0.0, 0.1);
        self.frames += 1;
        self.clock += dt;
        let there = self.world.land().is_some();
        if let Some(land) = self.world.land() {
            let great = self.world.great_things();
            self.solids.take(&land, &great);
        }
        let from = self.you.at;
        let mut prompt = None;
        self.dress.fit.time = (self.clock % 3600.0) as f32;
        if there && self.posed.is_none() && self.showing.is_none() {
            // In short steps, so a slow frame falls through nothing.
            let n = (dt / 0.017).ceil().max(1.0) as usize;
            let was = self.was;
            // (Held still, they may yet look about and answer.)
            let still = Wish {
                look: wish.look,
                act: wish.act,
                tool: wish.tool,
                ..Wish::default()
            };
            let held = self.held;
            let go = if held { still } else { wish };
            for _ in 0..n {
                self.step(&go, dt / n as f64);
                self.was = Wish {
                    look: [0.0; 2],
                    ..wish
                };
                // (Presses count once; the rest see them held.)
            }
            self.was.act = false;
            // (Nor do beacons take what is pressed to answer someone.)
            let act = wish.act && !held;
            prompt = self.play(&Wish { act, ..wish }, dt);
            prompt = prompt.filter(|_| !held);
            if let Some([x, z]) = self.back_to {
                if self.world.land_ready() && self.ground(x, z).is_some() {
                    self.put(x, z);
                    self.back_to = None;
                }
            }
            if self.plan.is_some() {
                self.run_parts(&wish, &was, prompt, dt);
                prompt = self.offered.take().filter(|o| !o.is_empty());
                // (Not while they are held by someone or something.)
                if !self.held {
                    prompt = self.jot(wish.act && !was.act && !held, prompt);
                }
            }
            if prompt.is_none() && !self.held && self.beside() {
                prompt = Some("[F] Ride".into());
            }
            self.was = wish;
        }
        let mut camera = self.look(&wish, dt);
        if let Some([eye, target]) = self.watched {
            camera = Camera { eye, target };
            let d: [f64; 3] = std::array::from_fn(|k| target[k] - eye[k]);
            self.view = [d[0].atan2(d[2]), (d[1] / d[0].hypot(d[2])).atan()];
            self.parting = 1.0;
            self.let_be = 0.0;
        } else if self.parting > 0.0 {
            let k = self.parting * self.parting * (3.0 - 2.0 * self.parting);
            camera.eye = std::array::from_fn(|i| camera.eye[i] + (self.eye[i] - camera.eye[i]) * k);
            self.parting -= dt / 0.7;
        }
        if let Some([x, z, yaw, pitch, up]) = self.posed {
            let g = self.ground(x, z).unwrap_or(self.you.at[1]);
            self.you.at = [x, g, z];
            self.road = self.find_road(x, z);
            self.view = [yaw, pitch];
            camera.eye = [x, g.max(self.water().unwrap_or(-1e9)) + up, z];
        }
        if self.watched.is_some() || self.parting <= 0.0 {
            self.eye = camera.eye;
        }
        // (Never the back of their own head.)
        let seen =
            self.posed.is_none() && (self.watched.is_none() || far(self.eye, self.you.at) > 1.1);
        let mut view = self.view;
        let (near, walker, mut horses, light) = if let Some(show) = self.showing {
            (camera, view) = self.show(&show);
            // (Set back as they were once drawn.)
            let y = &mut self.you;
            let was = (y.way, y.heading, y.speed, y.v, y.turning);
            let sway = 0.5 * (self.clock * 0.55).sin();
            y.way = show.way;
            y.heading = wrap(show.yaw + PI + 0.35 + sway);
            (y.speed, y.v, y.turning) = (0.0, [0.0; 3], 0.0);
            let steed = (show.way == Way::Horse).then(|| self.steed.clone());
            if steed.is_some() {
                self.steed = Steed {
                    at: self.you.at,
                    heading: self.you.heading,
                    grounded: true,
                    ..Steed::default()
                };
            }
            self.pose(dt);
            let mut figures = self.figures(from, dt);
            if let Some(steed) = steed {
                self.steed = steed;
            }
            let y = &mut self.you;
            (y.way, y.heading, y.speed, y.v, y.turning) = was;
            // (Their lantern is beside, behind or above: lit from this side.)
            let (e, t) = (camera.eye, camera.target);
            let mid = |k: usize| 0.55 * e[k] + 0.45 * t[k];
            figures.3 = [mid(0), mid(1) + 0.9, mid(2)];
            figures
        } else {
            self.pose(dt);
            self.figures(from, dt)
        };
        self.lantern = light;
        let (loose, people, stood, shades, others) = self.set_out(dt);
        horses.extend(others);
        self.pass_by(dt);

        // The weather comes and goes; not in the middle of a trial, or while
        // a flame is carried.
        let hour = self.hour_now();
        let fair = self.pressing.is_some() || self.carrying.is_some() || self.held;
        let mut told = Vec::new();
        self.skies
            .step(self.land, hour, fair, dt, &mut |e| told.push(e));
        self.events.extend(told);

        // The sky turns from one hour to the next.
        let now = self.hour_due();
        if self.turned < 1.0 {
            self.turned += dt / TURNING;
            if self.turned >= 1.0 {
                self.hour = now;
            }
        }
        let clear = |time| Sky {
            time,
            weather: Weather::Clear,
        };
        let t = self.turned.clamp(0.0, 1.0);
        let base = self.plan.as_ref().map_or(self.you.at, |p| p.start);
        let fire = self.nearest_fire();
        let y = &self.you;
        let fovy = (52.0
            + match y.way {
                Way::Foot => 0.5 * y.speed,
                Way::Horse => 0.7 * y.speed,
                Way::Glide => 0.55 * y.speed,
                Way::Boat => 0.4 * y.speed,
            })
        .clamp(50.0, 68.0) as f32;
        // (Upright screens would see little to either side.)
        let tall = (size[1] / size[0]).max(1.0).powf(0.6);
        let roam = Roam {
            d: self.road.d,
            at: y.at,
            eye: camera.eye,
            yaw: view[0],
            pitch: view[1],
            fovy: (fovy * tall).min(92.0).to_radians(),
            velocity: [y.v[0] as f32, y.v[1] as f32, -y.v[2] as f32],
            walker: walker.filter(|_| seen),
            mounted: self.riding() && seen,
            horses,
            dress: self.dress,
            people,
            shades,
            shine: self.shine(),
            flame: wares::FLAMES[self.dress.fit.flame].falls,
            near: if seen { near } else { Vec::new() },
            base: (base[0], base[2]),
            loose: loose.v,
            glows: loose.glows,
            stood,
            lantern: light,
            fire,
            blaze: self.blaze(fire),
            sky_to: clear(now),
            weather: (self.skies.weather, {
                let k = self.skies.much as f32;
                k * k * (3.0 - 2.0 * k)
            }),
            flash: self.skies.flash as f32,
            turned: (t * t * (3.0 - 2.0 * t)) as f32,
        };
        let scene = Scene {
            route: &self.route,
            riders: Vec::new(),
            sky: clear(self.hour),
            camera,
            dt,
            roam,
        };
        let rect = Rect::from_min_size(
            Pos2::new(0.0, 0.0),
            Vec2 {
                x: size[0],
                y: size[1],
            },
        );
        self.world.draw(painter, rect, &scene, self.detail, &[]);
        self.tell(prompt, camera, fovy * tall, size)
    }

    /// The view of someone trying things on, and which way it looks.
    fn show(&self, show: &Show) -> (Camera, [f64; 2]) {
        let (back, up) = match show.way {
            Way::Foot => (3.7, 1.0),
            Way::Horse => (5.2, 1.15),
            Way::Glide => (6.4, 1.75),
            Way::Boat => (7.0, 1.4),
        };
        let pitch: f64 = -0.07;
        let (s, c) = show.yaw.sin_cos();
        let p = self.you.at;
        let target = [
            p[0] + c * show.left * back,
            p[1] + up - show.above * back,
            p[2] - s * show.left * back,
        ];
        let mut eye = [
            target[0] - s * pitch.cos() * back,
            target[1] - pitch.sin() * back,
            target[2] - c * pitch.cos() * back,
        ];
        let least = self.ground(eye[0], eye[2]).unwrap_or(p[1]) + 0.35;
        eye[1] = eye[1].max(least);
        (Camera { eye, target }, [show.yaw, pitch])
    }

    fn pose(&mut self, dt: f64) {
        self.carry(dt);
        let y = &mut self.you;
        let on = |b: bool| if b { 1.0 } else { 0.0 };
        let gliding = y.way == Way::Glide;
        y.air = ease32(
            y.air,
            on(!y.grounded && y.way == Way::Foot && y.aloft > 0.06),
            12.0,
            dt,
        );
        y.glide = ease32(y.glide, on(gliding), 9.0, dt);
        let sits = y.way == Way::Boat || self.seated;
        y.sit = ease32(y.sit, on(sits), 9.0, dt);
        self.ashore = y.way != Way::Boat && (self.seated || self.ashore && y.sit > 0.02);
        if y.climb.is_some() && y.way == Way::Horse {
            y.ride = 1.0;
        }
        y.ride = ease32(y.ride, on(y.way == Way::Horse), 9.0, dt);
        // (Quickly at first, so the end of it is no drift.)
        y.hop = y.hop.map(|h| {
            if h.abs() < 0.01 {
                0.0
            } else {
                ease(h, 0.0, 9.0, dt)
            }
        });
        y.crouch = ease32(y.crouch, 0.0, 7.0, dt);
        y.reach = ease32(y.reach, 0.0, 2.2, dt);
        if !gliding {
            y.dive = ease32(y.dive, 0.0, 5.0, dt);
        }
        let lean = match y.way {
            Way::Foot => (y.turning * y.speed * 0.012).clamp(-0.16, 0.16),
            Way::Glide => y.turning * 0.62,
            Way::Horse => ((y.speed * y.turning / 9.81).atan() * 0.6).clamp(-0.34, 0.34),
            Way::Boat => (y.turning * y.speed * 0.012).clamp(-0.12, 0.12),
        };
        y.lean = ease32(y.lean, lean as f32, 7.0, dt);
    }

    /// The figure and what goes with them, about their feet.
    #[allow(clippy::type_complexity)]
    fn figures(
        &mut self,
        from: [f64; 3],
        dt: f64,
    ) -> (Vec<f32>, Option<roam::Joints>, Vec<roam::Horse>, [f64; 3]) {
        let y = &self.you;
        let heading = wrap(y.heading) as f32;
        let time = (self.clock % 3600.0) as f32;
        let full = (self.pack.light / self.stats.get(Stat::Light)).clamp(0.0, 1.0) as f32;
        let bright = 0.25 + 0.75 * full + 1.4 * self.carrying.map_or(0.0, |_| 1.0);
        let dress = self.dress;
        let by = [
            (y.at[0] - from[0]) as f32,
            (y.at[1] - from[1]) as f32,
            -(y.at[2] - from[2]) as f32,
        ];
        let blow = 1.0 + 0.3 * self.skies.blows() as f32;
        let wind = [0.7 * blow, 0.15 * blow, 0.4 * blow];
        let mut m = Mesh {
            mat: MAT_MATT,
            ..Default::default()
        };
        let place = |light: V3| {
            [
                y.at[0] + f64::from(light[0]),
                y.at[1] + f64::from(light[1]),
                y.at[2] - f64::from(light[2]),
            ]
        };
        // The horse, wherever it is.
        let mounted = y.way == Way::Horse;
        let climb = y.climb.filter(|_| mounted && self.showing.is_none());
        let (near, up, slip) = climb.map_or((0.0, 1.0, [0.0; 3]), |c| c.drawn());
        // (In the saddle, the reins in hand and the lantern on its pole.)
        let seated = mounted && up > 0.88;
        let (frame, stance, seat) = self.stance(time);
        let tack = roam::colour(self.look.tack);
        let mut horses = Vec::new();
        let mut touch = (0.0, [0.0; 3], None);
        // (Not in the way of someone trying things on.)
        let shown = self.posed.is_none()
            && (self.showing.is_none() || mounted)
            && far(y.at, self.steed.at) < 260.0;
        if shown {
            horses.push(roam::Horse {
                at: self.steed.at,
                bones: stance.set(&body::matrix(&frame)),
                slots: self.look.slots(),
            });
            if !mounted {
                // (About their own feet, as everything here is.)
                let mut there = frame;
                there.pos = [
                    (self.steed.at[0] - y.at[0]) as f32,
                    (self.steed.at[1] - y.at[1]) as f32,
                    -(self.steed.at[2] - y.at[2]) as f32,
                ];
                touch = self.hand_out(&there, &stance);
                body::reins(&mut m, &there, &stance, None, tack);
                body::collar(&mut m, &there, &stance, &dress);
            }
        }
        let seat = if mounted { seat } else { y.seat };
        let moves = Moves {
            doing: Default::default(),
            much: 0.0,
            heading,
            speed: if y.way == Way::Foot {
                y.speed as f32
            } else {
                0.0
            },
            stride: y.stride.rem_euclid(1.0) as f32,
            air: y.air,
            glide: y.glide,
            sit: y.sit,
            crouch: y.crouch,
            lean: y.lean,
            dive: y.dive,
            reach: y.reach,
            ride: y.ride,
            seat,
            near,
            climb: up,
            touch: touch.0,
            touches: touch.1,
            open: y.fuss.is_some_and(|f| f.feeds()),
            hop: [
                y.hop[0] as f32 + slip[0],
                y.hop[1] as f32 + 0.5 * (y.ride * (1.0 - y.ride)) + slip[1],
                -y.hop[2] as f32 + slip[2],
            ],
            time,
        };
        let j = body::joints(&moves);
        if let Some(col) = touch.2 {
            body::morsel(&mut m, &j, col);
        }
        if y.sit > 0.02 && !self.ashore {
            let mut f = body::frame(heading, y.lean + 0.03 * (time * 1.1).sin());
            f.pos = [0.0, -0.05, 0.0];
            self.boat.fit(&dress);
            self.boat.paint(&mut m, &f);
        }
        if y.glide > 0.04 {
            body::glider(&mut m, &moves, &dress);
        }
        let swing = scale([y.v[0] as f32, 0.0, -y.v[2] as f32], -0.035);
        let hook = body::lantern_hook(&j, &moves);
        let light = if seated {
            // On its pole, it swings with the horse's going.
            let sway = 0.10
                * (TAU * self.steed.stride).sin() as f32
                * (y.speed as f32 / 9.0).clamp(0.0, 1.0);
            let back = scale(frame.fwd, sway - 0.012 * y.speed as f32);
            body::lantern(&mut m, body::crook(&frame, &stance), back, bright, &dress)
        } else if y.sit > 0.5 && !self.ashore {
            body::frame(heading, y.lean).at(2.33, 1.3, 0.0)
        } else {
            body::lantern(&mut m, hook, swing, bright, &dress)
        };
        self.cape.step(&j, by, wind, time, dt as f32);
        self.cape.paint(&mut m, &dress);
        body::tunic(&mut m, &j, &dress);
        body::hat(&mut m, &j, &dress);
        if mounted {
            body::reins(&mut m, &frame, &stance, seated.then_some(j.grip), tack);
            body::collar(&mut m, &frame, &stance, &dress);
        }
        let light = place(light);
        self.you.seat = seat;
        (m.v, Some(j), horses, light)
    }

    /// Beacons, rings and wisps, about where you arrived.
    #[allow(clippy::type_complexity)]
    fn set_out(
        &mut self,
        dt: f64,
    ) -> (
        Mesh,
        Vec<roam::Someone>,
        Vec<roam::Stood>,
        Vec<crate::parts::Shade>,
        Vec<roam::Horse>,
    ) {
        let Some(plan) = self.plan.clone() else {
            return Default::default();
        };
        let mut m = Mesh::default();
        let t = (self.clock % 3600.0) as f32;
        let p = self.you.at;
        let water = self.water();
        let rel = |q: Place, y: f64| -> V3 {
            [
                (q[0] - plan.start[0]) as f32,
                y as f32,
                -(q[2] - plan.start[2]) as f32,
            ]
        };
        let mut stones = Vec::new();
        let mut stone = |at: Place, afloat: bool| {
            let model = props::BEACONS.with(|b| b[usize::from(afloat)].clone());
            stones.push(roam::Stood {
                model,
                at,
                turn: 0.0,
                size: 1.0,
            });
        };
        if self.steed.splashes && water.is_some_and(|w| self.steed.at[1] < w) {
            let k = &self.steed;
            let (s, c) = k.heading.sin_cos();
            let at = |back: f64, out: f64, up: f64| {
                let q = [
                    k.at[0] - s * back + c * out,
                    0.0,
                    k.at[2] - c * back - s * out,
                ];
                rel(q, water.unwrap_or(0.0) + 0.03 + up)
            };
            wares::spray(&mut m, at, k.speed, self.clock);
        }
        let goal = self.goal();
        for (k, b) in plan.beacons.iter().enumerate() {
            // (While the dark is back, none of them burns.)
            let lit = self.saved.lit[k];
            let on = if lit && !self.benighted { 1.0 } else { 0.0 };
            self.burning[k] = ease32(self.burning[k], on, 1.1, dt);
            let away = far(p, *b);
            let afloat = k == 2 && plan.afloat;
            let foot = if afloat {
                water.unwrap_or(b[1]) + 0.06 * (self.clock * 1.1).sin()
            } else {
                self.stands_on(*b)
            };
            if away < 1500.0 {
                stone([b[0], foot, b[2]], afloat);
                props::bowl(&mut m, rel(*b, foot), self.burning[k], t);
            }
            if !lit && away > 25.0 {
                let strength = if goal == Some(k) { 1.0 } else { 0.35 };
                props::shaft(&mut m, rel(*b, foot), t, strength);
            }
        }
        if !self.saved.lit[4] {
            let h = self.stands_on(plan.ember);
            stone([plan.ember[0], h, plan.ember[2]], false);
            let k = if self.carrying.is_some() { 0.3 } else { 0.6 };
            props::bowl(&mut m, rel(plan.ember, h), k, t);
        }
        if !self.saved.lit[3] {
            for (k, r) in plan.rings.iter().enumerate() {
                let next = plan.rings.get(k + 1).unwrap_or(&plan.beacons[3]);
                let before = if k > 0 {
                    plan.rings[k - 1]
                } else {
                    plan.beacons[1]
                };
                let (dx, dz) = (next[0] - before[0], next[2] - before[2]);
                let climb = ((next[1] - before[1]) / dx.hypot(dz)).atan();
                if far(p, *r) < 900.0 {
                    let at = rel(*r, r[1]);
                    let done = self.saved.rings[k];
                    props::ring(&mut m, at, dx.atan2(dz) as f32, climb as f32, done, t);
                }
            }
        }
        if !self.saved.lit[5] {
            for (k, w) in plan.wisps.iter().enumerate() {
                let at = if self.saved.wisps[k] {
                    // (Not between them and whoever is speaking.)
                    if self.watched.is_some() {
                        continue;
                    }
                    // Those gathered follow you, in a string.
                    let a = self.clock * 1.4 + k as f64 * TAU / plan.wisps.len() as f64;
                    let r = 1.5 + 0.25 * (self.clock * 2.0 + k as f64).sin();
                    rel(
                        [p[0] + r * a.sin(), 0.0, p[2] + r * a.cos()],
                        p[1] + 1.3 + 0.4 * (a * 2.0).sin(),
                    )
                } else if far(p, *w) < 400.0 {
                    let h = self.ground(w[0], w[2]).unwrap_or(w[1]);
                    props::wisp_at(rel(*w, h + 1.25), k as f32 * 1.7, t)
                } else {
                    continue;
                };
                props::wisp(&mut m, at, k as f32 * 1.7, t, props::WISP);
            }
        }
        // Lanterns let go over a land that is lit again.
        if let Some(since) = self.freed {
            let age = self.clock - since;
            if age < 90.0 {
                for k in 0..90 {
                    let kf = k as f64;
                    let up = age - 0.14 * kf;
                    if up < 0.0 {
                        continue;
                    }
                    let a = kf * 2.399_963;
                    let r = 9.0 + 5.5 * kf.sqrt() + 0.35 * up;
                    let q = [p[0] + r * a.sin() + 0.4 * up, 0.0, p[2] + r * a.cos()];
                    let base = plan.beacons.iter().fold(p[1], |h, b| h.max(b[1]));
                    let h = base.min(p[1] + 4.0) - 2.0 + 1.7 * up + 0.4 * (up + kf).sin();
                    let at = rel(q, h);
                    props::sky_lantern(&mut m, at, kf as f32, scale(props::EMBER, 0.8));
                    sparks::halo(&mut m, at, 2.0, scale(props::EMBER, 0.3), 0.004);
                }
            }
        }
        let mut set = Set::new(m, plan.start, p, self.clock);
        self.with_parts(0.0, [false; 2], |part, here| part.draw(here, &mut set));
        let mut horses = self.set_travellers(&mut set);
        horses.append(&mut set.horses);
        let (mut mesh, people, mut stood, shades) = set.done();
        self.set_alight(&mut mesh, &plan, &|p| rel(p, p[1]));
        stood.extend(stones);
        (mesh, people, stood, shades, horses)
    }

    /// How much of its reach the lantern has: little when it is nearly out.
    fn shine(&self) -> f32 {
        let full = (self.pack.light / self.stats.get(Stat::Light)).clamp(0.0, 1.0);
        (self.stats.get(Stat::Shine) * (0.35 + 0.65 * full.sqrt())) as f32
    }

    /// The ground a beacon's steps stand on: the lowest under them.
    fn stands_on(&self, b: Place) -> f64 {
        self.ground(b[0], b[2]).unwrap_or(b[1])
    }

    fn nearest_fire(&self) -> [f64; 3] {
        if let Some(at) = self.thrown {
            return at;
        }
        let mut best = (f64::MAX, [0.0, -1.0e6, 0.0]);
        if let Some(plan) = &self.plan {
            let burning = plan
                .beacons
                .iter()
                .zip(self.burning)
                .filter(|(_, b)| *b > 0.02)
                .map(|(b, _)| *b)
                .chain((!self.saved.lit[4]).then_some(plan.ember));
            for b in burning {
                let d = far(self.you.at, b);
                if d < best.0 {
                    best = (d, [b[0], self.stands_on(b) + 4.6, b[2]]);
                }
            }
        }
        best.1
    }

    // --- what the page shows -----------------------------------------------

    fn tell(&mut self, prompt: Option<String>, cam: Camera, fovy: f32, size: [f32; 2]) -> String {
        // What a part has the player on comes before the beacons.
        let mut on: Option<Goal> = None;
        let mut signs = Vec::new();
        let mut says = serde_json::Map::new();
        if self.plan.is_some() {
            self.with_parts(0.0, [false; 2], |p, here| {
                let first = here.pressing() == Some(p.id());
                if on.is_none() || first {
                    on = p.goal(here).or(on.take());
                }
                signs.extend(p.signs(here));
                let v = p.tell(here);
                if !v.is_null() {
                    says.insert(p.id().into(), v);
                }
            });
        }
        let tool = self.tool.take();
        let y = &self.you;
        let (sy, cy) = self.view[0].sin_cos();
        let (sp, cp) = self.view[1].sin_cos();
        let f = 1.0 / (f64::from(fovy).to_radians() / 2.0).tan();
        let aspect = f64::from(size[0] / size[1]);
        let goal = if on.is_some() { None } else { self.goal() };
        let mut marks = Vec::new();
        let mut mark = |kind: &'static str, at: Place, goal: bool, name: Option<String>| {
            let r = [at[0] - cam.eye[0], at[1] - cam.eye[1], at[2] - cam.eye[2]];
            let ahead = r[0] * sy + r[2] * cy;
            let z = ahead * cp + r[1] * sp;
            let x = r[0] * cy - r[2] * sy;
            let up = r[1] * cp - ahead * sp;
            marks.push(Mark {
                kind,
                x: (0.5 + 0.5 * f * x / z.max(0.1) / aspect) as f32,
                y: (0.5 - 0.5 * f * up / z.max(0.1)) as f32,
                ahead: z > 1.0,
                bearing: wrap((at[0] - y.at[0]).atan2(at[2] - y.at[2]) - self.view[0]),
                away: far(y.at, at),
                at: [at[0], at[2]],
                goal,
                name,
            });
        };
        if let Some(plan) = &self.plan {
            for (k, b) in plan.beacons.iter().enumerate() {
                let top = [b[0], b[1] + 5.2, b[2]];
                if self.saved.lit[k] {
                    mark("lit", top, false, None);
                    continue;
                }
                let kind = match TRIALS[k] {
                    Trial::Hearth => "hearth",
                    Trial::Hill => "hill",
                    Trial::Far if plan.afloat => "water",
                    Trial::Far => "woods",
                    Trial::Sky => "sky",
                    Trial::Courier => "courier",
                    Trial::Wisps => "wisps",
                };
                // What still has to be done first is where to go.
                let mut first = None;
                if TRIALS[k] == Trial::Courier && self.carrying.is_none() {
                    first = Some(plan.ember);
                }
                if TRIALS[k] == Trial::Sky {
                    // (In the air, the one coming; or else the first.)
                    let dark = |r: &usize| !self.saved.rings[*r];
                    let next = (y.way == Way::Glide).then(|| self.ring_ahead()).flatten();
                    first = (next.filter(dark))
                        .or_else(|| (0..plan.rings.len()).find(dark))
                        .map(|r| {
                            let q = plan.rings[r];
                            [q[0], q[1] - 5.2, q[2]]
                        });
                }
                if TRIALS[k] == Trial::Wisps {
                    first = (0..plan.wisps.len())
                        .filter(|&w| !self.saved.wisps[w])
                        .map(|w| plan.wisps[w])
                        .min_by(|a, b| far(y.at, *a).total_cmp(&far(y.at, *b)))
                        .map(|w| [w[0], w[1] - 3.0, w[2]]);
                }
                let at = first.map_or(top, |q| [q[0], q[1] + 5.2, q[2]]);
                mark(kind, at, goal == Some(k), None);
            }
        }
        for s in signs {
            mark(s.kind, s.at, false, s.name);
        }
        if let Some([x, z]) = self.saved.pin {
            let g = self.ground(x, z).unwrap_or(y.at[1]);
            mark("pin", [x, g + 2.5, z], false, Some("Your mark".into()));
        }
        if let Some((g, (kind, at))) = on.as_ref().and_then(|g| Some((g, g.at?))) {
            mark(kind, at, true, Some(g.title.clone()));
        }
        let floor = self.floor(y.at).max(self.water().unwrap_or(-1e9));
        let (title, hint) = match on {
            Some(g) => (g.title, g.hint),
            None => {
                let (title, hint) = self.goal_words(goal);
                (title.to_string(), hint)
            }
        };
        let told = Told {
            // (The title and the pages look on from elsewhere: nobody is put
            // down behind them.)
            ready: self.world.land_ready()
                && self.plan.is_some()
                && (self.back_to.is_none() || self.posed.is_some() || self.showing.is_some()),
            error: self.world.error(),
            way: match y.way {
                Way::Foot => "foot",
                Way::Glide => "glide",
                Way::Horse => "horse",
                Way::Boat => "boat",
            },
            speed: y.speed.abs(),
            height: (y.at[1] - floor).max(0.0),
            gusts: y.gusts,
            at: [y.at[0], y.at[2]],
            up: y.at[1],
            facing: y.heading,
            view: self.view[0],
            prompt,
            goal: title,
            hint,
            timer: self.carrying.or(self.shown_time),
            marks,
            lit: self.saved.lit,
            notes: self.saved.notes,
            hour: match self.hour_now() {
                TimeOfDay::Day => 0,
                TimeOfDay::Evening => 1,
                TimeOfDay::Night => 2,
            },
            events: std::mem::take(&mut self.events),
            glims: self.pack.glims,
            renown: self.pack.renown,
            rank: self.pack.rank(),
            light: self.pack.light,
            holds: self.stats.get(Stat::Light),
            holds_gusts: self.stats.get(Stat::Gusts),
            wind: self.riding().then_some((self.steed.wind, self.steed.blown)),
            tool,
            parts: &says,
        };
        serde_json::to_string(&told).unwrap_or_default()
    }

    /// What there is to hear, as `sound::Ears::hear` has it, then how high
    /// and fast they fly and whether at a gallop, for the music; then rain
    /// and wind.
    pub fn heard(&self) -> [f32; 11] {
        let y = &self.you;
        // To the right of the view (1) or the left (-1).
        let side = |a: f64| wrap(a - self.view[0]).sin();
        let (mut wet, mut wet_side) = (0.0, 0.0);
        if let Some(w) = self.water() {
            let up = ((y.at[1] - w) / 40.0).clamp(0.0, 1.0);
            for k in 0..8 {
                let a = f64::from(k) * TAU / 8.0;
                let ahead = |r: &f64| {
                    let g = self.ground(y.at[0] + r * a.sin(), y.at[2] + r * a.cos());
                    g.is_some_and(|g| g < w)
                };
                if [18.0, 45.0].iter().any(ahead) {
                    wet += (1.0 - up) / 8.0;
                    wet_side += side(a) / 3.0;
                }
            }
        }
        let sea = self.world.land().is_some_and(|l| l.sea);
        let high = y.at[1] - self.floor(y.at);
        let plan = self.plan.as_deref();
        let near = |d: f64, all: f64, none: f64| ((none - d) / (none - all)).clamp(0.0, 1.0);
        let village = plan.map_or(0.0, |p| {
            let far_off = p.villages.iter().map(|v| far(y.at, v.at));
            near(
                far_off.fold(f64::MAX, f64::min) + 0.5 * high.max(0.0),
                40.0,
                120.0,
            )
        });
        let fire = self.nearest_fire();
        let d = far(y.at, fire).hypot(fire[1] - y.at[1]);
        let fire_side = side((fire[0] - y.at[0]).atan2(fire[2] - y.at[2])) * (d / 6.0).min(1.0);
        let speed = y.v[0].hypot(y.v[2]).max(y.speed.abs());
        let soar = if y.way == Way::Glide {
            (0.35 + high / 60.0 + speed / 60.0).min(1.0)
        } else {
            0.0
        };
        let gallop = if self.riding() {
            near(speed, 11.0, 7.0)
        } else {
            0.0
        };
        [
            speed as f32,
            match self.hour_now() {
                TimeOfDay::Day => 0.0,
                TimeOfDay::Evening => 1.0,
                TimeOfDay::Night => 2.0,
            },
            wet as f32 * if sea { 1.0 } else { -1.0 },
            wet_side.clamp(-1.0, 1.0) as f32,
            village as f32,
            near(d, 3.0, 42.0).powi(2) as f32,
            fire_side as f32,
            soar as f32,
            gallop as f32,
            self.skies.rain() as f32,
            self.skies.blows() as f32,
        ]
    }

    pub fn behind(&mut self) {
        self.view = [self.you.heading, -0.1];
    }

    /// The road, for the map: east and north by turns.
    pub fn road_line(&self) -> Vec<f32> {
        self.route
            .points()
            .iter()
            .step_by(3)
            .flat_map(|p| [p.x as f32, p.z as f32])
            .collect()
    }

    /// Put someone somewhere (for looking at things while building the
    /// game).
    pub fn put(&mut self, x: f64, z: f64) {
        self.road = self.find_road(x, z);
        let ground = self.ground(x, z);
        // (A long way off, the land there is still to come: put down again,
        // the horse too, once it has.)
        self.back_to = ground.is_none().then_some([x, z]);
        self.you.at = [x, ground.unwrap_or(self.you.at[1]) + 0.1, z];
        self.you.v = [0.0; 3];
        self.you.way = Way::Foot;
        self.you.grounded = true;
        self.you.hop = [0.0; 3];
        (self.you.climb, self.you.fuss) = (None, None);
        // (The horse comes too.)
        let a = self.view[0] + 0.8;
        let q = [x + 3.0 * a.sin(), z + 3.0 * a.cos()];
        if let Some(g) = self.ground(q[0], q[1]) {
            self.steed = Steed {
                trust: self.steed.trust,
                ..Steed::new([q[0], g, q[1]], self.view[0])
            };
        }
        self.cape.drop_straight();
        self.eye_up = self.you.at[1] + 1.5;
    }
}
