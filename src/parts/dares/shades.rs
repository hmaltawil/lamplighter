//! The shades that come out after dark, and those that keep the beacons
//! still out. A lantern's light holds them off; its beam and flares let go
//! the light they have taken, and with it them.

use super::dark::*;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Flits round the light, and in for a sip of it.
    Moth,
    /// Waits at the edge of the light, rears up and rushes.
    Shade,
    /// Tall and slow: beats the ground, and the dark runs out from it.
    Walker,
    /// After your money, not your light.
    Thief,
    /// The Vale's: a scarecrow that walks while you are not looking.
    Straw,
    /// Stillwater's: goes along under the ground, and comes up by you.
    Drowned,
    /// High Pass's: charges, and runs itself giddy when it misses.
    Ram,
    /// The Coast's: shows a false light, and throws the dark from afar.
    Lure,
    /// Sakura Lake's: a paper lantern that comes apart in moths.
    Paper,
    /// Midwinter's: your light burns low near it, and it sends ice.
    Rime,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    Drift,
    /// About to strike: seconds left.
    Wind(f64),
    /// Rushing: seconds left, the way, whether it has struck.
    Dash(f64, f64, bool),
    /// Getting over it.
    Reel(f64),
    /// Making off: seconds left.
    Flee(f64),
}

#[derive(Clone, Debug)]
pub struct Shade {
    pub kind: Kind,
    pub at: Place,
    pub heading: f64,
    pub seed: f64,
    /// Come out of the ground (0 to 1).
    pub there: f64,
    pub burnt: f64,
    pub rear: f64,
    /// About to strike, this very moment (0 to 1): its eyes flash.
    pub glint: f64,
    /// Caught as it struck: seconds it stands open, and light tells double.
    pub caught: f64,
    pub stride: f64,
    /// Money taken.
    pub loot: i64,
    /// Under the ground, where no light gets to it (0 to 1).
    pub sunk: f64,
    /// Came apart of itself.
    burst: bool,
    hp: f64,
    full: f64,
    mood: Mood,
    /// Until it next strikes.
    wait: f64,
    /// The beacon it keeps, if one.
    den: Option<usize>,
    /// Going of its own accord.
    leaving: bool,
}

/// One just let go: what is left to draw of it.
#[derive(Clone, Debug)]
pub struct Gone {
    pub at: Place,
    pub size: f64,
    pub age: f64,
}

impl Kind {
    pub const fn name(self) -> &'static str {
        match self {
            Kind::Moth => "moth",
            Kind::Shade => "shade",
            Kind::Walker => "walker",
            Kind::Thief => "thief",
            Kind::Straw => "straw",
            Kind::Drowned => "drowned",
            Kind::Ram => "ram",
            Kind::Lure => "lure",
            Kind::Paper => "paper",
            Kind::Rime => "rime",
        }
    }
    pub fn size(self) -> f64 {
        match self {
            Kind::Moth => 0.5,
            Kind::Shade => 1.0,
            Kind::Walker => 2.0,
            Kind::Thief => 0.7,
            Kind::Straw | Kind::Drowned | Kind::Lure => 1.0,
            Kind::Ram => 1.4,
            Kind::Paper => 0.9,
            Kind::Rime => 1.6,
        }
    }
    fn hp(self) -> f64 {
        match self {
            Kind::Moth => 11.0,
            Kind::Shade => 34.0,
            Kind::Walker => 95.0,
            Kind::Thief => 22.0,
            Kind::Straw => 34.0,
            Kind::Drowned => 36.0,
            Kind::Ram => 44.0,
            Kind::Lure => 28.0,
            Kind::Paper => 20.0,
            Kind::Rime => 52.0,
        }
    }
    /// The one found in no land but this.
    pub fn of(land: usize) -> Kind {
        use Kind::*;
        [Straw, Drowned, Ram, Lure, Paper, Rime][land.min(5)]
    }
    /// How long it gathers itself before it strikes (s).
    fn winds(self) -> f64 {
        match self {
            Kind::Moth => 0.4,
            Kind::Walker | Kind::Ram => 1.15,
            Kind::Straw => 0.9,
            Kind::Drowned | Kind::Lure | Kind::Paper => 1.0,
            Kind::Rime => 1.2,
            _ => 0.8,
        }
    }
    fn call(self) -> &'static str {
        match self {
            Kind::Walker | Kind::Rime => "sound:groan",
            Kind::Moth => "sound:flit",
            Kind::Straw => "sound:creak",
            Kind::Drowned => "sound:well",
            Kind::Ram => "sound:paw",
            _ => "sound:hiss",
        }
    }
}

impl Shade {
    fn striking(&self) -> bool {
        matches!(self.mood, Mood::Wind(_) | Mood::Dash(..))
    }

    /// How much of the light it took is loose in it already (0 to 1).
    pub fn worn(&self) -> f64 {
        (1.0 - self.hp / self.full).clamp(0.0, 1.0)
    }
}

/// How near the cold one your light burns low (m).
pub const CHILL: f64 = 8.0;

/// How long before the blow a burst of light still catches it (s).
const CATCH: f64 = 0.55;

#[derive(Default)]
pub struct Shades {
    pub all: Vec<Shade>,
    pub gone: Vec<Gone>,
    pub hazards: Hazards,
    dice: Dice,
    /// Until more come.
    due: f64,
    /// Beacons whose keepers are out, and those they have been driven from.
    kept: [bool; 6],
    cleared: [bool; 6],
    /// Of each beacon's keepers, those that are gone for good: let go, or
    /// drunk their fill. Whoever comes back finds only the rest.
    done: [Vec<Kind>; 6],
}

/// Those that keep beacon `k` of a land.
fn keepers(land: usize, k: usize) -> Vec<Kind> {
    use Kind::*;
    let mut all = match k {
        // The first of all is met alone.
        1 if land == 0 => vec![Shade],
        1 => vec![Shade; land.div_ceil(2)],
        2 => vec![Shade; 1 + land / 3],
        3 => vec![Shade, Moth, Moth],
        5 => vec![Moth; 2 + land],
        _ => Vec::new(),
    };
    // The land's own, with others about it.
    if k == 1 && land > 0 || k == 2 || k == 5 {
        all.push(Kind::of(land));
    }
    if land >= 2 && k == 1 || land >= 1 && k == 3 {
        all.push(Walker);
    }
    if land >= 4 && (k == 2 || k == 5) {
        all.push(Walker);
    }
    all
}

impl Shades {
    /// How many still keep beacon `k`: it will not light while they do.
    pub fn keeping(&self, k: usize) -> usize {
        self.all
            .iter()
            .filter(|s| s.den == Some(k) && !s.leaving)
            .count()
    }

    /// Whether any is near enough to matter.
    pub fn about(&self, p: Place) -> bool {
        self.all.iter().any(|s| flat(s.at, p) < 30.0)
    }

    /// The keepers of beacon `k` that have still to go.
    fn left(&self, k: usize, land: usize) -> Vec<Kind> {
        let mut left = keepers(land, k);
        for kind in &self.done[k] {
            if let Some(i) = left.iter().position(|l| l == kind) {
                left.remove(i);
            }
        }
        left
    }

    /// The light has gone out at `p`: if keepers of a beacon had a part in
    /// it, the hardest of them has had its fill and goes. So each try is
    /// easier than the last, and nobody is shut out for good.
    pub fn fed(&mut self, p: Place, land: usize) -> bool {
        let near = self.all.iter().filter(|s| flat(s.at, p) < 45.0);
        let Some(k) = near.filter_map(|s| s.den).next() else {
            return false;
        };
        let left = self.left(k, land);
        let Some(most) = left.into_iter().max_by(|a, b| a.hp().total_cmp(&b.hp())) else {
            return false;
        };
        self.done[k].push(most);
        true
    }

    pub fn clear(&mut self) {
        self.all.clear();
        self.hazards.0.clear();
        self.kept = [false; 6];
        self.due = 25.0;
    }

    /// Everything sinks away (a beacon has been lit, or a trial begun).
    pub fn scatter(&mut self) {
        for s in &mut self.all {
            s.leaving = true;
        }
        self.hazards.0.clear();
        self.due = self.due.max(30.0);
    }

    pub fn call(&mut self, kind: Kind, at: Place, land: usize) {
        self.add(kind, at, None, land);
    }

    fn add(&mut self, kind: Kind, at: Place, den: Option<usize>, land: usize) {
        let seed = self.dice.between(0.0, 50.0);
        let wait = self.dice.between(1.6, 3.4);
        self.all.push(Shade {
            kind,
            at,
            heading: self.dice.between(-PI, PI),
            seed,
            there: 0.0,
            burnt: 0.0,
            rear: 0.0,
            glint: 0.0,
            caught: 0.0,
            stride: 0.0,
            loot: 0,
            sunk: 0.0,
            burst: false,
            hp: kind.hp() * (1.0 + 0.26 * land as f64),
            full: kind.hp() * (1.0 + 0.26 * land as f64),
            mood: Mood::Drift,
            wait,
            den,
            leaving: false,
        });
    }

    /// Those that keep the beacons still out come up as you come near.
    fn wake(&mut self, here: &Now, beacons: &[(Place, bool)]) {
        for (k, (b, lit)) in beacons.iter().enumerate().take(6) {
            let d = flat(here.at, *b);
            if *lit {
                self.kept[k] = false;
                continue;
            }
            if self.kept[k] {
                if self.keeping(k) == 0 {
                    self.cleared[k] = true;
                    self.kept[k] = false;
                } else if d > 105.0 {
                    self.kept[k] = false;
                    for s in &mut self.all {
                        s.leaving |= s.den == Some(k);
                    }
                }
            } else if d < 48.0 && !self.cleared[k] {
                let who = self.left(k, here.land);
                if who.is_empty() {
                    self.cleared[k] = true;
                    continue;
                }
                self.kept[k] = true;
                let n = who.len();
                for (i, kind) in who.into_iter().enumerate() {
                    let a = i as f64 / n as f64 * TAU + 0.7;
                    let r = self.dice.between(4.5, 8.0);
                    let at = here.on(b[0] + r * a.sin(), b[2] + r * a.cos());
                    self.add(kind, at, Some(k), here.land);
                }
            }
        }
    }

    /// What the beam should bend to: the shade nearest to where you look, of
    /// those it reaches.
    pub fn mark(&self, here: &Now) -> Option<Place> {
        let worth = |s: &Shade| {
            let off = wrap(toward(here.at, s.at) - here.view).abs();
            let d = flat(s.at, here.at);
            let up = s.there > 0.3 && s.sunk < 0.5 && !s.leaving;
            let seen = off < 0.62 && d < here.power.throw + 1.5 && up;
            // (One that makes off with your money comes first.)
            let first = if s.loot > 0 { 0.4 } else { 0.0 };
            seen.then_some(off + 0.03 * d - first)
        };
        let all = self.all.iter().filter_map(|s| Some((worth(s)?, s.at)));
        all.min_by(|a, b| a.0.total_cmp(&b.0)).map(|m| m.1)
    }

    /// The land's own one, if it is near `p`.
    pub fn own(&self, p: Place, land: usize) -> Option<&'static str> {
        let kind = Kind::of(land);
        let near = |s: &&Shade| s.kind == kind && s.there > 0.6 && flat(s.at, p) < 22.0;
        self.all.iter().find(near).map(|s| s.kind.name())
    }

    /// Where the nearest to `p` is, of those that are up.
    pub fn nearest(&self, p: Place) -> Option<Place> {
        let away = |s: &&Shade| flat(s.at, p) + 40.0 * s.sunk;
        let all = self.all.iter();
        all.min_by(|a, b| away(a).total_cmp(&away(b))).map(|s| s.at)
    }

    /// Others find you on the way.
    fn roam(&mut self, here: &Now, dt: f64) {
        let calm = here.dark < 0.2
            || here.fire(here.at) < 55.0
            || here.haven(here.at) < 75.0
            || here.up() > 9.0;
        let most = 3 + here.land;
        let loose = self.all.iter().filter(|s| s.den.is_none()).count();
        if calm || loose >= most {
            return;
        }
        self.due -= dt * here.dark;
        if self.due > 0.0 {
            return;
        }
        let land = here.land as f64;
        self.due = self.dice.between(34.0, 58.0) - 3.0 * land;
        use Kind::*;
        let pick = self.dice.roll();
        let mut who = match here.land {
            0 if pick < 0.45 => vec![Moth, Moth],
            0 if pick < 0.75 => vec![Shade],
            4 if (0.38..0.68).contains(&pick) => vec![Paper, Paper],
            0 => vec![Straw],
            _ if pick < 0.22 => vec![Moth; 3 + here.land / 2],
            _ if pick < 0.38 => vec![Thief],
            _ if pick < 0.68 => vec![Kind::of(here.land)],
            _ if pick < 0.88 || here.land < 2 => vec![Shade; 1 + here.land / 2],
            _ => vec![Walker, Moth, Moth],
        };
        who.truncate(most - loose);
        // Ahead of you, if you are going anywhere.
        let going = here.v[0].hypot(here.v[2]);
        let ahead = if going > 1.0 {
            here.v[0].atan2(here.v[2])
        } else {
            here.view
        };
        let a = ahead + self.dice.between(-1.1, 1.1);
        let r = 24.0 + 1.6 * going;
        for (i, kind) in who.into_iter().enumerate() {
            let a = a + 0.16 * i as f64;
            let at = here.on(here.at[0] + r * a.sin(), here.at[2] + r * a.cos());
            self.add(kind, at, None, here.land);
        }
    }

    /// `purse`: what you have on you. `quiet`: a trial or the last fight is
    /// on, and none come of themselves.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        here: &Now,
        lantern: &Lantern,
        beacons: &[(Place, bool)],
        purse: i64,
        quiet: bool,
        out: &mut Out,
        dt: f64,
    ) {
        if !quiet {
            self.wake(here, beacons);
            self.roam(here, dt);
        }
        let holds = lantern.holds(&here.power);
        let quick = 1.0 + 0.055 * here.land as f64;
        let mut striking = self.all.iter().filter(|s| s.striking()).count();
        let most = 1 + here.land / 2;
        let airborne = here.up() > 7.0;
        let n = self.all.len();
        for i in 0..n {
            let (tx, tz) = {
                // Kept a little apart from one another.
                let p = self.all[i].at;
                let mut push = (0.0, 0.0);
                for (j, o) in self.all.iter().enumerate() {
                    let d = flat(o.at, p);
                    if j != i && d < 2.2 {
                        push.0 += (p[0] - o.at[0]) / d.max(0.2) * (2.2 - d);
                        push.1 += (p[2] - o.at[2]) / d.max(0.2) * (2.2 - d);
                    }
                }
                push
            };
            let s = &mut self.all[i];
            s.glint = ease(s.glint, 0.0, 6.0, dt);
            s.there = ease(s.there, if s.leaving { 0.0 } else { 1.0 }, 2.6, dt);
            s.burnt = ease(s.burnt, 0.0, 3.0, dt);
            if s.leaving {
                continue;
            }
            let you = here.at;
            let d = flat(s.at, you);
            let size = s.kind.size();
            // The light, first.
            let deep = s.kind == Kind::Drowned && !matches!(s.mood, Mood::Wind(_) | Mood::Reel(_));
            s.sunk = ease(s.sunk, f64::from(u8::from(deep)), 4.0, dt);
            let mut took = lantern.burns(here, s.at, 0.5 * size, dt);
            if s.sunk > 0.5 {
                took = 0.0;
            }
            s.caught = (s.caught - dt).max(0.0);
            if took > 0.0 {
                let striking = match s.mood {
                    Mood::Wind(t) => t < CATCH,
                    Mood::Dash(_, _, hit) => !hit,
                    _ => false,
                };
                if lantern.burst && striking {
                    // Just as it struck: it stands open, and what the burst
                    // cost comes back.
                    s.caught = 2.6;
                    s.mood = Mood::Reel(2.6);
                    out.caught = true;
                    if !lantern.white {
                        out.mend += FLARE_COST;
                    }
                    out.say(format!("caught:{}", s.kind.name()));
                    out.say("sound:caught");
                    if s.kind == Kind::Drowned {
                        // (Its hands go back down.)
                        let at = s.at;
                        self.hazards.0.retain(
                            |h| !matches!(h, Hazard::Grasp { at: g, .. } if flat(*g, at) < 0.5),
                        );
                    }
                }
                if s.caught > 0.0 {
                    took *= 2.0;
                }
                s.hp -= took;
                s.burnt = (s.burnt + 9.0 * dt + if lantern.burst { 1.0 } else { 0.0 }).min(1.0);
                let heavy = matches!(s.kind, Kind::Walker | Kind::Ram | Kind::Rime);
                if lantern.burst && !heavy && s.caught <= 0.0 {
                    s.mood = match s.mood {
                        Mood::Flee(t) => Mood::Flee(t),
                        _ => Mood::Reel(1.3),
                    };
                }
            }
            // Near houses it thinks better of it.
            if s.den.is_none() && here.haven(s.at) < 45.0 {
                s.leaving = true;
            }
            // No shade can bear a beacon.
            if here.fire(s.at) < 24.0 {
                s.hp -= 24.0 * dt;
                s.burnt = (s.burnt + 5.0 * dt).min(1.0);
            }
            if s.hp <= 0.0 {
                continue;
            }
            // The cold of the cold one.
            if s.kind == Kind::Rime && d < CHILL && !airborne {
                out.chill += (1.5 + 4.0 * (1.0 - d / CHILL)) * s.there * dt;
            }
            let slowed = 1.0 - 0.6 * s.burnt;
            let bearing = toward(s.at, you);
            let mut go = (0.0, 0.0);
            let mut face = bearing;
            let head = |a: f64, v: f64| (a.sin() * v, a.cos() * v);
            let watched = d < 34.0 && wrap(toward(you, s.at) - here.view).abs() < 0.72;
            let within = match s.kind {
                Kind::Straw => 2.6,
                Kind::Drowned => 2.4,
                Kind::Ram => 17.0,
                Kind::Lure => 20.0,
                Kind::Paper => 2.8,
                Kind::Rime => 12.0,
                _ => holds + 3.5,
            };
            let ready = d < within && !airborne && striking < most;
            s.wait -= dt;
            let mut rear = 0.0;
            match s.mood {
                Mood::Drift => {
                    let pace = quick
                        * match s.kind {
                            Kind::Moth => 6.0,
                            Kind::Shade => 3.7,
                            Kind::Walker => 2.5,
                            Kind::Thief => 6.8,
                            Kind::Straw => 6.2,
                            Kind::Drowned => 4.6,
                            Kind::Ram => 4.0,
                            Kind::Lure => 3.6,
                            Kind::Paper => 3.1,
                            Kind::Rime => 2.3,
                        };
                    // Its keep, unless you are by it.
                    let kept = s.den.and_then(|k| beacons.get(k)).map(|b| b.0);
                    let home = kept.filter(|b| flat(*b, you) > 24.0);
                    if let Some(b) = home {
                        let a = here.clock * 0.25 + s.seed;
                        let to = [b[0] + 7.0 * a.sin(), 0.0, b[2] + 7.0 * a.cos()];
                        face = toward(s.at, to);
                        go = head(face, pace * (flat(s.at, to) / 4.0).min(0.6));
                    } else if s.kind == Kind::Thief {
                        // Creeps while you look at it.
                        let seen = wrap(toward(you, s.at) - here.view).abs() < 0.6;
                        go = head(bearing, pace * if seen && d < 13.0 { 0.35 } else { 1.0 });
                        if d < 1.1 && here.up() < 2.0 {
                            let most = 12 + 10 * here.land as i64;
                            s.loot = (purse / 12).clamp(0, most);
                            out.purse -= s.loot;
                            s.mood = Mood::Flee(13.0);
                            out.say(format!("stolen:{}", s.loot));
                            out.say("sound:thief");
                        }
                    } else if s.kind == Kind::Straw && watched {
                        // Only a scarecrow.
                        face = s.heading;
                    } else {
                        let stand = match s.kind {
                            // (The light holds none of these off.)
                            Kind::Straw | Kind::Paper => 1.6,
                            Kind::Drowned => 0.3,
                            Kind::Ram => 12.0,
                            Kind::Lure => 13.0,
                            Kind::Rime => 4.0,
                            Kind::Walker => holds.max(6.0) + 0.5,
                            Kind::Moth => holds + 0.8,
                            _ => holds + 0.4,
                        };
                        let off = d - stand;
                        let (x, z) = head(bearing, (off * 1.6).clamp(-pace, pace));
                        // Round you as it waits.
                        let side = if s.seed % 2.0 < 1.0 { 1.0 } else { -1.0 };
                        let straight = matches!(s.kind, Kind::Straw | Kind::Drowned | Kind::Paper);
                        let round = if off < 4.0 && !straight {
                            0.42 * pace
                        } else {
                            0.0
                        };
                        let (sx, sz) = head(bearing + side * PI / 2.0, round);
                        go = (x + sx, z + sz);
                        if s.wait < 0.0 && ready && s.there > 0.9 {
                            striking += 1;
                            s.mood = Mood::Wind(s.kind.winds());
                            out.say(s.kind.call());
                            if s.kind == Kind::Drowned {
                                self.hazards.0.push(Hazard::Grasp {
                                    at: s.at,
                                    r: 2.3,
                                    age: 0.0,
                                    due: s.kind.winds(),
                                    hurt: 14.0 + 1.5 * here.land as f64,
                                    spent: false,
                                });
                            }
                        }
                        // (It is only heard, coming up behind.)
                        if s.kind == Kind::Straw && d < 22.0 {
                            let step = s.stride.rem_euclid(3.0);
                            if step + pace * dt * 0.8 >= 3.0 {
                                out.say("sound:creak");
                            }
                        }
                    }
                }
                Mood::Wind(t) => {
                    rear = 1.0;
                    let was = t;
                    let t = t - dt * slowed;
                    if was >= CATCH && t < CATCH && s.kind != Kind::Moth {
                        out.say("sound:glint");
                    }
                    if t < CATCH {
                        s.glint = 1.0;
                    }
                    s.mood = Mood::Wind(t);
                    if t <= 0.0 {
                        let hurt = 1.5 * here.land as f64;
                        // Where you will be.
                        let to = |lead: f64| {
                            [you[0] + here.v[0] * lead, you[1], you[2] + here.v[2] * lead]
                        };
                        let rush = |secs: f64| Mood::Dash(secs, toward(s.at, to(0.35)), false);
                        s.mood = match s.kind {
                            Kind::Walker => {
                                self.hazards.0.push(Hazard::Wave {
                                    at: s.at,
                                    r: 0.6,
                                    speed: 9.5,
                                    reach: 14.0,
                                    hurt: 20.0,
                                    spent: false,
                                    wait: 0.0,
                                });
                                out.say("sound:toll");
                                Mood::Reel(2.0)
                            }
                            // (Its hands do it.)
                            Kind::Drowned => Mood::Reel(3.0),
                            Kind::Straw => {
                                if d < 3.0 && here.up() < 2.6 {
                                    out.blow(16.0 + hurt, s.at, you, 7.0);
                                }
                                Mood::Reel(1.4)
                            }
                            Kind::Paper => {
                                if d < 3.8 && (you[1] - s.at[1]).abs() < 4.0 {
                                    out.blow(10.0 + hurt, s.at, you, 5.0);
                                }
                                s.burst = true;
                                s.hp = 0.0;
                                out.say("sound:burst");
                                Mood::Drift
                            }
                            Kind::Lure => {
                                let from = [s.at[0], s.at[1] + 2.4, s.at[2]];
                                let to = to(0.8 * d / 13.0);
                                let to = [to[0], to[1] + 1.0, to[2]];
                                let far = far(from, to).max(1.0);
                                let v = [0, 1, 2].map(|k| (to[k] - from[k]) / far * 13.0);
                                self.hazards.0.push(Hazard::Bolt {
                                    at: from,
                                    v,
                                    age: 0.0,
                                    hurt: 11.0 + hurt,
                                });
                                out.say("sound:throw");
                                Mood::Reel(0.8)
                            }
                            Kind::Rime => {
                                let way = toward(s.at, to(0.5)).sin_cos();
                                for k in 0..5 {
                                    let r = 2.6 + 2.5 * f64::from(k);
                                    self.hazards.0.push(Hazard::Grasp {
                                        at: here.on(s.at[0] + r * way.0, s.at[2] + r * way.1),
                                        r: 1.5,
                                        age: 0.0,
                                        due: 0.45 + 0.17 * f64::from(k),
                                        hurt: 10.0 + hurt,
                                        spent: false,
                                    });
                                }
                                Mood::Reel(1.6)
                            }
                            Kind::Ram => rush(1.5),
                            Kind::Moth => rush(0.7),
                            _ => rush(0.6),
                        };
                    }
                }
                Mood::Dash(t, way, hit) => {
                    rear = 0.6;
                    face = way;
                    let ram = s.kind == Kind::Ram;
                    // (Nothing slows it once it has begun.)
                    go = head(way, if ram { 15.5 } else { 12.0 * quick * slowed });
                    let mut hit = hit;
                    let wide = if ram { 1.5 } else { 1.15 };
                    if !hit && d < wide && here.up() < 1.0 + size {
                        hit = true;
                        let hurt = match s.kind {
                            Kind::Moth => 7.0,
                            Kind::Ram => 18.0,
                            _ => 15.0,
                        };
                        let push = if ram { 11.0 } else { 6.0 };
                        out.blow(hurt + 1.5 * here.land as f64, s.at, you, push);
                    }
                    s.mood = if t > dt {
                        Mood::Dash(t - dt, way, hit)
                    } else if ram && !hit {
                        // It has run itself giddy.
                        s.caught = 2.6;
                        out.say("giddy");
                        Mood::Reel(2.6)
                    } else {
                        Mood::Reel(if s.kind == Kind::Moth { 0.5 } else { 1.2 })
                    };
                }
                Mood::Reel(t) => {
                    let back = match s.kind {
                        Kind::Drowned => false,
                        Kind::Straw => t < 1.3,
                        _ => lantern.flared < 0.4,
                    };
                    if back && s.caught <= 0.0 {
                        go = head(bearing + PI, 7.0);
                    }
                    s.mood = if t > dt {
                        Mood::Reel(t - dt)
                    } else {
                        s.wait = self.dice.between(2.2, 4.4) / quick;
                        Mood::Drift
                    };
                }
                Mood::Flee(t) => {
                    face = bearing + PI + 0.7 * (here.clock * 1.3 + s.seed).sin();
                    go = head(face, 8.4 * quick * slowed);
                    s.mood = Mood::Flee(t - dt);
                    if t < 0.0 || d > 75.0 {
                        s.leaving = true;
                        if s.loot > 0 {
                            out.say("escaped");
                        }
                    }
                }
            }
            s.rear = ease(s.rear, rear, 7.0, dt);
            let turn = wrap(face - s.heading);
            s.heading = wrap(s.heading + turn * (1.0 - (-6.0 * dt).exp()));
            let k = if matches!(s.mood, Mood::Dash(..)) {
                1.0
            } else {
                slowed
            };
            s.at[0] += (go.0 * k + tx) * dt;
            s.at[2] += (go.1 * k + tz) * dt;
            s.stride += go.0.hypot(go.1) * dt * 0.8;
            let floor = (here.ground)(s.at[0], s.at[2]);
            if s.kind == Kind::Moth {
                // As high as the light is, within reason.
                let t = here.clock * 2.1 + s.seed;
                let want = (you[1] + 1.35 + 0.55 * t.sin()).clamp(floor + 0.7, floor + 9.0);
                s.at[1] = ease(s.at[1], want, 5.0, dt);
            } else if s.kind == Kind::Paper {
                let bob = 0.18 * (here.clock * 1.6 + s.seed).sin();
                s.at[1] = ease(s.at[1], floor + 1.5 + bob, 5.0, dt);
            } else {
                s.at[1] = ease(s.at[1], floor, 12.0, dt);
            }
            // Left far behind, it gives up.
            if s.den.is_none() && d > 85.0 && s.loot == 0 {
                s.leaving = true;
            }
        }
        // Those that have none left let go of what they held.
        let (gone, done) = (&mut self.gone, &mut self.done);
        let mut torn = Vec::new();
        self.all.retain(|s| {
            if s.hp <= 0.0 {
                if let Some(k) = s.den {
                    done[k].push(s.kind);
                }
                if s.burst {
                    torn.push((s.at, s.den));
                    return false;
                }
                gone.push(Gone {
                    at: s.at,
                    size: s.kind.size(),
                    age: 0.0,
                });
                // The light it held goes back to the lantern.
                out.mend += 2.0 + 5.0 * s.kind.size();
                out.released.push(s.kind);
                out.say(format!("released:{}", s.kind.name()));
                out.say("sound:release");
                if s.loot > 0 {
                    out.purse += s.loot;
                    out.say(format!("regained:{}", s.loot));
                }
                return false;
            }
            !(s.leaving && s.there < 0.04)
        });
        for (at, den) in torn {
            for k in 0..3 {
                let a = f64::from(k) * TAU / 3.0;
                let at = [at[0] + 1.6 * a.sin(), at[1] + 0.6, at[2] + 1.6 * a.cos()];
                self.add(Kind::Moth, at, den, here.land);
            }
        }
        for g in &mut self.gone {
            g.age += dt / 1.6;
        }
        self.gone.retain(|g| g.age < 1.0);
        self.hazards.step(here, lantern, out, dt);
    }
}

#[cfg(test)]
mod tests {
    use super::super::dark::tests::here;
    use super::*;

    #[test]
    fn a_burst_as_it_strikes_catches_it_and_costs_nothing() {
        let mut shades = Shades::default();
        let mut lantern = Lantern::default();
        let mut h = here([0.0; 3]);
        h.dark = 1.0;
        shades.call(Kind::Shade, [0.0, 0.0, 6.0], 0);
        let mut held = false;
        for _ in 0..1200 {
            let mut out = Out::default();
            // Pressed as its eyes flash, and let go.
            let press = shades.all[0].glint > 0.95 && !held;
            held = press;
            lantern.step(press, 0, &h, true, &mut out, 1.0 / 60.0);
            shades.step(&h, &lantern, &[], 0, true, &mut out, 1.0 / 60.0);
            let was = lantern.flame;
            lantern.suffer(&h, &mut out);
            if out.caught {
                assert!(lantern.flame - was > FLARE_COST * 0.9);
                assert!(shades.all.is_empty() || shades.all[0].caught > 2.0);
                return;
            }
            assert!(out.hurt <= 0.0, "it struck first");
        }
        panic!("it never struck");
    }

    #[test]
    fn who_never_throws_light_gets_to_every_beacon_in_the_end() {
        for land in 0..6 {
            for k in 0..6 {
                let b = [0.0, 0.0, 0.0];
                let mut beacons = vec![([5000.0, 0.0, 5000.0], true); 6];
                beacons[k] = (b, false);
                let mut shades = Shades::default();
                let mut h = here(b);
                h.land = land;
                h.at = b;
                let mut tries = 0;
                loop {
                    shades.wake(&h, &beacons);
                    if shades.keeping(k) == 0 {
                        break;
                    }
                    assert!(shades.fed(h.at, land));
                    shades.clear();
                    tries += 1;
                    assert!(tries <= 9, "land {land}, beacon {k}");
                }
            }
        }
    }

    fn run(shades: &mut Shades, lantern: &mut Lantern, h: &mut Now, light: bool, secs: f64) -> Out {
        let mut all = Out::default();
        for _ in 0..(secs * 60.0) as usize {
            let dt = 1.0 / 60.0;
            h.clock += dt;
            let mut out = Out::default();
            lantern.step(light, 0, h, true, &mut out, dt);
            if light {
                // Kept on the nearest.
                if let Some(s) = shades.all.first() {
                    h.view = toward(h.at, s.at);
                }
            }
            shades.step(h, lantern, &[], 200, true, &mut out, dt);
            lantern.suffer(h, &mut out);
            all.hurt += out.hurt;
            all.purse += out.purse;
            all.released.append(&mut out.released);
        }
        all
    }

    #[test]
    fn a_shade_hurts_who_stands_still_and_the_beam_lets_it_go() {
        let mut h = here([0.0; 3]);
        let mut s = Shades::default();
        s.call(Kind::Shade, [0.0, 0.0, 14.0], 0);
        let mut l = Lantern::default();
        let out = run(&mut s, &mut l, &mut h, false, 25.0);
        assert!(out.hurt > 0.0 && l.flame < 100.0);
        let mut l = Lantern::default();
        let out = run(&mut s, &mut l, &mut h, true, 6.0);
        assert_eq!(out.released, [Kind::Shade]);
        assert!(s.all.is_empty());
    }

    #[test]
    fn each_land_has_one_of_its_own_that_hurts_who_does_nothing_and_can_be_let_go() {
        for land in 0..6 {
            let kind = Kind::of(land);
            let mut h = here([0.0; 3]);
            h.land = land;
            // (Turned away: a scarecrow only walks unseen.)
            h.view = PI;
            let mut s = Shades::default();
            s.call(kind, [0.0, 0.0, 14.0], land);
            let mut l = Lantern::default();
            let out = run(&mut s, &mut l, &mut h, false, 25.0);
            assert!(out.hurt > 0.0, "{kind:?} does nothing");
            let mut s = Shades::default();
            s.call(kind, [0.0, 0.0, 9.0], land);
            h.power = Power::of(200.0, 1.4);
            let mut l = Lantern::default();
            l.flame = 200.0;
            let out = run(&mut s, &mut l, &mut h, true, 20.0);
            let last = out.released.last() == Some(&kind);
            assert!(last && s.all.is_empty(), "{kind:?} stays");
        }
    }

    #[test]
    fn a_scarecrow_stands_while_it_is_looked_at() {
        let mut h = here([0.0; 3]);
        let mut s = Shades::default();
        s.call(Kind::Straw, [0.0, 0.0, 14.0], 0);
        let mut l = Lantern::default();
        let out = run(&mut s, &mut l, &mut h, false, 12.0);
        assert!(out.hurt <= 0.0 && flat(s.all[0].at, h.at) > 13.5);
    }

    #[test]
    fn what_a_thief_takes_comes_back_when_it_is_caught() {
        let mut h = here([0.0; 3]);
        h.view = PI;
        let mut s = Shades::default();
        s.call(Kind::Thief, [0.0, 0.0, 12.0], 2);
        let mut l = Lantern::default();
        let mut taken = 0;
        for _ in 0..600 {
            taken += run(&mut s, &mut l, &mut h, false, 0.02).purse;
            if taken < 0 {
                break;
            }
        }
        assert!(taken < 0);
        let mut back = 0;
        for _ in 0..200 {
            // Hard on its heels.
            if let Some(t) = s.all.first() {
                h.at = [t.at[0], 0.0, t.at[2] - 3.0];
            }
            back += run(&mut s, &mut l, &mut h, true, 0.05).purse;
        }
        assert_eq!(taken + back, 0);
    }
}
