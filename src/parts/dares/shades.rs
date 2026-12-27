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
        }
    }
    pub fn size(self) -> f64 {
        match self {
            Kind::Moth => 0.5,
            Kind::Shade => 1.0,
            Kind::Walker => 2.0,
            Kind::Thief => 0.7,
        }
    }
    fn hp(self) -> f64 {
        match self {
            Kind::Moth => 11.0,
            Kind::Shade => 34.0,
            Kind::Walker => 95.0,
            Kind::Thief => 22.0,
        }
    }
}

impl Shade {
    /// How much of the light it took is loose in it already (0 to 1).
    pub fn worn(&self) -> f64 {
        (1.0 - self.hp / self.full).clamp(0.0, 1.0)
    }
}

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
        1 => vec![Shade; 1 + land.div_ceil(2)],
        2 => vec![Shade; 2 + land / 3],
        3 => vec![Shade, Moth, Moth],
        5 => vec![Moth; 3 + land],
        _ => Vec::new(),
    };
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
            let seen = off < 0.62 && d < here.power.throw + 1.5 && s.there > 0.3 && !s.leaving;
            // (One that makes off with your money comes first.)
            let first = if s.loot > 0 { 0.4 } else { 0.0 };
            seen.then_some(off + 0.03 * d - first)
        };
        let all = self.all.iter().filter_map(|s| Some((worth(s)?, s.at)));
        all.min_by(|a, b| a.0.total_cmp(&b.0)).map(|m| m.1)
    }

    /// Where the nearest to `p` is.
    pub fn nearest(&self, p: Place) -> Option<Place> {
        let away = |s: &&Shade| flat(s.at, p);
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
            0 if pick < 0.6 => vec![Moth, Moth],
            0 => vec![Shade],
            _ if pick < 0.3 => vec![Moth; 3 + here.land / 2],
            _ if pick < 0.5 => vec![Thief],
            _ if pick < 0.8 || here.land < 2 => vec![Shade; 1 + here.land / 2],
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
        let mut striking = self
            .all
            .iter()
            .filter(|s| matches!(s.mood, Mood::Wind(_) | Mood::Dash(..)))
            .count();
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
            let mut took = lantern.burns(here, s.at, 0.5 * size, dt);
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
                }
                if s.caught > 0.0 {
                    took *= 2.0;
                }
                s.hp -= took;
                s.burnt = (s.burnt + 9.0 * dt + if lantern.burst { 1.0 } else { 0.0 }).min(1.0);
                if lantern.burst && s.kind != Kind::Walker && s.caught <= 0.0 {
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
            let slowed = 1.0 - 0.6 * s.burnt;
            let bearing = toward(s.at, you);
            let mut go = (0.0, 0.0);
            let mut face = bearing;
            let head = |a: f64, v: f64| (a.sin() * v, a.cos() * v);
            let ready = d < holds + 3.5 && !airborne && striking < most;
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
                    } else {
                        let stand = match s.kind {
                            Kind::Walker => holds.max(6.0) + 0.5,
                            Kind::Moth => holds + 0.8,
                            _ => holds + 0.4,
                        };
                        let off = d - stand;
                        let (x, z) = head(bearing, (off * 1.6).clamp(-pace, pace));
                        // Round you as it waits.
                        let side = if s.seed % 2.0 < 1.0 { 1.0 } else { -1.0 };
                        let round = if off < 4.0 { 0.42 * pace } else { 0.0 };
                        let (sx, sz) = head(bearing + side * PI / 2.0, round);
                        go = (x + sx, z + sz);
                        if s.wait < 0.0 && ready && s.there > 0.9 {
                            striking += 1;
                            s.mood = Mood::Wind(match s.kind {
                                Kind::Moth => 0.4,
                                Kind::Walker => 1.15,
                                _ => 0.8,
                            });
                            out.say(match s.kind {
                                Kind::Walker => "sound:groan",
                                Kind::Moth => "sound:flit",
                                _ => "sound:hiss",
                            });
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
                        if s.kind == Kind::Walker {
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
                            s.mood = Mood::Reel(2.0);
                        } else {
                            // Where you will be.
                            let lead = 0.35;
                            let to = [you[0] + here.v[0] * lead, 0.0, you[2] + here.v[2] * lead];
                            let t = if s.kind == Kind::Moth { 0.7 } else { 0.6 };
                            s.mood = Mood::Dash(t, toward(s.at, to), false);
                        }
                    }
                }
                Mood::Dash(t, way, hit) => {
                    rear = 0.6;
                    face = way;
                    go = head(way, 12.0 * quick * slowed);
                    let mut hit = hit;
                    if !hit && d < 1.15 && here.up() < 2.0 + size {
                        hit = true;
                        let hurt = if s.kind == Kind::Moth { 7.0 } else { 15.0 };
                        out.blow(hurt + 1.5 * here.land as f64, s.at, you, 6.0);
                    }
                    s.mood = if t > dt {
                        Mood::Dash(t - dt, way, hit)
                    } else {
                        Mood::Reel(if s.kind == Kind::Moth { 0.5 } else { 1.2 })
                    };
                }
                Mood::Reel(t) => {
                    if lantern.flared < 0.4 && s.caught <= 0.0 {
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
        self.all.retain(|s| {
            if s.hp <= 0.0 {
                if let Some(k) = s.den {
                    done[k].push(s.kind);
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
