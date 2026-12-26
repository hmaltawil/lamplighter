//! Lamplighter: the land is dark, and its beacons are out. How you get about
//! (on foot, by glider, bike and boat), what you light and find, and what the
//! page is told of it.

use crate::gfx::roam::character::{self as body, Boat, Cape, Moves};
use crate::gfx::roam::math::{add, norm, scale, V3};
use crate::gfx::roam::survey::{Place, Plan};
use crate::gfx::roam::terrain::{Group, INSTANCE_STRIDE, OBJECTS};
use crate::gfx::roam::wares::{self, Looks};
use crate::gfx::roam::{self, props, Mesh, RiderPose, Roam, MAT_MATT};
use crate::gfx::{Detail, GpuWorld, Graphics, Quality};
use crate::kit;
use crate::lands::{self, Kind, LANDS};
use crate::route::Route;
use crate::solid::Solids;
use crate::world::{Camera, Figure, Scene, Sky, TimeOfDay, Weather};
use eframe::egui::{Color32, Painter, Pos2, Rect, Vec2};
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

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

/// How long the carried flame lasts (s).
const EMBER_LASTS: f64 = 125.0;
/// Beacons lit for the night to turn to dusk, and dusk to day.
const DUSK: usize = 1;
const DAY: usize = 4;
/// Seconds for the sky to turn.
const TURNING: f64 = 7.0;
const GUSTS: u32 = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    Foot,
    Glide,
    Bike,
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
}

/// Where the nearest road is, seen from a place.
#[derive(Clone, Copy, Default)]
struct Road {
    d: f64,
    /// Metres right of its middle.
    off: f64,
    heading: f64,
}

struct You {
    way: Way,
    at: [f64; 3],
    v: [f64; 3],
    heading: f64,
    /// Bike, glider and boat: along where they face.
    speed: f64,
    turning: f64,
    grounded: bool,
    /// Seconds since the ground was left.
    aloft: f64,
    stride: f64,
    crank: f64,
    wheel: f64,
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
    pitch: f32,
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
    goal: &'a str,
    hint: String,
    timer: Option<f64>,
    marks: Vec<Mark>,
    lit: [bool; 6],
    notes: [bool; 5],
    hour: usize,
    events: Vec<String>,
}

pub struct Game {
    world: GpuWorld,
    land: usize,
    route: Route,
    plan: Option<Plan>,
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
    eye_back: f64,
    eye_up: f64,
    cape: Cape,
    boat: Boat,
    clock: f64,
    /// How bright each beacon burns (it takes a moment to catch).
    burning: [f32; 6],
    carrying: Option<f64>,
    hour: TimeOfDay,
    turned: f64,
    freed: Option<f64>,
    others: Vec<Figure>,
    events: Vec<String>,
    /// Something to write down nearby: which note, and where it is.
    near_note: Option<(usize, f64)>,
    frames: u64,
    pub detail: Detail,
    /// What they wear and carry, as drawn.
    pub looks: Looks,
    pub wagon: Option<([f64; 3], f64, usize)>,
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
    pub fn new(land: usize, saved: Saved) -> Game {
        Game::on(GpuWorld::default(), land, saved)
    }

    fn on(world: GpuWorld, land: usize, saved: Saved) -> Game {
        let route = lands::route(land);
        let from = LANDS[land].from;
        let p = route.at(from);
        let hour = hour_for(saved.lit.iter().filter(|l| **l).count());
        let others = (0..5)
            .map(|k| Figure {
                key: 10 + k,
                d: from + 160.0 + 230.0 * k as f64,
                lateral: 1.5,
                crank: k as f32,
                speed: 7.5 + 0.5 * k as f64,
                effort: 0.7,
                pedalling: true,
                jersey: {
                    let c = &kit::CLUB_KITS[(land * 5 + k as usize) % kit::CLUB_KITS.len()];
                    let [r, g, b] = c.colours[0];
                    Color32::from_rgb(r, g, b)
                },
                tag: None,
            })
            .collect();
        Game {
            world,
            land,
            plan: None,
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
                stride: 0.0,
                crank: 0.0,
                wheel: 0.0,
                air: 0.0,
                glide: 0.0,
                sit: 0.0,
                crouch: 0.0,
                lean: 0.0,
                dive: 0.0,
                reach: 0.0,
                gusts: GUSTS as f64,
                lift: 0.0,
                pitch: 0.0,
            },
            road: Road::default(),
            was: Wish::default(),
            view: [p.heading, -0.1],
            side: 1.0,
            let_be: 9.0,
            eye_back: 5.4,
            eye_up: p.ele + 1.5,
            cape: Cape::default(),
            boat: Boat::default(),
            clock: 40.0,
            burning: saved.lit.map(|l| if l { 1.0 } else { 0.0 }),
            carrying: None,
            hour,
            turned: 1.0,
            freed: None,
            others,
            events: Vec::new(),
            near_note: None,
            frames: 0,
            detail: Detail {
                level: Quality::High,
                graphics: Quality::High.graphics(),
                render_scale: 1.0,
            },
            looks: Looks::default(),
            wagon: None,
            posed: None,
            saved,
            route,
        }
    }

    /// Another land, on the same graphics.
    pub fn go_to(&mut self, land: usize, saved: Saved) {
        let world = std::mem::take(&mut self.world);
        let solids = std::mem::take(&mut self.solids);
        let detail = self.detail;
        *self = Game {
            solids,
            detail,
            ..Game::on(world, land, saved)
        };
    }

    pub fn set_plan(&mut self, plan: Plan) {
        self.saved.rings.resize(plan.rings.len(), false);
        self.saved.wisps.resize(plan.wisps.len(), false);
        let at = self.you.at;
        if far(at, plan.start) > 200.0 {
            self.you.at = plan.start;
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
        roam::bridge::keep_clear(places);
        self.plan = Some(plan);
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

    fn say(&mut self, what: impl Into<String>) {
        self.events.push(what.into());
    }

    // --- the ground --------------------------------------------------------

    fn find_road(&self, x: f64, z: f64) -> Road {
        let pts = self.route.points();
        let mut best = (f64::MAX, 0usize);
        for (i, p) in pts.iter().enumerate() {
            let d = (p.x - x).powi(2) + (p.z - z).powi(2);
            if d < best.0 {
                best = (d, i);
            }
        }
        let mut d = best.1 as f64 * crate::route::STEP;
        for _ in 0..4 {
            let p = self.route.at(d);
            d += (x - p.x) * p.heading.sin() + (z - p.z) * p.heading.cos();
        }
        let p = self.route.at(d);
        Road {
            d,
            off: (x - p.x) * p.heading.cos() - (z - p.z) * p.heading.sin(),
            heading: p.heading,
        }
    }

    /// The land's own height at (x, z): the road's surface where it runs.
    fn ground(&self, x: f64, z: f64) -> Option<f64> {
        let land = self.world.land()?.ground(x, z)?;
        let r = &self.road;
        // (Near enough to the road found last for it still to be the one.)
        let p = self.route.at(r.d);
        let along = (x - p.x) * p.heading.sin() + (z - p.z) * p.heading.cos();
        if along.abs() < 40.0 {
            let mut d = r.d + along;
            for _ in 0..2 {
                let q = self.route.at(d);
                d += (x - q.x) * q.heading.sin() + (z - q.z) * q.heading.cos();
            }
            let q = self.route.at(d);
            let off = ((x - q.x) * q.heading.cos() - (z - q.z) * q.heading.sin()).abs();
            if off < 5.8 {
                let top = q.ele + 0.03 - 0.28 * ((off - 4.6) / 1.2).max(0.0);
                return Some(land.max(top));
            }
        }
        Some(land)
    }

    fn water(&self) -> Option<f64> {
        self.world.land()?.water_level
    }

    /// What there is to stand on at `p`: the ground, or something on it.
    fn floor(&self, p: [f64; 3]) -> f64 {
        let ground = self.ground(p[0], p[2]).unwrap_or(p[1]);
        self.solids.floor(p).map_or(ground, |s| s.max(ground))
    }

    /// Move level by `by`, sliding along what is in the way: whether
    /// something was.
    fn shift(&mut self, by: [f64; 2], girth: f64, tall: f64) -> bool {
        let far = by[0].hypot(by[1]);
        let n = (far / 0.2).ceil().clamp(1.0, 24.0) as usize;
        let step = [by[0] / n as f64, by[1] / n as f64];
        let mut hit = false;
        for _ in 0..n {
            let p = self.you.at;
            // Someone already inside something may leave it.
            let stuck = self.solids.stop(p, girth, tall);
            let free = |q: [f64; 3]| stuck || !self.solids.stop(q, girth, tall);
            let to = [p[0] + step[0], p[1], p[2] + step[1]];
            if free(to) {
                self.you.at = to;
                continue;
            }
            hit = true;
            // Round it by whichever side it was gone round last.
            'round: for turn in [0.4f64, 0.8, 1.2, 1.5] {
                for side in [self.side, -self.side] {
                    let (s, c) = (turn * side).sin_cos();
                    let q = [
                        p[0] + (step[0] * c + step[1] * s) * c.max(0.2),
                        p[1],
                        p[2] + (step[1] * c - step[0] * s) * c.max(0.2),
                    ];
                    if free(q) {
                        self.you.at = q;
                        self.side = side;
                        break 'round;
                    }
                }
            }
        }
        hit
    }

    /// Whether what is in the way, going `heading`, is a fence or a wall low
    /// enough to go over.
    fn low_ahead(&self, heading: f64) -> bool {
        let p = self.you.at;
        let (x, z) = (p[0] + 0.7 * heading.sin(), p[2] + 0.7 * heading.cos());
        self.solids.stop([x, p[1], z], 0.35, 1.2)
            && !self.solids.stop([x, p[1] + 1.0, z], 0.35, 1.2)
    }

    // --- getting about -----------------------------------------------------

    fn step(&mut self, wish: &Wish, dt: f64) {
        let jump = wish.jump && !self.was.jump;
        let ride = wish.ride && !self.was.ride;
        let fast = wish.fast && !self.was.fast;
        self.road = self.find_road(self.you.at[0], self.you.at[2]);
        match self.you.way {
            Way::Foot => self.walk(wish, jump, ride, dt),
            Way::Glide => self.glide(wish, jump, fast, dt),
            Way::Bike => self.pedal(wish, jump, ride, dt),
            Way::Boat => self.sail(wish, jump, dt),
        }
        let y = &mut self.you;
        if y.grounded {
            y.gusts = (y.gusts + dt / 5.0).min(GUSTS as f64);
        }
    }

    fn walk(&mut self, wish: &Wish, jump: bool, ride: bool, dt: f64) {
        let [gx, gy] = wish.go;
        let push = gx.hypot(gy).min(1.0);
        let top = if wish.fast { 10.5 } else { 5.6 };
        let a = self.view[0] + gx.atan2(gy);
        let mut want = [a.sin() * push * top, a.cos() * push * top];
        let p = self.you.at;
        // Uphill is slower, and too steep is not to be climbed.
        if push > 0.05 && self.you.grounded {
            let there = [p[0] + a.sin() * 0.9, p[1], p[2] + a.cos() * 0.9];
            let up = (self.floor(there) - p[1]) / 0.9;
            let k = (1.0 - 0.45 * (up - 0.25).max(0.0)).clamp(0.18, 1.0);
            want = [want[0] * k, want[1] * k];
        }
        let deep = self.water().map_or(-9.0, |w| w - p[1]);
        if deep > 0.3 {
            want = [want[0] * 0.6, want[1] * 0.6];
        }
        let grip = if self.you.grounded { 11.0 } else { 2.2 };
        self.you.v[0] = ease(self.you.v[0], want[0], grip, dt);
        self.you.v[2] = ease(self.you.v[2], want[1], grip, dt);
        if push > 0.05 {
            let turn = wrap(a - self.you.heading);
            let was = self.you.heading;
            self.you.heading += turn * (1.0 - (-11.0 * dt).exp());
            self.you.turning = wrap(self.you.heading - was) / dt.max(1e-3);
        } else {
            self.you.turning = 0.0;
        }
        let hit = self.shift([self.you.v[0] * dt, self.you.v[2] * dt], 0.32, 1.7);
        let over = hit && push > 0.5 && self.low_ahead(a);

        if self.you.grounded && (jump || over) {
            self.you.v[1] = 7.4;
            self.you.grounded = false;
            self.you.aloft = 0.0;
            self.say("sound:jump");
        } else if !self.you.grounded && jump && self.you.aloft > 0.12 {
            self.open_glider();
            return;
        }
        self.fall(dt);
        let y = &mut self.you;
        let moved = (y.at[0] - p[0]).hypot(y.at[2] - p[2]) / dt.max(1e-3);
        y.speed = ease(y.speed, moved, 12.0, dt);
        // A stride of both steps: longer the faster they go.
        let length = 1.25 + 0.27 * y.speed;
        let old = y.stride;
        if y.grounded {
            y.stride += y.speed * dt / length;
        }
        let steps = (y.stride * 2.0).floor() != (old * 2.0).floor();
        if steps && y.grounded && y.speed > 1.0 {
            let on_road = self.road.off.abs() < 4.6;
            self.say(if deep > 0.05 {
                "sound:splash"
            } else if on_road {
                "sound:step"
            } else {
                "sound:grass"
            });
        }
        if ride && self.you.grounded && deep < 0.3 {
            let y = &mut self.you;
            y.way = Way::Bike;
            y.speed = y.speed.max(3.0);
            y.v = [0.0; 3];
            self.say("sound:bike");
            self.say("ride");
        }
        if self.water().is_some_and(|w| w - self.you.at[1] > 0.95) {
            self.board();
        }
    }

    fn open_glider(&mut self) {
        let y = &mut self.you;
        y.way = Way::Glide;
        y.speed = y.v[0].hypot(y.v[2]).max(10.0);
        y.lift = 0.0;
        let above = {
            let p = self.you.at;
            p[1] - self.floor(p)
        };
        // From near the ground a gust takes them up.
        if above < 9.0 && self.you.gusts >= 1.0 {
            self.you.gusts -= 1.0;
            self.you.v[1] = 11.5;
            self.say("sound:gust");
        } else {
            self.say("sound:sail");
        }
        self.say("glide");
    }

    fn board(&mut self) {
        let y = &mut self.you;
        y.way = Way::Boat;
        y.speed = y.v[0].hypot(y.v[2]).max(y.speed * 0.5).min(8.0);
        y.v = [0.0; 3];
        y.grounded = true;
        self.say("sound:splash");
        self.say("boat");
    }

    /// Up and down under their own weight, on foot or on the bike.
    fn fall(&mut self, dt: f64) {
        let p = self.you.at;
        let floor = self.floor(p);
        let y = &mut self.you;
        if y.grounded {
            // Down small steps with the ground; off anything higher.
            if p[1] - floor > 0.7 {
                y.grounded = false;
                y.aloft = 0.0;
                y.v[1] = 0.0;
            } else {
                let rate = if floor > p[1] { 22.0 } else { 28.0 };
                y.at[1] = ease(p[1], floor, rate, dt).max(floor - 0.12);
                return;
            }
        }
        y.aloft += dt;
        y.v[1] = (y.v[1] - 19.0 * dt).max(-38.0);
        y.at[1] += y.v[1] * dt;
        if y.v[1] <= 0.0 && y.at[1] <= floor {
            let hard = (-y.v[1] / 14.0).min(1.0) as f32;
            y.at[1] = floor;
            y.v[1] = 0.0;
            y.grounded = true;
            y.crouch = y.crouch.max(hard);
            self.say("sound:land");
        }
    }

    fn glide(&mut self, wish: &Wish, jump: bool, gust: bool, dt: f64) {
        let p = self.you.at;
        let [gx, gy] = wish.go;
        let floor = self.floor(p);
        let above = p[1] - floor.max(self.water().unwrap_or(-1e9));
        // Forward dives for speed, back holds it up and slow.
        let (dive, flare) = (gy.max(0.0), (-gy).max(0.0));
        let to = 14.5 + 11.0 * dive - 5.0 * flare;
        let y = &mut self.you;
        y.speed = ease(y.speed, to, 0.8, dt);
        y.dive = ease32(y.dive, (dive - 0.7 * flare) as f32, 3.5, dt);
        y.turning = ease(y.turning, gx * 1.15, 3.2, dt);
        y.heading += y.turning * dt;
        let sink = 1.7 + 6.0 * dive * dive - 0.55 * flare;
        // Warm air over a burning beacon.
        let mut lift = 0.0f64;
        if let Some(plan) = &self.plan {
            for (b, on) in plan.beacons.iter().zip(self.saved.lit) {
                let up = p[1] - b[1];
                if on && (0.0..110.0).contains(&up) {
                    let away = far(p, *b);
                    lift = lift.max(13.0 * (1.0 - away / 26.0).max(0.0).sqrt());
                }
            }
        }
        // And where the land rises to meet you.
        let ahead = [
            p[0] + self.you.heading.sin() * 22.0,
            p[2] + self.you.heading.cos() * 22.0,
        ];
        if let Some(h) = self.ground(ahead[0], ahead[1]) {
            let rise = (h - floor) / 22.0;
            if above < 45.0 && rise > 0.12 {
                lift = lift.max((rise * self.you.speed * 0.75).min(7.0));
            }
        }
        if gust && self.you.gusts >= 1.0 {
            self.you.gusts -= 1.0;
            self.you.v[1] = self.you.v[1].max(0.0) + 9.5;
            self.say("sound:gust");
        }
        // A dark ring close ahead draws the glider to its middle a little.
        let to_ring = self.plan.as_ref().and_then(|plan| {
            let dark = plan.rings.iter().zip(&self.saved.rings).find(|r| !r.1)?.0;
            let away = far(p, *dark);
            let bearing = (dark[0] - p[0]).atan2(dark[2] - p[2]);
            let ahead = wrap(bearing - self.you.heading).abs() < 0.8;
            let climb = (dark[1] - 1.4 - p[1]) / (away / self.you.speed).max(0.5);
            (ahead && away < 55.0).then_some(climb.clamp(-9.0, 5.0))
        });
        let y = &mut self.you;
        y.lift = ease(y.lift, lift, 2.0, dt);
        y.v[1] = ease(y.v[1], y.lift - sink, 1.25, dt);
        if let Some(climb) = to_ring {
            y.v[1] = ease(y.v[1], climb, 1.6, dt);
        }
        y.at[1] += y.v[1] * dt;
        let by = [
            y.heading.sin() * y.speed * dt,
            y.heading.cos() * y.speed * dt,
        ];
        y.v[0] = by[0] / dt.max(1e-3);
        y.v[2] = by[1] / dt.max(1e-3);
        y.grounded = false;
        y.aloft += dt;
        let hit = self.shift(by, 0.5, 2.2);
        let floor = self.floor(self.you.at);
        let on_water = self.water().is_some_and(|w| self.you.at[1] <= w + 0.1);
        if on_water && self.water().is_some_and(|w| w - floor > 0.95) {
            self.you.at[1] = self.water().unwrap_or(0.0);
            self.board();
        } else if self.you.at[1] <= floor + 0.02 {
            let y = &mut self.you;
            y.at[1] = floor;
            y.way = Way::Foot;
            y.grounded = true;
            y.crouch = 0.7;
            y.v[1] = 0.0;
            self.say("sound:land");
        } else if jump || (hit && self.you.speed < 6.0) {
            let y = &mut self.you;
            y.way = Way::Foot;
            y.aloft = 0.0;
            if hit {
                y.v = [0.0; 3];
                self.say("sound:land");
            }
        } else if hit {
            // Brushing past slows them.
            self.you.speed *= (-3.0 * dt).exp();
        }
    }

    fn pedal(&mut self, wish: &Wish, jump: bool, ride: bool, dt: f64) {
        let [gx, gy] = wish.go;
        let on_road = self.road.off.abs() < 4.9;
        let p = self.you.at;
        let h = self.you.heading;
        let (s, c) = h.sin_cos();
        let rise = {
            let at = |k: f64| self.floor([p[0] + s * k, p[1], p[2] + c * k]);
            ((at(0.6) - at(-0.6)) / 1.2).clamp(-1.2, 1.2)
        };
        let top = match (on_road, wish.fast) {
            (true, true) => 19.0,
            (true, false) => 13.5,
            (false, true) => 12.0,
            (false, false) => 9.0,
        };
        let y = &mut self.you;
        if y.grounded {
            if gy > 0.05 {
                let pull = ((top - y.speed) * 0.75).clamp(-2.0, 6.0);
                y.speed += pull * gy * dt;
            } else if gy < -0.05 {
                y.speed -= 14.0 * dt;
            } else {
                y.speed -= (0.35 + if on_road { 0.05 } else { 0.2 } * y.speed) * dt;
            }
            y.speed -= 9.8 * 0.42 * rise * dt;
            y.speed = y.speed.clamp(0.0, 27.0);
        }
        // Tighter the slower they go.
        let most = (2.6 - 0.095 * y.speed).max(0.75) * (y.speed / 2.2).min(1.0);
        let mut turn = gx * most;
        if on_road && gx.abs() < 0.08 && y.speed > 3.0 {
            // Along the road by itself, in the lane they are in.
            let along = wrap(self.road.heading - y.heading);
            let (along, way) = if along.abs() > PI / 2.0 {
                (wrap(along + PI), -1.0)
            } else {
                (along, 1.0)
            };
            let ahead = self.route.at(self.road.d + way * y.speed * 0.5).heading;
            let bend = wrap(ahead - self.road.heading);
            if along.abs() < 0.6 {
                let in_lane = (self.road.off * way - 1.4).clamp(-1.5, 1.5);
                turn = (along + bend) * 2.4 - in_lane * 0.10;
            }
        }
        y.turning = ease(y.turning, turn, 7.0, dt);
        y.heading += y.turning * dt;
        let by = [
            y.heading.sin() * y.speed * dt,
            y.heading.cos() * y.speed * dt,
        ];
        y.wheel += y.speed * dt / 0.34;
        let turning_pedals = gy > 0.05 && y.grounded;
        if turning_pedals {
            y.crank += (6.0 + 0.32 * y.speed.min(16.0)) * dt;
        }
        let hit = self.shift(by, 0.45, 1.6);
        let over = hit && gy > 0.3 && self.low_ahead(self.you.heading);
        if hit && !over && self.you.grounded {
            self.you.speed *= (-5.0 * dt).exp();
        }
        if self.you.grounded && (jump || over) {
            self.you.v[1] = 6.6;
            self.you.grounded = false;
            self.you.aloft = 0.0;
            self.say("sound:jump");
        } else if !self.you.grounded && jump && self.you.aloft > 0.12 {
            let y = &mut self.you;
            (y.v[0], y.v[2]) = (y.heading.sin() * y.speed, y.heading.cos() * y.speed);
            self.open_glider();
            return;
        }
        // Off a crest at speed, into the air.
        let before = self.you.at[1];
        if self.you.grounded && self.you.speed > 9.0 {
            let y = &self.you;
            let (s, c) = y.heading.sin_cos();
            let drop = before - self.floor([y.at[0], before, y.at[2]]);
            let next = self.floor([y.at[0] + s * 1.5, before, y.at[2] + c * 1.5]);
            let bend = rise - (next - before) / 1.5;
            if bend * y.speed * y.speed > 55.0 && rise > 0.08 && drop > -0.1 {
                self.you.v[1] = (rise * self.you.speed).min(7.0);
                self.you.grounded = false;
                self.you.aloft = 0.0;
            }
        }
        self.fall(dt);
        self.you.pitch = ease32(self.you.pitch, rise as f32, 9.0, dt);
        if ride {
            let y = &mut self.you;
            y.way = Way::Foot;
            (y.v[0], y.v[2]) = (
                y.heading.sin() * y.speed * 0.6,
                y.heading.cos() * y.speed * 0.6,
            );
            self.say("sound:bike");
        }
        if self.water().is_some_and(|w| w - self.you.at[1] > 0.8) {
            self.board();
        }
    }

    fn sail(&mut self, wish: &Wish, jump: bool, dt: f64) {
        let Some(level) = self.water() else {
            self.you.way = Way::Foot;
            return;
        };
        let [gx, gy] = wish.go;
        let top = if wish.fast { 15.0 } else { 9.0 };
        let y = &mut self.you;
        let to = if gy >= 0.0 { top * gy } else { 3.0 * gy };
        y.speed = ease(y.speed, to, if gy == 0.0 { 0.45 } else { 0.9 }, dt);
        y.turning = ease(
            y.turning,
            gx * (0.35 + 0.9 * (y.speed.abs() / 6.0).min(1.0)),
            3.0,
            dt,
        );
        y.heading += y.turning * dt;
        let bob = 0.05 * (self.clock * 1.4).sin() + 0.03 * (self.clock * 2.3).cos();
        y.at[1] = ease(y.at[1], level + bob, 6.0, dt);
        let by = [
            y.heading.sin() * y.speed * dt,
            y.heading.cos() * y.speed * dt,
        ];
        y.v = [by[0] / dt.max(1e-3), 0.0, by[1] / dt.max(1e-3)];
        if self.shift(by, 1.1, 1.4) {
            self.you.speed *= (-7.0 * dt).exp();
        }
        let p = self.you.at;
        if self.ground(p[0], p[2]).is_some_and(|g| level - g < 0.55) {
            // Aground: out on to the shore.
            let y = &mut self.you;
            y.way = Way::Foot;
            y.grounded = true;
            self.say("sound:splash");
        } else if jump {
            let y = &mut self.you;
            y.way = Way::Foot;
            y.v[1] = 8.0;
            y.grounded = false;
            y.aloft = 0.0;
            self.say("sound:jump");
        }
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
        if self.let_be > 0.9 && going > 1.5 {
            // Left alone, the view comes round behind.
            let off = wrap(y.heading - self.view[0]);
            let rate = match y.way {
                Way::Foot => 0.9 * (1.0 - (off.abs() / PI).powi(2)).max(0.0),
                Way::Boat => 1.6,
                _ => 2.4,
            };
            self.view[0] = wrap(self.view[0] + off * (1.0 - (-rate * dt).exp()));
            let level = match y.way {
                Way::Foot => -0.12,
                Way::Bike => -0.13 + 0.45 * f64::from(y.pitch).atan().clamp(-0.4, 0.4),
                Way::Glide => -0.24 - 0.22 * f64::from(y.dive),
                Way::Boat => -0.16,
            };
            self.view[1] = ease(self.view[1], level, 0.9, dt);
        }
        let (back, up) = match y.way {
            Way::Foot => (4.6 + 0.12 * going, 1.62),
            Way::Bike => (5.6 + 0.08 * going, 1.55),
            Way::Glide => (8.6 + 0.08 * going, 2.1),
            Way::Boat => (8.2, 1.9),
        };
        self.eye_up = ease(self.eye_up, y.at[1] + up, 14.0, dt);
        if (self.eye_up - y.at[1] - up).abs() > 3.0 {
            self.eye_up = y.at[1] + up;
        }
        let target = [y.at[0], self.eye_up, y.at[2]];
        let (sp, cp) = self.view[1].sin_cos();
        let (sy, cy) = self.view[0].sin_cos();
        // In front of any wall between.
        let mut room = back;
        let mut k = 0.8;
        while k < back {
            let p = [
                target[0] - sy * cp * k,
                target[1] - sp * k,
                target[2] - cy * cp * k,
            ];
            if self.solids.wall(p) {
                room = (k - 0.4).max(0.7);
                break;
            }
            k += 0.4;
        }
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
                            self.carrying = Some(EMBER_LASTS);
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
            if !self.saved.rings[k] && away < f64::from(props::RING) + 1.5 {
                self.saved.rings[k] = true;
                if self.you.way == Way::Glide {
                    self.you.v[1] = self.you.v[1].max(0.0) + 4.0;
                    self.you.speed += 3.0;
                    self.you.gusts = (self.you.gusts + 1.0).min(GUSTS as f64);
                }
                let done = self.saved.rings.iter().filter(|r| **r).count();
                self.say(format!("ring:{done}:{}", plan.rings.len()));
                self.say(format!("sound:ring{done}"));
                self.say("save");
            }
        }
        for (k, w) in plan.wisps.iter().enumerate() {
            if !self.saved.wisps[k] && far(p, *w) < 2.0 && (p[1] - w[1]).abs() < 4.0 {
                self.saved.wisps[k] = true;
                self.you.gusts = GUSTS as f64;
                let done = self.saved.wisps.iter().filter(|r| **r).count();
                self.say(format!("wisp:{done}:{}", plan.wisps.len()));
                self.say(format!("sound:wisp{done}"));
                self.say("save");
            }
        }
        self.plan = Some(plan);
        if self.frames.is_multiple_of(12) {
            self.near_note = self.find_note();
        }
        if let (None, Some((n, _)), true) = (&prompt, self.near_note, slow) {
            prompt = Some(format!(
                "[E] Write down: {}",
                LANDS[self.land].notes[n].name
            ));
            if act {
                self.saved.notes[n] = true;
                self.near_note = None;
                self.say(format!("note:{n}"));
                self.say("sound:note");
                self.say("save");
            }
        }
        if act && prompt.is_some() {
            self.you.reach = 1.0;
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
        self.say("sound:light");
        self.say("save");
        if n == plan.beacons.len() {
            self.freed = Some(self.clock);
            self.say("free");
        }
    }

    fn hour_now(&self) -> TimeOfDay {
        if self.turned >= 1.0 {
            self.hour
        } else {
            hour_for(self.lit())
        }
    }

    /// The nearest thing of each note: how far off the spot it is looked at
    /// from, and where it is.
    pub fn nearest_of(&self, n: usize) -> Option<(f64, [f64; 2])> {
        let land = self.world.land()?;
        let great = self.world.great_things();
        let p = self.you.at;
        let mut best: Option<(f64, [f64; 2])> = None;
        let mut see = |x: f64, z: f64, within: f64| {
            let away = (x - p[0]).hypot(z - p[2]) - within;
            if best.is_none_or(|b| away < b.0) {
                best = Some((away, [x, z]));
            }
        };
        for kind in LANDS[self.land].notes[n].kinds {
            match *kind {
                Kind::Thing(k) => {
                    let within = match OBJECTS[k].group {
                        Group::Building => 13.0,
                        _ => 5.0,
                    };
                    for i in land.instances[k].chunks_exact(INSTANCE_STRIDE) {
                        see(land.ox + i[0] as f64, land.oz - i[2] as f64, within);
                    }
                }
                Kind::Great(k) => {
                    for w in great.iter().filter(|w| w.model == k) {
                        see(w.at[0], w.at[2], f64::from(w.reach).min(60.0) + 9.0);
                    }
                }
            }
        }
        best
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
                "Climb on foot. From the top, jump and jump again to open the glider.".into(),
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
                "Before it burns out! The bike (F) is fastest.".into(),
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
        if there && self.posed.is_none() {
            // In short steps, so a slow frame falls through nothing.
            let n = (dt / 0.017).ceil().max(1.0) as usize;
            for _ in 0..n {
                self.step(&wish, dt / n as f64);
                self.was = Wish {
                    look: [0.0; 2],
                    ..wish
                };
                // (Presses count once; the rest see them held.)
            }
            self.was.act = false;
            prompt = self.play(&wish, dt);
            self.was = wish;
        }
        let mut camera = self.look(&wish, dt);
        if let Some([x, z, yaw, pitch, up]) = self.posed {
            let g = self.ground(x, z).unwrap_or(self.you.at[1]);
            self.you.at = [x, g, z];
            self.road = self.find_road(x, z);
            self.view = [yaw, pitch];
            camera.eye = [x, g.max(self.water().unwrap_or(-1e9)) + up, z];
        }
        self.pose(dt);
        let (near, walker, rider, light) = self.figures(from, dt);
        let loose = self.set_out(dt);
        self.pass_by(dt);

        // The sky turns from one hour to the next.
        let now = hour_for(self.lit());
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
                Way::Bike => 0.7 * y.speed,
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
            yaw: self.view[0],
            pitch: self.view[1],
            fovy: (fovy * tall).min(92.0).to_radians(),
            velocity: [y.v[0] as f32, y.v[1] as f32, -y.v[2] as f32],
            walker: walker.filter(|_| self.posed.is_none()),
            rider: rider.filter(|_| self.posed.is_none()),
            jersey: roam::colour([26, 74, 78]),
            near: if self.posed.is_none() {
                near
            } else {
                Vec::new()
            },
            base: (base[0], base[2]),
            loose,
            lantern: light,
            fire,
            sky_to: clear(now),
            turned: (t * t * (3.0 - 2.0 * t)) as f32,
        };
        let flame = &wares::FLAMES[self.looks.flame];
        let reach = wares::REACH[usize::from(self.looks.lantern)];
        roam::set_lantern(flame.falls, reach);
        let scene = Scene {
            route: &self.route,
            riders: self.others.clone(),
            sky: clear(self.hour),
            camera,
            dt,
            bike: kit::Bike {
                frame: [196, 88, 22],
                bottle: [230, 214, 170],
            },
            kit: kit::Worn {
                second: Some([18, 48, 58]),
                helmet: [120, 92, 48],
                gloves: Some([92, 58, 30]),
                socks: [226, 210, 172],
                shoes: [74, 44, 24],
            },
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

    fn pose(&mut self, dt: f64) {
        let y = &mut self.you;
        let on = |b: bool| if b { 1.0 } else { 0.0 };
        let gliding = y.way == Way::Glide;
        y.air = ease32(
            y.air,
            on(!y.grounded && !gliding && y.aloft > 0.06),
            12.0,
            dt,
        );
        y.glide = ease32(y.glide, on(gliding), 9.0, dt);
        y.sit = ease32(y.sit, on(y.way == Way::Boat), 9.0, dt);
        y.crouch = ease32(y.crouch, 0.0, 7.0, dt);
        y.reach = ease32(y.reach, 0.0, 2.2, dt);
        if !gliding {
            y.dive = ease32(y.dive, 0.0, 5.0, dt);
        }
        let lean = match y.way {
            Way::Foot => (y.turning * y.speed * 0.012).clamp(-0.16, 0.16),
            Way::Glide => y.turning * 0.62,
            Way::Bike => ((y.speed * y.turning / 9.81).atan() * 0.8).clamp(-0.6, 0.6),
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
    ) -> (Vec<f32>, Option<roam::Joints>, Option<RiderPose>, [f64; 3]) {
        let y = &self.you;
        let heading = wrap(y.heading) as f32;
        let time = (self.clock % 3600.0) as f32;
        let bright = 1.0 + 1.4 * self.carrying.map_or(0.0, |_| 1.0);
        let by = [
            (y.at[0] - from[0]) as f32,
            (y.at[1] - from[1]) as f32,
            -(y.at[2] - from[2]) as f32,
        ];
        let wind = [0.7, 0.15, 0.4];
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
        if y.way == Way::Bike {
            let (s, c) = heading.sin_cos();
            let fwd = norm([s, y.pitch, -c]);
            let right = [c, 0.0, s];
            let up = roam::math::cross(right, fwd);
            let (ls, lc) = y.lean.sin_cos();
            let hard = self.was.fast && self.was.go[1] > 0.0;
            let pose = RiderPose {
                pos: [0.0, 0.01, 0.0],
                fwd,
                up: add(scale(up, lc), scale(right, ls)),
                right: roam::math::sub(scale(right, lc), scale(up, ls)),
                crank: (y.crank % TAU) as f32,
                wheel: (y.wheel % TAU) as f32,
                jersey: roam::colour([26, 74, 78]),
                stand: if hard && y.speed < 15.0 { 1.0 } else { 0.0 },
                tuck: if !hard && y.speed > 15.0 { 1.0 } else { 0.0 },
                effort: 0.8,
                time,
                breath: (time * 0.4).fract(),
            };
            let j = roam::bike_joints(&pose);
            self.cape.step(&j, by, wind, time, dt as f32);
            self.cape.paint(&mut m);
            body::tunic(&mut m, &j);
            body::hat(&mut m, &j, &self.looks, time);
            let hook = j.bike.at(0.62, 0.86, 0.0);
            let light = body::lantern(&mut m, hook, [0.0; 3], bright, &self.looks, time);
            return (m.v, None, Some(pose), place(light));
        }
        let moves = Moves {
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
            time,
        };
        let j = body::joints(&moves);
        if y.sit > 0.02 {
            let mut f = body::frame(heading, y.lean + 0.03 * (time * 1.1).sin());
            f.pos = [0.0, -0.05, 0.0];
            self.boat.fit(&self.looks);
            self.boat.paint(&mut m, &f);
        }
        if y.glide > 0.04 {
            body::glider(&mut m, &moves, &self.looks);
        }
        let swing = scale([y.v[0] as f32, 0.0, -y.v[2] as f32], -0.035);
        let hook = body::lantern_hook(&j, &moves);
        let light = if y.sit > 0.5 {
            body::frame(heading, y.lean).at(2.33, 1.3, 0.0)
        } else {
            body::lantern(&mut m, hook, swing, bright, &self.looks, time)
        };
        self.cape.step(&j, by, wind, time, dt as f32);
        self.cape.paint(&mut m);
        body::tunic(&mut m, &j);
        body::hat(&mut m, &j, &self.looks, time);
        (m.v, Some(j), None, place(light))
    }

    /// Beacons, rings and wisps, about where you arrived.
    fn set_out(&mut self, dt: f64) -> Vec<f32> {
        let Some(plan) = self.plan.clone() else {
            return Vec::new();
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
        let goal = self.goal();
        for (k, b) in plan.beacons.iter().enumerate() {
            let on = if self.saved.lit[k] { 1.0 } else { 0.0 };
            self.burning[k] = ease32(self.burning[k], on, 1.1, dt);
            let away = far(p, *b);
            let afloat = k == 2 && plan.afloat;
            let foot = if afloat {
                water.unwrap_or(b[1]) + 0.06 * (self.clock * 1.1).sin()
            } else {
                self.stands_on(*b)
            };
            if away < 1500.0 {
                props::beacon(&mut m, rel(*b, foot), self.burning[k], afloat, t);
            }
            if on == 0.0 && away > 25.0 {
                let strength = if goal == Some(k) { 1.0 } else { 0.35 };
                props::shaft(&mut m, rel(*b, foot), t, strength);
            }
        }
        if !self.saved.lit[4] {
            let foot = rel(plan.ember, self.stands_on(plan.ember));
            props::beacon(
                &mut m,
                foot,
                if self.carrying.is_some() { 0.3 } else { 0.6 },
                false,
                t,
            );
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
        if let Some((at, turn, trade)) = self.wagon {
            let w = wares::wagon(trade);
            roam::turned(&w.v, rel(at, at[1]), turn as f32, &mut m.v);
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
                    props::sky_lantern(&mut m, rel(q, h), kf as f32, scale(props::EMBER, 0.8));
                }
            }
        }
        m.v
    }

    /// The ground a beacon's steps stand on: the lowest under them.
    fn stands_on(&self, b: Place) -> f64 {
        self.ground(b[0], b[2]).unwrap_or(b[1])
    }

    fn nearest_fire(&self) -> [f64; 3] {
        let mut best = (f64::MAX, [0.0, -1.0e6, 0.0]);
        if let Some(plan) = &self.plan {
            let burning = plan
                .beacons
                .iter()
                .zip(self.burning)
                .filter(|(_, b)| *b > 0.3)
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

    /// The riders of the road go by.
    fn pass_by(&mut self, dt: f64) {
        let here = self.road.d;
        let n = self.route.length;
        for (k, r) in self.others.iter_mut().enumerate() {
            r.d += r.speed * dt;
            r.crank = (r.crank + 8.6 * dt as f32) % std::f32::consts::TAU;
            // One left far behind turns up ahead (or the other way about).
            let off = (r.d - here + n / 2.0).rem_euclid(n) - n / 2.0;
            r.d = here + off;
            if off > 1000.0 {
                r.d = here - 450.0 - 40.0 * k as f64;
            } else if off < -520.0 {
                r.d = here + 850.0 + 30.0 * k as f64;
            }
        }
    }

    // --- what the page shows -----------------------------------------------

    fn tell(&mut self, prompt: Option<String>, cam: Camera, fovy: f32, size: [f32; 2]) -> String {
        let y = &self.you;
        let (sy, cy) = self.view[0].sin_cos();
        let (sp, cp) = self.view[1].sin_cos();
        let f = 1.0 / (f64::from(fovy).to_radians() / 2.0).tan();
        let aspect = f64::from(size[0] / size[1]);
        let goal = self.goal();
        let mut marks = Vec::new();
        let mut mark = |kind: &'static str, at: Place, goal: bool| {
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
            });
        };
        if let Some(plan) = &self.plan {
            for (k, b) in plan.beacons.iter().enumerate() {
                let top = [b[0], b[1] + 5.2, b[2]];
                if self.saved.lit[k] {
                    mark("lit", top, false);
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
                    first = (0..plan.rings.len())
                        .find(|&r| !self.saved.rings[r])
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
                mark(kind, at, goal == Some(k));
            }
        }
        let floor = self.floor(y.at).max(self.water().unwrap_or(-1e9));
        let (title, hint) = self.goal_words(goal);
        let told = Told {
            ready: self.world.land_ready() && self.plan.is_some(),
            error: self.world.error(),
            way: match y.way {
                Way::Foot => "foot",
                Way::Glide => "glide",
                Way::Bike => "bike",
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
            timer: self.carrying,
            marks,
            lit: self.saved.lit,
            notes: self.saved.notes,
            hour: match self.hour_now() {
                TimeOfDay::Day => 0,
                TimeOfDay::Evening => 1,
                TimeOfDay::Night => 2,
            },
            events: std::mem::take(&mut self.events),
        };
        serde_json::to_string(&told).unwrap_or_default()
    }

    /// What there is to hear: see `sound::Ears::hear`.
    pub fn heard(&self) -> [f32; 5] {
        let y = &self.you;
        let on = y.way == Way::Bike;
        let near = self.water().map_or(0.0, |w| {
            let ahead = (0..8)
                .filter(|k| {
                    let a = *k as f64 * TAU / 8.0;
                    [18.0, 45.0].iter().any(|r| {
                        self.ground(y.at[0] + r * a.sin(), y.at[2] + r * a.cos())
                            .is_some_and(|g| g < w)
                    })
                })
                .count();
            let up = ((y.at[1] - w) / 40.0).clamp(0.0, 1.0);
            ahead as f64 / 8.0 * (1.0 - up)
        });
        let sea = self.world.land().is_some_and(|l| l.sea);
        [
            y.v[0].hypot(y.v[2]).max(y.speed.abs()) as f32,
            if on { 1.0 } else { 0.0 },
            if on && self.was.go[1] > 0.05 {
                85.0
            } else {
                0.0
            },
            match self.hour_now() {
                TimeOfDay::Day => 0.0,
                TimeOfDay::Evening => 1.0,
                TimeOfDay::Night => 2.0,
            },
            near as f32 * if sea { 1.0 } else { -1.0 },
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
        self.you.at = [x, self.ground(x, z).unwrap_or(self.you.at[1]) + 0.1, z];
        self.you.v = [0.0; 3];
        self.you.way = Way::Foot;
        self.you.grounded = true;
        self.cape.drop_straight();
    }
}
