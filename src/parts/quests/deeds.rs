//! Kinds of errand that are more than going somewhere: following something
//! that leads the way, finding by ear, walking with someone, and talking to
//! boats with a lamp. What each asks for is in `story.rs`; here is how they
//! go.

use super::places::{clear_spot, far};
use super::story::{Beast, Boat};
use super::{ease, wrap, Put, Stage, Stander};
use crate::game::{Here, Way};
use crate::gfx::roam::survey::Place;
use std::f64::consts::{PI, TAU};

// --- following --------------------------------------------------------------

/// Something that flits ahead from perch to perch, and waits.
#[derive(Default)]
pub struct Guide {
    pub at: Place,
    pub heading: f64,
    /// The way it is on: from where, and how far along, 0 to 1.
    from: Place,
    pub along: f64,
    /// Which perch it is on, or on its way to.
    pub perch: usize,
    /// Seconds it stays put for, having been hurried.
    pub shy: f64,
    pub out: bool,
}

/// How a beast goes: metres a second, how high between perches, and how
/// near someone comes before it is off again.
fn goes(beast: Beast) -> (f64, f64, f64) {
    match beast {
        Beast::Jackdaw => (13.0, 5.0, 8.0),
        Beast::Moth => (4.6, 0.7, 4.2),
    }
}

/// Faster than this is running.
const RUNS: f64 = 6.6;

/// Its way from perch to perch: dry, level, and not doubling back.
pub fn path(here: &Here, from: Place, hops: usize, gap: f64, seed: f64) -> Option<Vec<Put>> {
    here.ground(from[0], from[2])?;
    let mut best: (f64, Vec<Place>) = (f64::MIN, Vec::new());
    for turn in 0..16 {
        let mut a = seed + f64::from(turn) * TAU / 16.0;
        let start = clear_spot(
            here,
            from[0] + 13.0 * a.sin(),
            from[2] + 13.0 * a.cos(),
            0.0,
        );
        let Some(start) = start else { continue };
        let (mut all, mut worth) = (vec![start], 0.0);
        for k in 1..hops {
            a += 0.62 * (seed * 7.0 + k as f64 * 2.4 + f64::from(turn)).sin();
            let last = all[k - 1];
            let to = [last[0] + gap * a.sin(), last[2] + gap * a.cos()];
            let Some(at) = clear_spot(here, to[0], to[1], 0.0) else {
                worth -= 60.0;
                break;
            };
            // (Little climbing, and not far from where it was meant to be.)
            worth += 6.0 - (at[1] - last[1]).abs() - (at[0] - to[0]).hypot(at[2] - to[1]);
            if here.water().is_some_and(|w| at[1] < w + 0.3) {
                worth -= 40.0;
            }
            all.push(at);
        }
        if all.len() == hops && worth > best.0 {
            best = (worth, all);
        }
    }
    let firm = |at| Put {
        firm: true,
        ..Put::at(at)
    };
    (!best.1.is_empty()).then(|| best.1.into_iter().map(firm).collect())
}

impl Guide {
    /// On perch `k` of `all`, to begin with.
    pub fn new(all: &[Put], k: usize) -> Guide {
        let at = all[k.min(all.len() - 1)].at;
        Guide {
            at,
            from: at,
            along: 1.0,
            perch: k.min(all.len() - 1),
            ..Guide::default()
        }
    }

    /// A frame of it. Whether it has just been caught up with on its perch.
    pub fn step(&mut self, here: &mut Here, beast: Beast, all: &[Put]) -> bool {
        let (speed, high, near) = goes(beast);
        let (dt, you, away) = (here.dt, here.at(), here.away(self.at));
        let level = (you[1] - self.at[1]).abs() < 12.0;
        let hurried = here.speed() > RUNS || here.way() != Way::Foot;
        let shy = beast == Beast::Moth;
        // One is not to be run at.
        if shy && hurried && away < 13.0 {
            if !self.out {
                self.out = true;
                here.sound("moth");
            }
            self.shy = 1.6;
        }
        self.shy = (self.shy - dt).max(0.0);
        self.out &= self.shy > 0.0;
        let to = all[self.perch].at;
        if self.along < 1.0 {
            // (It waits in the air for whoever is slow.)
            let keeps = if shy && (away > 15.0 || self.out) {
                0.0
            } else {
                1.0
            };
            self.along += keeps * speed * dt / far(self.from, to).max(1.0);
            let k = self.along.min(1.0);
            let ease = k * k * (3.0 - 2.0 * k);
            let up = high * (PI * k).sin();
            self.at = std::array::from_fn(|i| self.from[i] + (to[i] - self.from[i]) * ease);
            self.at[1] += up;
            let want = (to[0] - self.from[0]).atan2(to[2] - self.from[2]);
            self.heading += wrap(want - self.heading) * (1.0 - (-6.0 * dt).exp());
            return false;
        }
        self.at = to;
        let near = if here.way() == Way::Foot {
            near
        } else {
            near + 6.0
        };
        away < near && level && !self.out && here.way() != Way::Glide
    }

    /// Off to the next perch, if there is one.
    pub fn off(&mut self, all: &[Put]) {
        if self.perch + 1 < all.len() {
            self.perch += 1;
            self.from = self.at;
            self.along = 0.0;
        }
    }
}

// --- by ear -----------------------------------------------------------------

/// The last that was heard of something hidden.
#[derive(Default)]
pub struct Heard {
    /// What rang, and when; the rings still going out from it.
    pub rings: Vec<(usize, f64)>,
    /// In words, for whoever plays with the sound off.
    pub words: String,
}

/// How far off a bell is heard (m).
const HEARD: f64 = 105.0;

impl Heard {
    /// Let those not found yet ring in the wind, each in its own time.
    pub fn step(&mut self, here: &mut Here, all: &[Put], got: u32) {
        let now = here.clock();
        self.rings.retain(|r| now - r.1 < 1.8);
        for (k, p) in all.iter().enumerate().filter(|(k, _)| got >> k & 1 == 0) {
            let every = 3.1 + 0.57 * k as f64;
            let turn = |t: f64| ((t + 1.3 * k as f64) / every).floor();
            let away = here.away(p.at);
            if turn(now) == turn(now - here.dt) || away > HEARD {
                continue;
            }
            self.rings.push((k, now));
            let you = here.at();
            let side = wrap((p.at[0] - you[0]).atan2(p.at[2] - you[2]) - here.looking());
            let loud = (9.0 * (1.0 - away / HEARD).powf(1.4))
                .ceil()
                .clamp(1.0, 9.0);
            let pan = (4.0 + 4.0 * side.sin()).round();
            here.sound(&format!("cowbell-{k}-{loud}-{pan}"));
            // (Only the nearest is put into words.)
            let nearest = all.iter().enumerate();
            let nearest = nearest
                .filter(|(k, _)| got >> k & 1 == 0)
                .map(|(_, p)| here.away(p.at))
                .fold(f64::MAX, f64::min);
            if away <= nearest + 0.1 {
                let near = match away {
                    d if d < 14.0 => "right beside you",
                    d if d < 32.0 => "close by",
                    d if d < 62.0 => "not far",
                    _ => "faint",
                };
                self.words = format!("A bell, {near}, {}.", way_to(side));
            }
        }
        let nearest = (all.iter().enumerate())
            .filter(|(k, _)| got >> k & 1 == 0)
            .map(|(_, p)| here.away(p.at))
            .fold(f64::MAX, f64::min);
        if nearest > HEARD + 6.0 {
            self.words.clear();
        }
    }
}

/// Which way something is, as it would be said.
fn way_to(side: f64) -> &'static str {
    match side {
        a if a.abs() < 0.5 => "straight ahead",
        a if a.abs() > 2.5 => "behind you",
        a if a.abs() < 1.1 && a > 0.0 => "ahead, to the right",
        a if a.abs() < 1.1 => "ahead, to the left",
        a if a > 0.0 => "to your right",
        _ => "to your left",
    }
}

// --- walking with someone ---------------------------------------------------

/// Someone who comes along, stepping where you stepped.
#[derive(Default)]
pub struct Along {
    trail: Vec<Place>,
    /// Where they set out from.
    from: Option<Place>,
    pub left: bool,
    called: f64,
    /// How many of their lines were said, and when the last was.
    said: usize,
    spoke: f64,
}

impl Along {
    /// A frame of it. Whether they are there.
    pub fn step(
        &mut self,
        here: &mut Here,
        f: &mut Stander,
        to: (Place, f64),
        name: &str,
        lines: &[&str],
    ) -> bool {
        let (dt, you, now) = (here.dt, here.at(), here.clock());
        let from = *self.from.get_or_insert(f.at);
        let away = here.away(f.at);
        if here.on_ground() && self.trail.last().is_none_or(|l| far(*l, you) > 0.9) {
            self.trail.push(you);
        }
        if away < 3.0 {
            // (No need to go round by every step.)
            let n = self.trail.len().saturating_sub(2);
            self.trail.drain(..n);
        }
        if self.left {
            if away < 7.0 {
                self.left = false;
                self.trail.clear();
                here.sound("note");
            }
        } else if away > 34.0 || self.trail.len() > 60 {
            self.left = true;
            self.trail.clear();
        }
        if self.left && now - self.called > 14.0 && away < 160.0 {
            self.called = now;
            let line = if (now as u64).is_multiple_of(2) {
                "Hey. I'm over here. I'm not lost, you are."
            } else {
                "I'll just wait here, then. In case you wanted somebody."
            };
            here.say(Some(name), line);
        }
        let goal = self
            .trail
            .first()
            .copied()
            .filter(|_| !self.left && away > 2.1);
        let want = match goal {
            Some(_) => (away * 1.5).clamp(1.5, 7.4),
            None => 0.0,
        };
        f.speed = ease(f.speed, want, 6.0, dt);
        if let Some(to) = goal {
            let d = far(f.at, to);
            let by = (f.speed * dt).min(d);
            if d > 0.05 {
                let way = [(to[0] - f.at[0]) / d, (to[2] - f.at[2]) / d];
                f.at = here.grounded([f.at[0] + by * way[0], f.at[1], f.at[2] + by * way[1]]);
                let turn = wrap(way[0].atan2(way[1]) - f.heading);
                f.heading += turn * (1.0 - (-9.0 * dt).exp());
            }
            if d - by < 0.45 {
                self.trail.remove(0);
            }
            // (Short legs.)
            f.gait += by / 1.05;
        }
        // What they have to say, spread along the way.
        let whole = far(from, to.0).max(20.0);
        let along = 1.0 - far(f.at, to.0) / whole;
        let due = (0.9 * (self.said as f64 + 0.2) / lines.len() as f64).min(0.8);
        if self.said < lines.len() && along > due && now - self.spoke > 5.5 && !self.left {
            here.say(Some(name), lines[self.said]);
            self.said += 1;
            self.spoke = now;
        }
        // (They are heard out first.)
        let told = self.said >= lines.len() && now - self.spoke > 3.5;
        told && far(f.at, to.0) < to.1 + 5.0 && away < 12.0
    }
}

// --- talking to boats -------------------------------------------------------

/// How far a talk by lamp has come with the boat whose turn it is.
#[derive(Clone, Copy, Default, PartialEq)]
enum Turn {
    /// The lamp is not in hand.
    #[default]
    Away,
    /// The boat flashes: seconds of it.
    Theirs(f64),
    /// You do: seconds since the last flash ended.
    Yours(f64),
    /// It has understood.
    Thanks(f64),
}

#[derive(Default)]
pub struct Signals {
    turn: Turn,
    /// What was flashed so far: long ones are true.
    marks: Vec<bool>,
    /// Seconds the lamp has been lit for.
    down: Option<f64>,
    missed: u32,
    eye: Option<Place>,
    /// Where the boats lie.
    pub boats: Vec<Place>,
    /// Which of them shows a light now.
    pub shows: Option<usize>,
}

const SHORT: f64 = 0.28;
const LONG: f64 = 0.95;
const DARK: f64 = 0.42;
/// A flash held for longer than this is a long one.
const SPLIT: f64 = 0.45;

/// How far the lighthouse's wall is from its middle.
const TOWER: f64 = 4.9;

/// Whether a boat's light is lit `t` seconds into what it says, and whether
/// it has said it all.
fn flashing(says: &[bool], t: f64) -> (bool, bool) {
    let mut at = 0.9;
    for long in says {
        let on = if *long { LONG } else { SHORT };
        if t < at {
            return (false, false);
        }
        if t < at + on {
            return (true, false);
        }
        at += on + DARK;
    }
    (false, t > at + 0.1)
}

fn spelt(says: &[bool]) -> String {
    let all = says.iter().map(|l| if *l { "long" } else { "short" });
    all.collect::<Vec<_>>().join(", ")
}

impl Signals {
    pub fn busy(&self) -> bool {
        self.turn != Turn::Away
    }

    /// Out at sea, side by side, where they are seen from here: over deep
    /// water, with no hill nor the lighthouse in between.
    fn lie(here: &Here, from: Place, n: usize) -> Vec<Place> {
        let (you, sea) = (here.at(), here.water().unwrap_or(0.0));
        let eye = you[1] + 1.9;
        let at = |a: f64, r: f64| [you[0] + r * a.sin(), sea, you[2] + r * a.cos()];
        let seen = |a: f64, r: f64| {
            let to = at(a, r);
            let deep = here.ground(to[0], to[2]).is_none_or(|g| g < sea - 1.0);
            deep && (1..24).all(|k| {
                let k = f64::from(k) / 24.0;
                let p = at(a, r * k);
                let line = eye + (sea + 0.4 - eye) * k;
                here.ground(p[0], p[2]).is_none_or(|g| g + 0.9 < line)
                    && !here.blocked([p[0], line - 0.8, p[2]])
            })
        };
        let place = |a: f64| {
            [115.0, 140.0, 170.0, 205.0, 240.0, 280.0, 320.0]
                .into_iter()
                .find(|r| seen(a, *r))
        };
        let spread = |k: usize| 0.17 * (k as f64 - 0.5 * (n as f64 - 1.0));
        let mut best = (f64::MIN, 0.0);
        for k in 0..60 {
            let a = f64::from(k) * TAU / 60.0;
            let mut worth = 0.0;
            for k in 0..n {
                worth += place(a + spread(k)).map_or(0.0, |r| 2.0 - r / 400.0);
            }
            let near = |r: f64| {
                let [x, _, z] = at(a, r);
                here.wall([x, eye, z])
            };
            let tower = |r: f64| far(at(a, r), from) < TOWER;
            // (Room behind them to look from, and nothing built before them.)
            if (1..26).any(|r| near(f64::from(r)) || tower(f64::from(r))) {
                worth -= 8.0;
            }
            if near(-2.7) || tower(-2.7) {
                worth -= 1.5;
            }
            if worth > best.0 {
                best = (worth, a);
            }
        }
        (0..n)
            .map(|k| {
                let a = best.1 + spread(k);
                at(a, place(a).unwrap_or(150.0))
            })
            .collect()
    }

    /// A frame of it, with `got` boats answered. Whether another has been.
    pub fn step(&mut self, here: &mut Here, s: &Stage, all: &[Boat], got: usize) -> bool {
        self.shows = None;
        let p = s.puts[0].at;
        let Some(boat) = all.get(got) else {
            return false;
        };
        if self.turn == Turn::Away {
            self.eye = None;
            let there = here.away(p) < s.reach && here.way() == Way::Foot;
            if there && here.offer("[E] Take the lamp and turn it to the sea") {
                self.boats = Signals::lie(here, p, all.len());
                self.begin(here, boat);
                here.say(
                    None,
                    "[Q] A tap is a short flash. Held down, it is a long one.",
                );
            }
            return false;
        }
        here.hold();
        here.hold_out();
        here.tool("Lamp");
        if here.answer() {
            self.turn = Turn::Away;
            return false;
        }
        // Past the shoulder, to the boat.
        let (you, to, dt) = (here.at(), self.boats[got], here.dt);
        let a = (to[0] - you[0]).atan2(to[2] - you[2]);
        here.face(a);
        let behind = |r: f64| {
            [
                you[0] - r * a.sin() + 0.4 * r * a.cos(),
                you[1] + 2.1,
                you[2] - r * a.cos() - 0.4 * r * a.sin(),
            ]
        };
        let best = [2.6, 1.7, 0.9].map(behind);
        let best =
            *(best.iter().find(|q| !here.wall(**q) && far(**q, p) > TOWER)).unwrap_or(&best[2]);
        let from = self.eye.unwrap_or(here.eye());
        let eye: Place = std::array::from_fn(|k| ease(from[k], best[k], 4.0, dt));
        self.eye = Some(eye);
        let ahead = |k: usize| eye[k] + (to[k] - eye[k]) * 0.4;
        here.watch(eye, [ahead(0), ahead(1) + 1.2, ahead(2)]);

        // The lamp itself.
        let on = here.using();
        let was = self.down;
        self.down = on.then(|| was.unwrap_or(0.0) + dt);
        if on && was.is_none() {
            here.sound("shutter");
        }
        match self.turn {
            Turn::Away => {}
            Turn::Theirs(t) => {
                let (lit, over) = flashing(boat.says, t);
                let before = flashing(boat.says, t - dt).0;
                if lit {
                    self.shows = Some(got);
                    if !before {
                        here.sound("farlight");
                    }
                }
                self.turn = if over {
                    self.marks.clear();
                    Turn::Yours(0.0)
                } else {
                    Turn::Theirs(t + dt)
                };
            }
            Turn::Yours(t) => {
                if let (Some(held), None) = (was, self.down) {
                    self.marks.push(held > SPLIT);
                    self.turn = Turn::Yours(0.0);
                } else if self.down.is_some() {
                    self.turn = Turn::Yours(0.0);
                } else {
                    self.turn = Turn::Yours(t + dt);
                }
                let n = self.marks.len();
                let wrong = self.marks[..] != boat.says[..n.min(boat.says.len())];
                if wrong || (n > 0 && t > 2.6) {
                    self.missed += 1;
                    here.sound("dull");
                    self.turn = Turn::Theirs(-0.8);
                    self.marks.clear();
                } else if n == boat.says.len() {
                    self.missed = 0;
                    here.sound("glint");
                    self.turn = Turn::Thanks(0.0);
                } else if n == 0 && t > 7.0 {
                    self.turn = Turn::Theirs(0.0);
                }
            }
            Turn::Thanks(t) => {
                // (All of it, very fast.)
                if t < 1.4 && (t * 7.0).fract() < 0.5 {
                    self.shows = Some(got);
                }
                self.turn = Turn::Thanks(t + dt);
                if t > 2.2 {
                    match all.get(got + 1) {
                        Some(next) => self.begin(here, next),
                        None => self.turn = Turn::Away,
                    }
                    return true;
                }
            }
        }
        false
    }

    fn begin(&mut self, here: &mut Here, boat: &Boat) {
        self.turn = Turn::Theirs(-1.4);
        self.marks.clear();
        self.missed = 0;
        here.say(Some("Captain Nerys Oake"), boat.means);
    }

    /// Whether your own lamp is lit.
    pub fn lit(&self) -> bool {
        self.busy() && self.down.is_some()
    }

    /// What to do now, in words.
    pub fn words(&self, boat: Option<&Boat>) -> Option<String> {
        let boat = boat?;
        Some(match self.turn {
            Turn::Away => return None,
            Turn::Theirs(_) if self.missed > 0 => {
                format!("{} says it again: {}.", boat.name, spelt(boat.says))
            }
            Turn::Theirs(_) => format!("{} is flashing. Watch.", boat.name),
            Turn::Yours(_) if !self.marks.is_empty() => format!("You: {}...", spelt(&self.marks)),
            Turn::Yours(_) if self.missed > 0 => {
                format!("Now you, the same: {}.", spelt(boat.says))
            }
            Turn::Yours(_) => "Now you, the same. Tap for short, hold for long.".into(),
            Turn::Thanks(_) => format!("{} has understood.", boat.name),
        })
    }
}
