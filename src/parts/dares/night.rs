//! The great one that comes for each land when its last beacon is lit. Light
//! the lamps that stand round it and the dark it is wrapped in tears; then
//! the light it has taken can be thrown back out of it. Three times over,
//! each harder, and it is day.

use super::dark::*;
use super::shades::{Kind, Shades};
use std::f64::consts::TAU;

/// What each of them is called, and what is said of it.
pub const NAMES: [(&str, &str); 6] = [
    (
        "Old Murk",
        "It stood in the Vale's fields so long that the dark moved in.",
    ),
    (
        "The Drowned Bell",
        "It rang for the lights to go out, and has not been told to stop.",
    ),
    (
        "The Lost Herder",
        "It went up after one sheep, and has been calling them in ever since.",
    ),
    (
        "The Wrecker",
        "One false light on a cliff, and the true ones were never trusted again.",
    ),
    (
        "The Paper Moth",
        "It loved the lanterns so much that it took them all.",
    ),
    (
        "The Long Night",
        "There is no harm in it. It has forgotten that it has to end.",
    ),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Attack {
    /// Rings of dark along the ground, one after another.
    Toll,
    /// A spread of thrown dark.
    Fan,
    /// Hands under your feet, again and again.
    Grasp,
    /// Shades called up.
    Call,
    /// One of the lamps put out, unless it is stopped with a flare.
    Snuff,
    /// Old Murk's: crows, that go round once and stoop.
    Crows,
    /// The Drowned Bell's: goes under, and comes up by you.
    Dive,
    /// The Lost Herder's: a dark flock, driven across the ground.
    Flock,
    /// The Wrecker's: its false light, swung round low.
    Ray,
    /// The Paper Moth's: over you to the far side, and what falls from it.
    Flight,
    /// The Long Night's: the dark closes in, and only a lamp keeps it off.
    Dusk,
}

impl Attack {
    /// What it is announced by, and explained as the first time.
    fn call(self) -> (&'static str, &'static str) {
        match self {
            Attack::Crows => ("sound:crows", "way:crows"),
            Attack::Dive => ("sound:well", "way:dive"),
            Attack::Flock => ("sound:flock", "way:flock"),
            Attack::Ray => ("sound:horn", "way:ray"),
            Attack::Flight => ("sound:flutter", "way:flight"),
            Attack::Dusk => ("sound:dusk", "way:dusk"),
            _ => ("sound:groan", ""),
        }
    }
}

/// How a land's great one fights.
struct Ways {
    attacks: &'static [Attack],
    hp: f64,
    /// Seconds between blows, and how long it rears up before one.
    rest: f64,
    wind: f64,
    tolls: usize,
    bolts: usize,
    grasps: usize,
    calls: (Kind, usize),
    hurt: f64,
}

fn ways(land: usize) -> Ways {
    use Attack::*;
    let w = |attacks, hp, rest, wind, tolls, bolts, grasps, calls, hurt| Ways {
        attacks,
        hp,
        rest,
        wind,
        tolls,
        bolts,
        grasps,
        calls,
        hurt,
    };
    match land {
        0 => w(
            &[Toll, Crows, Grasp, Crows],
            85.0,
            3.6,
            1.5,
            1,
            3,
            1,
            (Kind::Moth, 2),
            13.0,
        ),
        1 => w(
            &[Toll, Dive, Fan, Toll, Dive],
            115.0,
            3.2,
            1.4,
            3,
            3,
            1,
            (Kind::Moth, 3),
            15.0,
        ),
        2 => w(
            &[Flock, Grasp, Fan, Flock, Toll],
            150.0,
            3.0,
            1.3,
            1,
            5,
            4,
            (Kind::Shade, 1),
            17.0,
        ),
        3 => w(
            &[Ray, Fan, Snuff, Ray, Call, Toll],
            185.0,
            2.8,
            1.2,
            2,
            5,
            2,
            (Kind::Shade, 2),
            19.0,
        ),
        4 => w(
            &[Flight, Fan, Call, Flight, Snuff, Grasp],
            225.0,
            2.6,
            1.15,
            2,
            7,
            3,
            (Kind::Paper, 2),
            21.0,
        ),
        _ => w(
            &[Toll, Fan, Dusk, Snuff, Grasp, Dusk, Call],
            270.0,
            2.3,
            1.05,
            3,
            7,
            4,
            (Kind::Shade, 2),
            23.0,
        ),
    }
}

pub const PHASES: usize = 3;
/// How far from the middle of its ground the lamps stand.
pub const RING: f64 = 17.0;
/// How long it stays down once every lamp burns (s).
const DOWN: f64 = 9.0;
/// How far from the middle you may go before it lets you be.
const EDGE: f64 = 46.0;
/// How long the bell is under, and the moth in the air (s).
const UNDER: f64 = 2.3;
const ALOFT: f64 = 2.6;

/// Where the lamps of a land's last fight stand.
pub fn lamps(land: usize, middle: Place, ground: &dyn Fn(f64, f64) -> f64) -> Vec<Place> {
    let n = [3, 4, 4, 5, 5, 6][land.min(5)];
    (0..n)
        .map(|k| {
            let a = (k as f64 + 0.5) / n as f64 * TAU;
            let (x, z) = (middle[0] + RING * a.sin(), middle[2] + RING * a.cos());
            [x, ground(x, z), z]
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    Rise(f64),
    Stalk,
    Wind(Attack, f64, usize),
    Down(f64),
    /// Under the ground, or over it: seconds since, from where, to where.
    Under(f64, Place, Place),
    Aloft(f64, Place, Place),
    /// Its last: seconds since.
    End(f64),
}

pub struct Fight {
    land: usize,
    middle: Place,
    pub at: Place,
    pub heading: f64,
    pub lamps: Vec<(Place, bool)>,
    /// How brightly each burns (it takes a moment).
    pub burning: Vec<f64>,
    /// How long the beam has been on each still out.
    warmed: Vec<f64>,
    pub phase: usize,
    hp: f64,
    full: f64,
    pub shroud: f64,
    pub there: f64,
    pub rear: f64,
    pub burnt: f64,
    pub down: f64,
    /// How high over the ground it is.
    pub high: f64,
    mood: Mood,
    wait: f64,
    next: usize,
    away: f64,
    dice: Dice,
}

/// How a fight stands after a step.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stands {
    On,
    /// They went off and left it.
    Left,
    Won,
}

impl Fight {
    pub fn new(land: usize, middle: Place, ground: &dyn Fn(f64, f64) -> f64) -> Fight {
        let hp = ways(land).hp;
        let lamps = lamps(land, middle, ground);
        Fight {
            land,
            middle,
            at: middle,
            heading: 0.0,
            burning: vec![0.0; lamps.len()],
            warmed: vec![0.0; lamps.len()],
            lamps: lamps.into_iter().map(|p| (p, false)).collect(),
            phase: 0,
            hp,
            full: hp,
            shroud: 1.0,
            there: 0.0,
            rear: 0.0,
            burnt: 0.0,
            down: 0.0,
            high: 0.0,
            mood: Mood::Rise(0.0),
            wait: 2.0,
            next: 0,
            away: 0.0,
            dice: Dice::default(),
        }
    }

    /// How much is left of it, all three times over (0 to 1).
    pub fn left(&self) -> f64 {
        let whole = (PHASES - self.phase.min(PHASES)) as f64 - 1.0 + self.hp / self.full;
        (whole / PHASES as f64).clamp(0.0, 1.0)
    }

    pub fn heart(&self) -> f64 {
        (self.hp / self.full).clamp(0.0, 1.0)
    }

    pub fn ending(&self) -> Option<f64> {
        match self.mood {
            Mood::End(t) => Some(t),
            _ => None,
        }
    }

    /// What the beam should bend to: its bare heart, or a lamp still out.
    pub fn mark(&self, here: &Now) -> Option<Place> {
        let off = |p: Place| wrap(toward(here.at, p) - here.view).abs();
        if self.shroud < 0.5 {
            return (off(self.at) < 0.8).then_some(self.at);
        }
        let near = |p: &Place| flat(*p, here.at) < here.power.throw && off(*p) < 0.3;
        let lamps = self.lamps.iter().filter(|l| !l.1).map(|l| l.0);
        lamps
            .filter(near)
            .min_by(|a, b| off(*a).total_cmp(&off(*b)))
    }

    /// The lamp within reach that is out.
    pub fn lamp_by(&self, p: Place) -> Option<usize> {
        self.lamps
            .iter()
            .position(|(q, lit)| !lit && flat(*q, p) < 2.7)
    }

    /// The dark is closing in: the burning lamp to make for.
    pub fn shelter(&self, shades: &Shades, p: Place) -> Option<Place> {
        let dusk = |h: &Hazard| matches!(h, Hazard::Dusk { spent: false, .. });
        let coming = matches!(self.mood, Mood::Wind(Attack::Dusk, ..));
        if !coming && !shades.hazards.0.iter().any(dusk) {
            return None;
        }
        let lit = self.lamps.iter().filter(|l| l.1).map(|l| l.0);
        lit.min_by(|a, b| flat(*a, p).total_cmp(&flat(*b, p)))
    }

    fn kindle(&mut self, k: usize, out: &mut Out) {
        self.lamps[k].1 = true;
        out.mend += 18.0;
        let n = self.lamps.iter().filter(|l| l.1).count();
        out.say(format!("lamp:{n}:{}", self.lamps.len()));
        out.say(format!("sound:ring{n}"));
    }

    pub fn step(
        &mut self,
        here: &Now,
        lantern: &Lantern,
        shades: &mut Shades,
        act: bool,
        out: &mut Out,
        dt: f64,
    ) -> Stands {
        let w = ways(self.land);
        let you = here.at;
        // (It hurries as it is worn down.)
        let quick = 1.0 + 0.17 * self.phase as f64;
        self.burnt = ease(self.burnt, 0.0, 3.0, dt);
        for (b, l) in self.burning.iter_mut().zip(&self.lamps) {
            *b = ease(*b, if l.1 { 1.0 } else { 0.0 }, 4.0, dt);
        }
        if let Mood::End(t) = self.mood {
            self.mood = Mood::End(t + dt);
            self.burnt = 1.0;
            self.rear = ease(self.rear, 1.0, 1.0, dt);
            self.there = ease(self.there, 0.0, if t > 1.8 { 1.5 } else { 0.0 }, dt);
            return if t > 5.0 { Stands::Won } else { Stands::On };
        }
        // Lamps: by hand, or with the beam held on them from further off.
        if act {
            if let Some(k) = self.lamp_by(you) {
                self.kindle(k, out);
            }
        }
        for k in 0..self.lamps.len() {
            let (p, lit) = self.lamps[k];
            if lit {
                self.warmed[k] = 0.0;
                if flat(p, you) < 5.0 {
                    out.mend += 7.0 * dt;
                }
            } else if lantern.beam && lantern.burns(here, p, 0.4, dt) > 0.0 {
                self.warmed[k] += dt;
                if self.warmed[k] > 1.1 {
                    self.kindle(k, out);
                }
            }
        }
        let about = matches!(self.mood, Mood::Under(..) | Mood::Aloft(..));
        if !about && !matches!(self.mood, Mood::Down(_)) && self.lamps.iter().all(|l| l.1) {
            self.mood = Mood::Down(DOWN);
            shades.hazards.0.clear();
            out.say("torn");
            out.say("sound:torn");
        }

        let (mut rear, mut down, mut shroud) = (0.0, 0.0, 1.0);
        match self.mood {
            Mood::Rise(t) => {
                self.there = ease(self.there, 1.0, 0.9, dt);
                rear = if t > 1.6 { 1.0 } else { 0.0 };
                self.mood = if t > 3.6 {
                    Mood::Stalk
                } else {
                    Mood::Rise(t + dt)
                };
            }
            Mood::Stalk => {
                // Round the middle, keeping you before it.
                let a = here.clock * 0.16 * quick;
                let to = [
                    self.middle[0] + 5.0 * a.sin(),
                    0.0,
                    self.middle[2] + 5.0 * a.cos(),
                ];
                let (go, d) = (toward(self.at, to), flat(self.at, to));
                let v = (d * 0.8).min(2.6 * quick);
                self.at[0] += go.sin() * v * dt;
                self.at[2] += go.cos() * v * dt;
                // (Old Murk is a scarecrow still: it walks when unseen.)
                let seen = wrap(toward(you, self.at) - here.view).abs() < 0.8;
                if self.land == 0 && !seen && flat(self.at, self.middle) < 9.0 {
                    let a = toward(self.at, you);
                    if flat(self.at, you) > 5.0 {
                        self.at[0] += 4.2 * a.sin() * dt;
                        self.at[2] += 4.2 * a.cos() * dt;
                    }
                }
                self.wait -= dt * quick;
                if self.wait <= 0.0 {
                    let mut attack = w.attacks[self.next % w.attacks.len()];
                    self.next += 1;
                    let lit = self.lamps.iter().filter(|l| l.1).count();
                    if matches!(attack, Attack::Snuff | Attack::Dusk) && lit == 0 {
                        attack = Attack::Fan;
                    }
                    if self.phase > 0 && self.next % 6 == 5 && shades.all.len() < 3 {
                        attack = Attack::Call;
                    }
                    let times = match attack {
                        Attack::Grasp => w.grasps + self.phase / 2,
                        _ => 1,
                    };
                    self.mood = Mood::Wind(attack, w.wind / quick, times);
                    let (sound, way) = attack.call();
                    out.say(sound);
                    if !way.is_empty() {
                        out.say(way);
                    }
                }
            }
            Mood::Wind(attack, t, times) => {
                rear = 1.0;
                let t = t - dt;
                self.mood = Mood::Wind(attack, t, times);
                // A flare in its face stops it putting out a lamp.
                if attack == Attack::Snuff && lantern.burst && flat(self.at, you) < 15.0 {
                    out.say("sound:burst");
                    out.say("startled");
                    self.burnt = 1.0;
                    self.rest(&w);
                } else if t <= 0.0 {
                    self.strike(attack, &w, here, shades, out);
                    self.mood = if attack == Attack::Dive {
                        let to = self.by(here, 0.0, 13.0);
                        shades.hazards.0.push(Hazard::Grasp {
                            at: to,
                            r: 4.2,
                            age: 0.0,
                            due: UNDER - 0.35,
                            hurt: w.hurt,
                            spent: false,
                        });
                        Mood::Under(0.0, self.at, to)
                    } else if attack == Attack::Flight {
                        out.say("sound:flutter");
                        Mood::Aloft(0.0, self.at, self.by(here, 9.0, 14.0))
                    } else if times > 1 {
                        Mood::Wind(attack, 0.75 / quick, times - 1)
                    } else {
                        self.rest(&w);
                        Mood::Stalk
                    };
                }
            }
            Mood::Down(t) => {
                (down, shroud) = (1.0, 0.0);
                let took = lantern.burns(here, self.at, 2.2, dt);
                if took > 0.0 {
                    self.hp -= took;
                    self.burnt = (self.burnt + 9.0 * dt).min(1.0);
                }
                self.mood = Mood::Down(t - dt);
                if self.hp <= 0.0 {
                    self.phase += 1;
                    shades.scatter();
                    if self.phase >= PHASES {
                        self.hp = 0.0;
                        self.mood = Mood::End(0.0);
                        out.say("ended");
                        out.say("sound:ended");
                        return Stands::On;
                    }
                    self.hp = self.full;
                    self.douse(out);
                    out.say(format!("phase:{}", self.phase));
                } else if t <= 0.0 {
                    self.douse(out);
                    out.say("closed");
                }
            }
            Mood::Under(t, from, to) => {
                let t = t + dt;
                let sunk = (t / 0.7).min((UNDER - t) / 0.45).clamp(0.0, 1.0);
                self.there = 1.0 - sunk;
                let u = ((t - 0.7) / (UNDER - 1.15)).clamp(0.0, 1.0);
                for k in [0, 2] {
                    self.at[k] = from[k] + (to[k] - from[k]) * u;
                }
                self.mood = Mood::Under(t, from, to);
                if t >= UNDER {
                    self.there = 1.0;
                    shades.hazards.0.push(Hazard::Wave {
                        at: self.at,
                        r: 3.0,
                        speed: 9.0,
                        reach: 20.0,
                        hurt: w.hurt,
                        spent: false,
                        wait: 0.35,
                    });
                    self.rest(&w);
                }
            }
            Mood::Aloft(t, from, to) => {
                let was = t;
                let t = t + dt;
                let u = (t / ALOFT).min(1.0);
                self.high = 7.5 * (u * std::f64::consts::PI).sin();
                for k in [0, 2] {
                    self.at[k] = from[k] + (to[k] - from[k]) * u;
                }
                // What falls from its wings.
                let every = 0.27 / quick;
                if (was / every).floor() < (t / every).floor() && u > 0.12 && u < 0.92 {
                    shades.hazards.0.push(Hazard::Grasp {
                        at: here.on(self.at[0], self.at[2]),
                        r: 2.0,
                        age: 0.0,
                        due: 0.75,
                        hurt: w.hurt * 0.8,
                        spent: false,
                    });
                }
                rear = 0.8;
                self.mood = Mood::Aloft(t, from, to);
                if t >= ALOFT {
                    self.high = 0.0;
                    self.rest(&w);
                }
            }
            Mood::End(_) => {}
        }
        self.rear = ease(self.rear, rear, 4.0, dt);
        self.down = ease(self.down, down, 3.5, dt);
        self.shroud = ease(self.shroud, shroud, 3.0, dt);
        let turn = wrap(toward(self.at, you) - self.heading);
        let rate = if down > 0.0 { 0.6 } else { 2.2 };
        self.heading = wrap(self.heading + turn * (1.0 - (-rate * dt).exp()));
        self.at[1] = (here.ground)(self.at[0], self.at[2]) + self.high;
        // It will not be walked through.
        let d = flat(self.at, you);
        if d < 2.6 && here.up() < 8.0 && self.there > 0.6 && self.high < 2.0 {
            out.blow(0.0, self.at, you, 40.0 * dt * (2.6 - d));
        }
        let off = flat(self.middle, you);
        if off > EDGE {
            if self.away == 0.0 {
                out.say("edge");
            }
            self.away += dt;
        } else {
            self.away = 0.0;
        }
        if self.away > 7.0 {
            shades.clear();
            return Stands::Left;
        }
        Stands::On
    }

    /// `past` you as it sees you, but no further than `most` from its middle.
    fn by(&self, here: &Now, past: f64, most: f64) -> Place {
        let a = toward(self.at, here.at);
        let to = [
            here.at[0] + past * a.sin(),
            0.0,
            here.at[2] + past * a.cos(),
        ];
        let k = (most / flat(self.middle, to).max(0.1)).min(1.0);
        let on = |i: usize| self.middle[i] + (to[i] - self.middle[i]) * k;
        here.on(on(0), on(2))
    }

    fn rest(&mut self, w: &Ways) {
        self.wait = w.rest;
        self.mood = Mood::Stalk;
    }

    /// The lamps go out, and it gets up.
    fn douse(&mut self, out: &mut Out) {
        for l in &mut self.lamps {
            l.1 = false;
        }
        self.wait = 2.4;
        self.mood = Mood::Stalk;
        out.say("sound:out");
    }

    fn strike(&mut self, attack: Attack, w: &Ways, here: &Now, shades: &mut Shades, out: &mut Out) {
        let you = here.at;
        let quick = 1.0 + 0.12 * self.phase as f64;
        match attack {
            Attack::Toll => {
                for k in 0..w.tolls + self.phase / 2 {
                    shades.hazards.0.push(Hazard::Wave {
                        at: self.at,
                        r: 1.5,
                        speed: 9.0 * quick,
                        reach: 32.0,
                        hurt: w.hurt,
                        spent: false,
                        wait: 0.95 * k as f64 + 0.01,
                    });
                }
            }
            Attack::Fan => {
                let from = [
                    self.at[0] + 2.4 * self.heading.sin(),
                    self.at[1] + 5.2,
                    self.at[2] + 2.4 * self.heading.cos(),
                ];
                let d = flat(from, you).max(3.0);
                let speed = 10.0 + 0.7 * self.land as f64;
                let secs = d / speed;
                // At where you are going, and to either side of it.
                let to = [
                    you[0] + here.v[0] * secs * 0.6,
                    you[1] + 0.9,
                    you[2] + here.v[2] * secs * 0.6,
                ];
                let a = toward(from, to);
                let n = w.bolts + 2 * (self.phase / 2);
                for k in 0..n {
                    let a = a + (k as f64 - (n as f64 - 1.0) / 2.0) * 0.22;
                    shades.hazards.0.push(Hazard::Bolt {
                        at: from,
                        v: [a.sin() * speed, (to[1] - from[1]) / secs, a.cos() * speed],
                        age: 0.0,
                        hurt: w.hurt * 0.8,
                    });
                }
                out.say("sound:throw");
            }
            Attack::Grasp => {
                let lead = 0.5;
                let at = here.on(you[0] + here.v[0] * lead, you[2] + here.v[2] * lead);
                shades.hazards.0.push(Hazard::Grasp {
                    at,
                    r: 3.0,
                    age: 0.0,
                    due: 1.0 / quick,
                    hurt: w.hurt,
                    spent: false,
                });
            }
            Attack::Call => {
                let (kind, n) = w.calls;
                for k in 0..n {
                    let a = k as f64 / n as f64 * TAU + self.dice.between(0.0, 1.5);
                    let at = here.on(self.at[0] + 7.0 * a.sin(), self.at[2] + 7.0 * a.cos());
                    shades.call(kind, at, self.land);
                }
            }
            Attack::Dive | Attack::Flight => {}
            Attack::Crows => {
                let n = 3 + self.phase;
                let up = [self.at[0], self.at[1] + 6.0, self.at[2]];
                for k in 0..n {
                    let a = k as f64 / n as f64 * TAU;
                    shades.hazards.0.push(Hazard::Crow {
                        at: [up[0] + a.sin(), up[1], up[2] + a.cos()],
                        v: [7.0 * a.sin(), 3.0, 7.0 * a.cos()],
                        round: self.at,
                        age: 0.0,
                        wait: 1.0 + 0.6 * k as f64,
                        hurt: w.hurt * 0.7,
                    });
                }
            }
            Attack::Flock => {
                // From behind it, through where you are, abreast and with a
                // gap or two.
                let way = toward(self.at, you) + self.dice.between(-0.5, 0.5);
                let n = 9i32;
                let gap = (self.dice.roll() * 5.0) as i32 - 2;
                for k in 0..n {
                    let side = k - n / 2;
                    if side == gap || side == gap + 1 {
                        continue;
                    }
                    let (x, back) = (1.9 * f64::from(side), 22.0 + 1.3 * self.dice.roll());
                    let at = here.on(
                        you[0] - back * way.sin() + x * way.cos(),
                        you[2] - back * way.cos() - x * way.sin(),
                    );
                    shades.hazards.0.push(Hazard::Runner {
                        at,
                        way,
                        speed: 10.0 * quick,
                        far: 44.0,
                        hurt: w.hurt * 0.9,
                        spent: false,
                    });
                }
            }
            Attack::Ray => {
                let side = if self.dice.roll() < 0.5 { 1.0 } else { -1.0 };
                for k in 0..1 + self.phase / 2 {
                    shades.hazards.0.push(Hazard::Ray {
                        at: self.at,
                        way: toward(self.at, you) - side * (1.5 + 3.1 * k as f64),
                        turn: side * 1.25 * quick,
                        left: 5.0 / quick,
                        far: 34.0,
                        hurt: w.hurt,
                        spent: false,
                    });
                }
            }
            Attack::Dusk => {
                let lit = self.lamps.iter().filter(|l| l.1).map(|l| l.0);
                shades.hazards.0.push(Hazard::Dusk {
                    at: self.middle,
                    r: EDGE,
                    speed: 9.5 * quick,
                    safe: lit.collect(),
                    hurt: w.hurt * 1.4,
                    spent: false,
                });
            }
            Attack::Snuff => {
                let lit: Vec<usize> = (0..self.lamps.len()).filter(|&k| self.lamps[k].1).collect();
                if !lit.is_empty() {
                    let k = lit[(self.dice.roll() * lit.len() as f64) as usize % lit.len()];
                    self.lamps[k].1 = false;
                    out.say("snuffed");
                    out.say("sound:out");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::dark::tests::here;
    use super::*;

    /// Someone who goes from lamp to lamp, jumps what can be jumped and
    /// throws the beam when it is down: how long they take, and the least
    /// flame they had, or none if they were put out.
    fn fought(land: usize, power: Power) -> Option<(f64, f64)> {
        let mut h = here([0.0, 0.0, 20.0]);
        (h.land, h.power) = (land, power);
        let mut f = Fight::new(land, [0.0; 3], &super::super::dark::tests::level);
        let mut s = Shades::default();
        let mut l = Lantern::default();
        l.flame = power.flame;
        let (dt, mut t, mut least) = (1.0 / 60.0, 0.0, f64::MAX);
        let mut vy = 0.0;
        while t < 600.0 {
            t += dt;
            h.clock = t;
            let down = matches!(f.mood, Mood::Down(_));
            let near_shade = s
                .all
                .iter()
                .find(|x| flat(x.at, h.at) < 10.0 && x.there > 0.5)
                .map(|x| x.at);
            let (goal, mut light) = if down {
                (f.at, flat(f.at, h.at) < 11.0)
            } else {
                let to = f.lamps.iter().filter(|x| !x.1).map(|x| x.0);
                let to = to.min_by(|a, b| flat(*a, h.at).total_cmp(&flat(*b, h.at)));
                (to.unwrap_or(f.at), false)
            };
            let shelter = f.shelter(&s, h.at);
            let goal = shelter.unwrap_or(goal);
            let mut go = toward(h.at, goal);
            h.view = go;
            if let (Some(p), false) = (near_shade, down) {
                h.view = toward(h.at, p);
                light = true;
            }
            for z in &s.hazards.0 {
                match z {
                    Hazard::Wave { at, r, wait, .. } => {
                        let gap = flat(*at, h.at) - r;
                        if *wait <= 0.0 && (0.0..3.2).contains(&gap) && h.at[1] <= 0.0 {
                            vy = 7.4;
                        }
                    }
                    Hazard::Runner { at, .. } if flat(*at, h.at) < 3.4 && h.at[1] <= 0.0 => {
                        vy = 7.4;
                    }
                    Hazard::Ray { at, way, turn, .. } => {
                        let gap = wrap(toward(*at, h.at) - way) * turn.signum();
                        if (0.0..0.35).contains(&gap) && h.at[1] <= 0.0 {
                            vy = 7.4;
                        }
                    }
                    Hazard::Grasp { at, r, .. } if flat(*at, h.at) < r + 0.6 => {
                        go = toward(*at, h.at);
                    }
                    _ => {}
                }
            }
            let pace = if shelter.is_some_and(|q| flat(q, h.at) < 3.0) {
                0.0
            } else if light || down && flat(f.at, h.at) < 9.0 {
                1.5
            } else {
                7.5
            };
            h.v = [go.sin() * pace, vy, go.cos() * pace];
            vy -= 19.0 * dt;
            for k in 0..3 {
                h.at[k] += h.v[k] * dt;
            }
            if h.at[1] <= 0.0 {
                (h.at[1], vy) = (0.0, 0.0);
            }
            let mut out = Out::default();
            l.step(light, 0, &h, true, &mut out, dt);
            s.step(&h, &l, &[], 0, true, &mut out, dt);
            let act = f.lamp_by(h.at).is_some();
            let stands = f.step(&h, &l, &mut s, act, &mut out, dt);
            if l.suffer(&h, &mut out) {
                return None;
            }
            least = least.min(l.flame);
            match stands {
                Stands::Won => return Some((t, least)),
                Stands::Left => return None,
                Stands::On => {}
            }
        }
        None
    }

    #[test]
    fn each_great_one_can_be_seen_off() {
        for land in 0..6 {
            let plain = fought(land, Power::default());
            // What may have been made better by then.
            let better = match land {
                0 | 1 => Power::of(100.0, 1.0),
                2 => Power::of(130.0, 1.0),
                3 | 4 => Power::of(170.0, 1.35),
                _ => Power::of(230.0, 1.75),
            };
            let bought = fought(land, better);
            println!("land {land}: plain {plain:?}, bought {bought:?}");
            assert!(bought.is_some(), "land {land}");
        }
        assert!(fought(0, Power::default()).is_some());
    }
}
