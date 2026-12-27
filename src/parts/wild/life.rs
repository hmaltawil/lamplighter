//! A band of creatures on the ground, at the water's edge, or in the air.

use super::{chance, dark, ease, far, habit, toward, wrap, Asks, Habit, Likes, Seen};
use crate::game::{Here, Way};
use crate::gfx::roam::survey::Place;
use crate::gfx::roam::terrain::{TerrainData, TERRAIN_STRIDE};
use crate::gfx::roam::wild::{beats, stride, Kind};
use std::f64::consts::{PI, TAU};

/// How a band feels about whoever is near.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    /// Grazing, and wandering a little.
    Easy,
    /// Heads up, watching.
    Wary,
    /// Away from here.
    Bolting,
    /// One of them coming to see.
    Curious,
}

/// One of a band.
#[derive(Clone, Default)]
pub struct One {
    pub at: Place,
    pub heading: f64,
    pub pitch: f64,
    pub roll: f64,
    pub speed: f64,
    pub stride: f64,
    pub graze: f64,
    pub look: f64,
    pub sit: f64,
    /// Bowing (a deer's), or dancing (a crane's).
    pub dance: f64,
    pub hidden: f64,
    pub fly: f64,
    pub beat: f64,
    pub flap: f64,
    pub size: f64,
    pub seed: f64,
    /// Where it is going, and seconds until it thinks of somewhere else.
    goes: Option<[f64; 2]>,
    wait: f64,
    up: f64,
}

pub struct Band {
    pub kind: Kind,
    pub home: Place,
    pub all: Vec<One>,
    pub mood: Mood,
    /// How near bolting they are, 0 to 1.
    pub nerve: f64,
    /// Where one who knows the player goes ahead to.
    pub leads: Option<Place>,
    /// Seconds in this mood, and with the player near and quiet.
    since: f64,
    quiet: f64,
    /// Greeted: which one, and how long ago.
    greeted: Option<(usize, f64)>,
    seed: u32,
    turns: u32,
}

/// What the land is like at (x, z): how level (1 is flat), and how wooded.
fn feel(land: &TerrainData, x: f64, z: f64) -> (f64, f64) {
    let n = ((land.verts.len() / TERRAIN_STRIDE) as f64).sqrt().round() as usize;
    if n < 2 {
        return (1.0, 0.0);
    }
    let cell = land.size / (n - 1) as f64;
    let k =
        |v: f64, o: f64| (((v - o + land.size / 2.0) / cell).round().max(0.0) as usize).min(n - 1);
    let at = (k(z, land.oz) * n + k(x, land.ox)) * TERRAIN_STRIDE;
    let v = &land.verts[at..at + TERRAIN_STRIDE];
    (f64::from(v[4]), f64::from(v[7]))
}

/// The nearest place to (x, z), some way or other, where the land is `dry`
/// metres over the water.
fn edge(here: &Here, x: f64, z: f64, dry: f64) -> Option<(f64, f64)> {
    let w = here.water()?;
    let over = |x: f64, z: f64| Some(here.ground(x, z)? - w - dry);
    let from = over(x, z)?;
    for out in 1..=8 {
        for k in 0..6 {
            let (s, c) = (f64::from(k) * TAU / 6.0 + 0.4 * f64::from(out)).sin_cos();
            let r = 6.0 * f64::from(out);
            let Some(to) = over(x + r * s, z + r * c) else {
                continue;
            };
            if (to > 0.0) == (from > 0.0) {
                continue;
            }
            // Between the two, then.
            let (mut a, mut b) = (0.0, r);
            for _ in 0..12 {
                let mid = (a + b) / 2.0;
                let same = (over(x + mid * s, z + mid * c)? > 0.0) == (from > 0.0);
                if same {
                    a = mid;
                } else {
                    b = mid;
                }
            }
            return Some((x + b * s, z + b * c));
        }
    }
    None
}

/// Whether a band could be at home at (x, z), and at what height.
pub fn suits(here: &Here, likes: Likes, x: f64, z: f64) -> Option<Place> {
    let land = here.terrain()?;
    let (x, z) = match likes {
        Likes::Shallows => edge(here, x, z, -0.12)?,
        Likes::Beach => edge(here, x, z, 0.7)?,
        _ => (x, z),
    };
    let h = here.ground(x, z)?;
    let dry = here.water().map_or(1e3, |w| h - w);
    let (level, woods) = feel(&land, x, z);
    let round = |r: f64| (0..6).map(move |k| (f64::from(k) * TAU / 6.0, r));
    let dry_at = |x: f64, z: f64| {
        let h = here.ground(x, z)?;
        Some(here.water().map_or(1e3, |w| h - w))
    };
    let trees_near =
        || round(26.0).any(|(a, r)| feel(&land, x + r * a.sin(), z + r * a.cos()).1 > 0.3);
    let shore_near = |r: f64| {
        round(r).any(|(a, r)| dry_at(x + r * a.sin(), z + r * a.cos()).is_some_and(|d| d > 0.2))
    };
    let ok = match likes {
        Likes::Open => dry > 1.0 && woods.abs() < 0.12 && level > 0.90,
        Likes::Edges => dry > 1.0 && woods.abs() < 0.2 && level > 0.88 && trees_near(),
        Likes::Crags => dry > 4.0 && level < 0.93 && level > 0.66 && woods < 0.10,
        Likes::Beach => (0.1..2.2).contains(&dry) && level > 0.86,
        Likes::Shallows => (-0.38..0.05).contains(&dry) && level > 0.86,
        Likes::Water => (-6.0..-0.9).contains(&dry) && shore_near(24.0),
    };
    if !ok {
        return None;
    }
    let at = [x, h, z];
    let village = here.havens().iter().any(|v| far(*v, at) < 118.0);
    let wet = likes == Likes::Water;
    let road = !wet && (here.road_from(x, z) < 16.0 || here.ways().clears(x, z, 15.0));
    let crowded = !here.plan().clear_of_all(at, 26.0);
    let stood_on = !wet && here.blocked([x, h + 0.2, z]);
    (!village && !road && !crowded && !stood_on).then_some(at)
}

impl Band {
    pub fn new(here: &Here, kind: Kind, home: Place, seed: u32) -> Band {
        let h = habit(kind);
        let r = |k: u32| chance(seed as i32, k as i32, 4400);
        let n = h.band.0 + (r(0) * f64::from(h.band.1 - h.band.0 + 1)) as u32;
        let mut band = Band {
            kind,
            home,
            all: Vec::new(),
            mood: Mood::Easy,
            nerve: 0.0,
            leads: None,
            since: 0.0,
            quiet: 0.0,
            greeted: None,
            seed,
            turns: 0,
        };
        for k in 0..n {
            let r = |j: u32| r(10 + 10 * k + j);
            let mut at = home;
            for t in 0..8 {
                let a = r(0) * TAU + f64::from(t) * 0.8;
                let out = h.apart * (f64::from(k)).sqrt() * (0.9 + 0.4 * r(1));
                let (x, z) = (home[0] + out * a.sin(), home[2] + out * a.cos());
                if let Some(y) = band.footing(here, x, z) {
                    at = [x, y, z];
                    break;
                }
            }
            band.all.push(One {
                at,
                heading: r(2) * TAU,
                size: 0.88 + 0.24 * r(3) + if k == 0 && n > 2 { 0.08 } else { 0.0 },
                seed: r(4),
                stride: r(5),
                beat: r(6),
                wait: 6.0 * r(7),
                graze: if r(8) < 0.7 { 1.0 } else { 0.0 },
                ..One::default()
            });
        }
        if band.aloft() {
            let high = if kind == Kind::Eagle { 42.0 } else { 2.5 };
            for a in &mut band.all {
                (a.fly, a.speed) = (1.0, h.ambles);
                a.at[1] += high;
            }
        }
        band
    }

    /// Whether it is a bird.
    pub fn flies(&self) -> bool {
        use Kind::*;
        matches!(
            self.kind,
            Owl | Swan | Heron | Flamingo | Crane | Gull | Eagle
        )
    }

    /// Whether it is always on the wing.
    fn aloft(&self) -> bool {
        matches!(self.kind, Kind::Owl | Kind::Eagle)
    }

    pub fn nearest(&self, you: Place) -> Option<usize> {
        (0..self.all.len())
            .min_by(|&a, &b| far(self.all[a].at, you).total_cmp(&far(self.all[b].at, you)))
    }

    /// The height it stands at, if it can go there at all.
    fn footing(&self, here: &Here, x: f64, z: f64) -> Option<f64> {
        let h = here.ground(x, z)?;
        let w = here.water();
        let dry = w.map_or(1e3, |w| h - w);
        match self.kind {
            Kind::Swan | Kind::Otter => (dry < -0.45).then(|| w.unwrap_or(h)),
            Kind::Heron | Kind::Flamingo => (-0.55..0.5).contains(&dry).then_some(h),
            Kind::Gull => (dry > -0.05).then_some(h),
            Kind::Owl | Kind::Eagle => Some(h.max(w.unwrap_or(h))),
            _ => (dry > 0.15 && !here.blocked([x, h + 0.2, z])).then_some(h),
        }
    }

    /// The one near enough to touch, and whether it is there to be touched.
    pub fn within_reach(&self, you: &Seen) -> Option<(usize, bool)> {
        use Kind::*;
        if self.mood != Mood::Curious || self.greeted.is_some() {
            return None;
        }
        let reach = match self.kind {
            Hare | WhiteHare | Marmot | Fox | WhiteFox | Fallow | Chamois if you.on_foot => 2.7,
            Sika if you.on_foot => 4.5,
            Swan if you.way != Way::Glide => 5.0,
            _ => return None,
        };
        let k = self.nearest(you.at)?;
        Some((k, far(self.all[k].at, you.at) < reach))
    }

    /// The one being greeted, for the first `secs` of it.
    pub fn greeting(&self, secs: f64) -> Option<&One> {
        let (k, t) = self.greeted?;
        (t < secs).then(|| &self.all[k])
    }
    pub fn is_greeted(&self) -> bool {
        self.greeted.is_some()
    }

    pub fn greeted(&mut self, k: usize) {
        self.greeted = Some((k, 0.0));
        self.nerve = 0.0;
    }

    pub fn step(&mut self, here: &Here, you: &Seen, knows: bool, asks: &mut Asks) {
        if self.all.is_empty() {
            return;
        }
        if self.aloft() {
            self.on_the_wing(here, you, knows, asks);
            return;
        }
        let dt = here.dt;
        let h = habit(self.kind);
        let near = self.nearest(you.at).unwrap_or(0);
        let away = far(self.all[near].at, you.at);
        self.since += dt;
        if let Some((_, t)) = &mut self.greeted {
            *t += dt;
            if *t > 4.5 {
                self.greeted = None;
            }
        }
        // How it wears on them: more the nearer and the quicker.
        let hears = h.hears * if knows { 0.5 } else { 1.0 };
        if away < hears && you.fuss > 0.12 {
            let k = (1.0 - away / hears).powf(0.7);
            let fuss = if knows {
                (you.fuss - 1.05).max(0.0)
            } else {
                you.fuss
            };
            self.nerve += fuss * k * 0.85 * dt;
        } else {
            self.nerve -= dt * if away < hears { 0.30 } else { 0.6 };
        }
        self.nerve = self.nerve.clamp(0.0, 1.0);
        let calm = you.still > 0.8 && away < 17.0 && self.nerve < 0.30;
        self.quiet = if calm { self.quiet + dt } else { 0.0 };
        let mood = match self.mood {
            Mood::Bolting => {
                let gone = away > h.hears * 1.3 && self.since > 3.0 || self.since > 14.0;
                let down = self.all.iter().all(|a| a.fly < 0.02);
                if gone && down {
                    self.home = self.all[near].at;
                    self.nerve = 0.0;
                    Mood::Easy
                } else {
                    Mood::Bolting
                }
            }
            _ if self.nerve >= 1.0 => Mood::Bolting,
            // (One who knows them has somewhere to show them.)
            _ if self.leads.is_some() && self.greeted.is_none() && self.nerve < 0.32 => Mood::Easy,
            _ if self.quiet > 1.4 && self.social() => Mood::Curious,
            Mood::Curious if you.still > 0.0 && self.nerve < 0.3 => Mood::Curious,
            Mood::Curious if self.greeted.is_some() && self.nerve < 0.5 => Mood::Curious,
            Mood::Wary if self.nerve > 0.12 => Mood::Wary,
            _ if self.nerve > 0.32 => Mood::Wary,
            _ => Mood::Easy,
        };
        if mood != self.mood {
            self.changed(here, you, mood, near, asks);
        }
        for k in 0..self.all.len() {
            let mut a = std::mem::take(&mut self.all[k]);
            if a.fly > 0.0 || (self.mood == Mood::Bolting && self.flies()) {
                self.fly(here, you, &h, &mut a, k);
            } else {
                self.go_about(here, you, &h, &mut a, k, near);
            }
            self.all[k] = a;
        }
        self.watched(you, near, away, dt, asks);
    }

    /// Those who come up to be greeted.
    fn social(&self) -> bool {
        !matches!(self.kind, Kind::Heron | Kind::Flamingo | Kind::Gull)
    }

    /// Those not for touching are known by being let stand near them; and
    /// what each does when it is.
    fn watched(&mut self, you: &Seen, near: usize, away: f64, dt: f64, asks: &mut Asks) {
        let (reach, long) = match self.kind {
            Kind::Heron => (15.0, 3.0),
            Kind::Flamingo => (15.0, 3.0),
            Kind::Gull => (6.0, 2.5),
            Kind::Crane => (16.0, 4.0),
            Kind::Otter => (8.0, 2.5),
            _ => return,
        };
        if away < reach && self.quiet > long && self.mood != Mood::Bolting {
            asks.known = true;
            asks.gift = self.kind == Kind::Otter;
            if self.kind == Kind::Crane && self.greeted.is_none() {
                asks.sounds.push(("crane", self.all[near].at));
                self.greeted = Some((near, -5.0));
            }
        }
        let _ = (you, dt);
    }

    fn changed(&mut self, here: &Here, you: &Seen, mood: Mood, near: usize, asks: &mut Asks) {
        use Kind::*;
        self.mood = mood;
        self.since = 0.0;
        self.turns += 1;
        let at = self.all[near].at;
        match (mood, self.kind) {
            (Mood::Wary, Marmot) => asks.sounds.push(("marmot", at)),
            (Mood::Wary, Fallow | Sika | Chamois) => asks.sounds.push(("deer", at)),
            (Mood::Wary, Crane) => asks.sounds.push(("crane", at)),
            (Mood::Bolting, Swan | Heron | Flamingo | Crane | Gull) => {
                asks.sounds.push(("wings", at));
                let own = match self.kind {
                    Heron => "heron",
                    Gull => "gull",
                    Flamingo => "flamingo",
                    Swan => "swan",
                    _ => "crane",
                };
                asks.sounds.push((own, at));
            }
            (Mood::Bolting, Fallow | Sika | Chamois) => asks.sounds.push(("hooves", at)),
            (Mood::Bolting, Marmot) => asks.sounds.push(("marmot", at)),
            (Mood::Bolting, Fox | WhiteFox) => asks.sounds.push(("fox", at)),
            _ => {}
        }
        if mood == Mood::Bolting {
            self.greeted = None;
            if self.flies() {
                self.home = self.elsewhere(here, you);
            }
            // (Not all in the same moment.)
            for a in &mut self.all {
                a.wait = 0.55 * a.seed;
                a.goes = None;
            }
        }
    }

    /// Somewhere to come down, well away.
    fn elsewhere(&self, here: &Here, you: &Seen) -> Place {
        let likes = habit(self.kind).likes;
        for k in 0..36 {
            let r = |j: u32| chance(self.seed as i32 + self.turns as i32, k * 3 + j as i32, 991);
            let a = r(0) * TAU;
            let out = 55.0 + 100.0 * r(1);
            let (x, z) = (self.home[0] + out * a.sin(), self.home[2] + out * a.cos());
            if far([x, 0.0, z], you.at) < 60.0 {
                continue;
            }
            if let Some(at) = suits(here, likes, x, z) {
                return at;
            }
        }
        self.home
    }

    /// On its feet (or afloat): what it does with itself.
    fn go_about(&mut self, here: &Here, you: &Seen, h: &Habit, a: &mut One, k: usize, near: usize) {
        use Kind::*;
        let dt = here.dt;
        a.wait -= dt;
        let to_you = toward(a.at, you.at);
        let off = far(a.at, you.at);
        let chosen = k == near && self.mood == Mood::Curious;
        let mut heading = a.heading;
        let mut speed = 0.0;
        let (mut graze, mut sit, mut dance, mut hidden) = (0.0, 0.0, 0.0, 0.0);
        let mut watch = false;
        let small = matches!(self.kind, Hare | WhiteHare | Marmot);
        match self.mood {
            Mood::Bolting => {
                if a.wait > 0.0 {
                    watch = true;
                } else if self.kind == Marmot {
                    // Down its hole, if it is let be a while.
                    hidden = 1.0;
                } else {
                    // Away, hares doubling back and forth.
                    heading = to_you + PI + 0.5 * (a.seed - 0.5);
                    if small {
                        heading += 0.75 * (self.since * 3.1 + a.seed * 9.0).sin();
                    }
                    speed = h.bolts * (0.9 + 0.2 * a.seed);
                    if off > h.hears * 1.5 {
                        speed *= 0.35;
                    }
                }
            }
            Mood::Wary => {
                watch = true;
                sit = if small { 1.0 } else { 0.0 };
            }
            Mood::Curious if chosen && self.greeted.is_none() => {
                // It comes to see, stopping on the way to think about it.
                let close = match self.kind {
                    Hare | WhiteHare | Marmot => 1.25,
                    Fox | WhiteFox | Otter => 1.5,
                    Sika => 3.0,
                    Swan => 2.8,
                    Crane => 7.0,
                    _ => 1.7,
                };
                watch = off < close + 4.0;
                let stops = (self.since * 0.7 + a.seed * 5.0).sin() > 0.62;
                if off > close && !stops {
                    heading = to_you;
                    speed = (h.ambles * 1.9).max(0.9) * ((off - close) * 0.8).clamp(0.35, 1.0);
                } else if off <= close {
                    sit = if small { 1.0 } else { 0.0 };
                    if self.kind == Sika {
                        dance = bowing(self.since, 3.4);
                    }
                }
            }
            Mood::Curious => {
                watch = a.seed > 0.4;
                graze = if watch { 0.0 } else { 1.0 };
                if let Some((g, t)) = self.greeted {
                    match self.kind {
                        // They all bow, one after another.
                        Sika => dance = bowing(t - 0.5 * a.seed, 1.8),
                        Crane => {
                            dance = (((t + 5.0) * 1.9 + a.seed * 3.0).sin() * 1.3).clamp(0.0, 1.0);
                            watch = false;
                            graze = 0.0;
                            heading += 0.9 * dt * if a.seed > 0.5 { 1.0 } else { -1.0 };
                        }
                        _ if g == k => {
                            // Nose to the hand.
                            watch = true;
                            graze = match self.kind {
                                Fallow | Chamois => 0.20 + 0.07 * (t * 5.0).sin(),
                                _ => 0.0,
                            };
                        }
                        _ => {}
                    }
                }
            }
            Mood::Easy => {
                if let Some(at) = self.leads.filter(|_| off < 70.0) {
                    // On ahead, waiting when they fall behind.
                    let there = far(a.at, at);
                    if there < 2.6 {
                        sit = 1.0;
                        watch = true;
                    } else if off < 11.0 || (off < 22.0 && a.speed > 0.4) {
                        heading = toward(a.at, at);
                        speed = (you.fuss * 5.6 + 1.4).clamp(2.4, 9.0);
                    } else {
                        watch = true;
                    }
                } else {
                    (heading, speed, graze) = self.wander(here, h, a);
                    if small && graze > 0.5 && (here.clock() * 0.21 + a.seed * 7.0).sin() > 0.7 {
                        (graze, sit) = (0.0, 1.0);
                    }
                }
            }
        }
        if watch {
            // Heads turn before the rest does.
            let by = wrap(to_you - a.heading);
            if by.abs() > 1.25 && speed == 0.0 {
                heading = to_you - by.signum() * 0.8;
            }
        }
        let look = if watch {
            wrap(to_you - a.heading).clamp(-1.35, 1.35)
        } else {
            0.0
        };
        a.look = ease(a.look, look, 5.0, dt);
        a.graze = ease(a.graze, graze, 2.6, dt);
        a.sit = ease(a.sit, if speed > 0.2 { 0.0 } else { sit }, 4.0, dt);
        a.dance = ease(a.dance, dance, 5.0, dt);
        a.hidden = ease(a.hidden, hidden, if hidden > 0.0 { 6.0 } else { 1.6 }, dt);
        a.flap = 0.0;
        let turn = if speed > 4.0 { 5.0 } else { 2.4 };
        a.speed = ease(a.speed, speed, if speed > a.speed { 3.6 } else { 3.0 }, dt);
        a.heading = wrap(
            a.heading + wrap(heading - a.heading).clamp(-2.6, 2.6) * (1.0 - (-turn * dt).exp()),
        );
        self.move_on(here, a, h);
    }

    /// Grazing: a few steps, and a while with the head down.
    fn wander(&self, here: &Here, h: &Habit, a: &mut One) -> (f64, f64, f64) {
        if let Some([x, z]) = a.goes {
            let there = [x, 0.0, z];
            if far(a.at, there) > 0.7 && a.wait > 0.0 {
                return (toward(a.at, there), h.ambles * (0.8 + 0.4 * a.seed), 0.0);
            }
            a.goes = None;
            a.wait = 3.0 + 9.0 * chance((here.clock() * 7.0) as i32, (a.seed * 1e6) as i32, 5);
        }
        if a.wait <= 0.0 {
            let r = |j: u32| chance((here.clock() * 7.0) as i32, (a.seed * 1e6) as i32, 20 + j);
            let (t, out) = (r(0) * TAU, h.apart * (1.0 + 2.4 * r(1)));
            let (x, z) = (self.home[0] + out * t.sin(), self.home[2] + out * t.cos());
            if self.footing(here, x, z).is_some() {
                a.goes = Some([x, z]);
            }
            a.wait = 12.0;
        }
        let heads_up = (here.clock() * 0.33 + a.seed * 20.0).sin() > 0.75;
        (a.heading, 0.0, if heads_up { 0.0 } else { 1.0 })
    }

    /// Along the ground the way it faces, or round what is there.
    fn move_on(&self, here: &Here, a: &mut One, h: &Habit) {
        let dt = here.dt;
        if a.speed > 0.03 {
            let ahead = 0.9 + 0.35 * a.speed;
            let free = [0.0, 0.5, -0.5, 1.0, -1.0, 1.7, -1.7, 2.6]
                .into_iter()
                .find(|t| {
                    let (s, c) = (a.heading + t).sin_cos();
                    let (x, z) = (a.at[0] + ahead * s, a.at[2] + ahead * c);
                    let climbs = |y: f64| {
                        (y - a.at[1]).abs()
                            < ahead * if h.likes == Likes::Crags { 1.3 } else { 0.8 }
                    };
                    self.footing(here, x, z).is_some_and(climbs)
                });
            match free {
                Some(t) => {
                    a.heading = wrap(a.heading + t * (1.0 - (-9.0 * dt).exp()));
                    let (s, c) = (a.heading + t).sin_cos();
                    let (x, z) = (a.at[0] + a.speed * dt * s, a.at[2] + a.speed * dt * c);
                    if self.footing(here, x, z).is_some() {
                        (a.at[0], a.at[2]) = (x, z);
                    }
                }
                None => {
                    a.speed *= 0.5;
                    a.goes = None;
                }
            }
            let long = f64::from(stride(self.kind, a.speed as f32));
            a.stride = (a.stride + a.speed * dt / long).fract();
        }
        let y = self.footing(here, a.at[0], a.at[2]);
        if let Some(y) = y.or_else(|| here.ground(a.at[0], a.at[2])) {
            let bob = if matches!(self.kind, Kind::Swan | Kind::Otter) {
                0.02 * (here.clock() * 1.7 + a.seed * 9.0).sin()
            } else {
                0.0
            };
            a.at[1] = ease(a.at[1], y + bob, 14.0, dt);
        }
        // Leaning with the ground, if it goes on four feet.
        let pitch = if self.flies() || self.kind == Kind::Otter {
            0.0
        } else {
            let l = 0.45 * a.size;
            let (s, c) = a.heading.sin_cos();
            let g = |k: f64| here.ground(a.at[0] + k * l * s, a.at[2] + k * l * c);
            g(1.0)
                .zip(g(-1.0))
                .map_or(0.0, |(f, b)| ((f - b) / (2.0 * l)).atan())
        };
        a.pitch = ease(a.pitch, pitch.clamp(-0.6, 0.6), 7.0, dt);
        a.roll = ease(a.roll, 0.0, 6.0, dt);
    }

    /// Up, away and down again somewhere else.
    fn fly(&mut self, here: &Here, you: &Seen, h: &Habit, a: &mut One, k: usize) {
        let dt = here.dt;
        a.wait -= dt;
        a.graze = ease(a.graze, 0.0, 6.0, dt);
        (a.look, a.dance) = (ease(a.look, 0.0, 5.0, dt), ease(a.dance, 0.0, 6.0, dt));
        if a.wait > 0.0 && a.fly == 0.0 {
            return;
        }
        // Each to its own place about the new home.
        let place = f64::from(k as u32);
        let (s, c) = (place * 2.4).sin_cos();
        let out = h.apart * place.sqrt();
        let to = [self.home[0] + out * s, self.home[1], self.home[2] + out * c];
        let left = far(a.at, to);
        let floor = here.ground(a.at[0], a.at[2]).unwrap_or(a.at[1]);
        let floor = floor.max(here.water().unwrap_or(floor));
        let settling = left < 26.0 && self.since > 3.0;
        let mut heading = if self.since < 1.6 {
            toward(you.at, a.at) + 0.5 * (a.seed - 0.5)
        } else {
            toward(a.at, to)
        };
        // (Round again, if it comes in too high.)
        if settling && a.at[1] - floor > left * 0.7 + 2.0 {
            heading += 1.2;
        }
        let by = wrap(heading - a.heading);
        let rate = if settling { 3.2 } else { 1.5 };
        let turn = (by * rate).clamp(-1.7, 1.7);
        a.heading = wrap(a.heading + turn * dt);
        a.roll = ease(a.roll, (turn * 0.5).clamp(-0.7, 0.7), 4.0, dt);
        let high = if settling {
            (left * 0.35).min(9.0)
        } else {
            9.0 + 5.0 * a.seed
        };
        let climb = (floor + high - a.at[1]).clamp(-2.6, 3.8);
        a.up = ease(a.up, climb, 2.0, dt);
        let speed = if settling {
            (h.bolts * 0.4).max(left * 0.35).min(h.bolts)
        } else {
            h.bolts
        };
        a.speed = ease(a.speed, speed, 1.6, dt);
        let (s, c) = a.heading.sin_cos();
        a.at[0] += a.speed * dt * s;
        a.at[2] += a.speed * dt * c;
        a.at[1] = (a.at[1] + a.up * dt).max(floor);
        a.pitch = ease(a.pitch, (a.up * 0.07).clamp(-0.2, 0.35), 4.0, dt);
        let flap = if a.up > 0.4 {
            1.0
        } else if settling {
            0.85
        } else {
            0.7
        };
        a.flap = ease(a.flap, flap, 3.0, dt);
        a.beat = (a.beat + dt * f64::from(beats(self.kind)) * (0.9 + 0.2 * a.seed)).fract();
        let landed = settling && left < 1.6 && a.at[1] - floor < 0.5;
        if landed {
            a.fly = 0.0;
            (a.speed, a.up, a.at[1]) = (0.0, 0.0, floor);
            a.pitch = 0.0;
            a.wait = 2.0;
        } else {
            a.fly = ease(a.fly, 1.02, 6.0, dt).min(1.0);
        }
    }

    /// An owl over the grass, or an eagle where the air goes up.
    fn on_the_wing(&mut self, here: &Here, you: &Seen, knows: bool, asks: &mut Asks) {
        let dt = here.dt;
        self.since += dt;
        let eagle = self.kind == Kind::Eagle;
        let a = &mut self.all[0];
        let t = self.since + a.seed * 100.0;
        // Where it would be: an eagle round and round, high up; an owl to and
        // fro over the field, and over whoever stands still in it.
        let ground = here
            .ground(self.home[0], self.home[2])
            .unwrap_or(self.home[1]);
        self.home[1] = ground;
        let (goal, high) = if eagle {
            let w = t * 0.36;
            let r = 21.0 + 4.0 * (t * 0.11).sin();
            (
                [self.home[0] + r * w.sin(), 0.0, self.home[2] + r * w.cos()],
                40.0 + 13.0 * (t * 0.07).sin(),
            )
        } else {
            let to = [
                self.home[0] + 34.0 * (t * 0.21).sin(),
                0.0,
                self.home[2] + 22.0 * (t * 0.37).sin(),
            ];
            let by = you.still > 2.0 && far(self.home, you.at) < 60.0;
            if by {
                let w = t * 0.55;
                (
                    [you.at[0] + 6.0 * w.sin(), 0.0, you.at[2] + 6.0 * w.cos()],
                    2.7,
                )
            } else {
                (to, 2.4 + 0.8 * (t * 0.5).sin())
            }
        };
        let by = wrap(toward(a.at, goal) - a.heading);
        let turn = (by * 1.6).clamp(-1.3, 1.3);
        a.heading = wrap(a.heading + turn * dt);
        a.roll = ease(
            a.roll,
            (turn * if eagle { 0.7 } else { 0.55 }).clamp(-0.75, 0.75),
            3.0,
            dt,
        );
        let speed = habit(self.kind).ambles;
        a.speed = ease(
            a.speed,
            speed * (0.75 + 0.05 * far(a.at, goal)).clamp(0.6, 1.3),
            1.5,
            dt,
        );
        let (s, c) = a.heading.sin_cos();
        a.at[0] += a.speed * dt * s;
        a.at[2] += a.speed * dt * c;
        let floor = |k: f64| {
            let g = here
                .ground(a.at[0] + k * s, a.at[2] + k * c)
                .unwrap_or(ground);
            g.max(here.water().unwrap_or(g))
        };
        // (Over what is ahead, too.)
        let base = if eagle {
            ground
        } else {
            floor(0.0).max(floor(7.0))
        };
        let climb = ((base + high - a.at[1]) * 0.9).clamp(-3.0, 4.0);
        a.up = ease(a.up, climb, 2.0, dt);
        a.at[1] = (a.at[1] + a.up * dt).max(floor(0.0) + 0.8);
        a.pitch = ease(a.pitch, (a.up * 0.06).clamp(-0.2, 0.25), 3.0, dt);
        // Eagles hold their wings out; owls beat a few times and glide.
        let flap = if eagle {
            if (t * 0.23).sin() > 0.93 {
                0.7
            } else {
                0.0
            }
        } else if (t * 1.1).sin() > -0.2 {
            0.75
        } else {
            0.05
        };
        a.flap = ease(a.flap, flap, 3.0, dt);
        a.beat = (a.beat + dt * f64::from(beats(self.kind))).fract();
        a.fly = 1.0;
        let (off, up) = (far(a.at, you.at), (a.at[1] - you.at[1]).abs());
        let met = if eagle {
            you.way == Way::Glide && off < 26.0 && up < 16.0
        } else {
            you.still > 3.0 && off < 9.0
        };
        if met && !knows {
            asks.known = true;
        }
        let calls = if eagle { 21.0 } else { 17.0 };
        if (self.since / calls).fract() < dt / calls && (eagle || dark(here)) {
            asks.sounds
                .push((if eagle { "eagle" } else { "owl" }, a.at));
        }
    }
}

/// A bow, `t` seconds in, every `each` seconds.
fn bowing(t: f64, each: f64) -> f64 {
    if t < 0.0 {
        return 0.0;
    }
    let k = (t % each) / each;
    if k < 0.45 {
        1.0
    } else {
        0.0
    }
}
