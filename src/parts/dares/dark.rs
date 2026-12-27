//! The lantern against the dark: its light thrown as a flare or a beam, and
//! what the dark throws back. This, the shades, the great ones and the
//! trials know nothing of how the game is drawn or saved: each step is told
//! how things are ([`Now`]) and says what came of it ([`Out`]).

use super::shades;

/// A place in the land: east, up, north.
pub type Place = [f64; 3];

/// How you are getting about.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Going {
    #[default]
    Foot,
    Glide,
    Horse,
    Boat,
}

/// What the lantern can do: see [`Power::of`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Power {
    /// The most flame it holds.
    pub flame: f64,
    /// How far off its light alone holds a shade (m), the flame being full.
    pub reach: f64,
    /// What the thrown beam takes from a shade each second, and how far it
    /// carries.
    pub burn: f64,
    pub throw: f64,
    /// A flare: how far it bursts, and what it takes from each shade there.
    pub flare: f64,
    pub flare_burn: f64,
    /// Flame that comes back by itself each second, out of danger.
    pub mend: f64,
}

impl Power {
    /// From how much light the lantern holds, and how far it shines (1 as
    /// it comes).
    pub fn of(holds: f64, shine: f64) -> Power {
        Power {
            flame: holds,
            reach: 4.6 * shine,
            burn: 26.0 * shine.powf(1.4),
            throw: 13.0 * shine.sqrt(),
            flare: 8.0 * shine.sqrt(),
            flare_burn: 30.0 * shine.powf(1.4),
            mend: 2.5 * holds / 100.0,
        }
    }
}

impl Default for Power {
    fn default() -> Power {
        Power::of(100.0, 1.0)
    }
}

/// How things are, at each step.
pub struct Now<'a> {
    pub land: usize,
    pub at: Place,
    pub v: Place,
    pub going: Going,
    /// The way you look (radians).
    pub view: f64,
    /// The top of the land, or of the water where it is under that.
    pub ground: &'a dyn Fn(f64, f64) -> f64,
    /// The beacons that burn, and the middles of villages: no shade bears
    /// the one or goes near the other.
    pub fires: &'a [Place],
    pub havens: &'a [Place],
    /// 0 by day, 1 at night.
    pub dark: f64,
    pub power: Power,
    pub clock: f64,
}

impl Now<'_> {
    /// How high over the ground they are.
    pub fn up(&self) -> f64 {
        self.at[1] - (self.ground)(self.at[0], self.at[2])
    }
    pub fn on(&self, x: f64, z: f64) -> Place {
        [x, (self.ground)(x, z), z]
    }
    /// How far off the nearest burning beacon is.
    pub fn fire(&self, p: Place) -> f64 {
        self.fires
            .iter()
            .map(|f| flat(*f, p))
            .fold(f64::MAX, f64::min)
    }
    /// How far off the middle of the nearest village is.
    pub fn haven(&self, p: Place) -> f64 {
        self.havens
            .iter()
            .map(|h| flat(*h, p))
            .fold(f64::MAX, f64::min)
    }
}

/// What came of a step.
#[derive(Default, Debug)]
pub struct Out {
    /// For the page, as the game's own events are.
    pub say: Vec<String>,
    /// Flame lost to blows, and the way they push (m/s).
    pub hurt: f64,
    pub knock: [f64; 2],
    /// Flame the cold of one near by has drawn off: it never takes the last.
    pub chill: f64,
    /// Flame given.
    pub mend: f64,
    /// Shades let go: which kind.
    pub released: Vec<shades::Kind>,
    /// One was caught as it struck: time drags for a moment.
    pub caught: bool,
    /// Glims a thief has taken (below nought) or given up again.
    pub purse: i64,
}

impl Out {
    pub fn say(&mut self, what: impl Into<String>) {
        self.say.push(what.into());
    }
    pub fn blow(&mut self, hurt: f64, from: Place, to: Place, push: f64) {
        self.hurt += hurt;
        let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
        let d = dx.hypot(dz).max(0.1);
        self.knock[0] += dx / d * push;
        self.knock[1] += dz / d * push;
    }
}

pub fn flat(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

pub fn far(a: Place, b: Place) -> f64 {
    flat(a, b).hypot(a[1] - b[1])
}

pub fn wrap(a: f64) -> f64 {
    use std::f64::consts::{PI, TAU};
    (a + PI).rem_euclid(TAU) - PI
}

pub fn ease(from: f64, to: f64, rate: f64, dt: f64) -> f64 {
    from + (to - from) * (1.0 - (-rate * dt).exp())
}

/// The way from `a` to `b`, as a heading.
pub fn toward(a: Place, b: Place) -> f64 {
    (b[0] - a[0]).atan2(b[2] - a[2])
}

/// Numbers with no pattern to them, the same each run.
#[derive(Clone, Debug)]
pub struct Dice(u64);

impl Default for Dice {
    fn default() -> Dice {
        Dice(0x9e37_79b9_7f4a_7c15)
    }
}

impl Dice {
    /// Others, but the same for the same `seed`.
    pub fn seeded(seed: u64) -> Dice {
        let mut dice = Dice((seed + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            dice.roll();
        }
        dice
    }
    pub fn roll(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn between(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.roll()
    }
}

// --- the lantern -----------------------------------------------------------

pub const FLARE_COST: f64 = 22.0;
const BEAM_COST: f64 = 6.5;
/// The lantern never burns its last by being used.
const KEPT: f64 = 8.0;
/// Held longer than this, it is a beam and not a flare (s).
const TAP: f64 = 0.22;
pub const FLARE_LASTS: f64 = 0.55;

/// The lantern's flame, and what is being done with it.
#[derive(Clone, Debug)]
pub struct Lantern {
    pub flame: f64,
    held: f64,
    /// The beam is being thrown.
    pub beam: bool,
    /// Seconds since the last flare.
    pub flared: f64,
    /// A flare went off this step.
    pub burst: bool,
    /// It was a paper one: twice the strength, and no light spent.
    pub white: bool,
    /// Seconds since the last blow.
    pub sore: f64,
    /// What the beam has found near where it was pointed: it bends to it.
    pub mark: Option<Place>,
}

impl Default for Lantern {
    fn default() -> Lantern {
        Lantern {
            flame: 100.0,
            held: 0.0,
            beam: false,
            flared: 99.0,
            burst: false,
            white: false,
            sore: 99.0,
            mark: None,
        }
    }
}

impl Lantern {
    /// `light`: whether the player holds the button for it.
    /// `paper` is how many paper flares there are: a tap burns one of those
    /// first, and it reaches further.
    pub fn step(
        &mut self,
        light: bool,
        paper: u32,
        here: &Now,
        danger: bool,
        out: &mut Out,
        dt: f64,
    ) {
        self.flared += dt;
        self.sore += dt;
        self.burst = false;
        let was = self.beam;
        self.beam = false;
        if light {
            self.held += dt;
            if self.held > TAP && self.flame > KEPT {
                self.beam = true;
                self.flame = (self.flame - BEAM_COST * dt).max(KEPT);
                if !was {
                    out.say("sound:beam");
                }
            }
        } else {
            if self.held > 0.0 && self.held <= TAP && self.flared > 0.9 {
                if paper > 0 {
                    self.flared = 0.0;
                    self.burst = true;
                    self.white = true;
                    out.say("sound:flare");
                } else if self.flame > FLARE_COST * 0.6 {
                    self.white = false;
                    self.flame = (self.flame - FLARE_COST).max(KEPT);
                    self.flared = 0.0;
                    self.burst = true;
                    out.say("sound:flare");
                } else {
                    out.say("sound:dull");
                    out.say("low");
                }
            }
            self.held = 0.0;
        }
        // It comes back slowly, once left alone. (By a fire the game itself
        // fills it.)
        if !self.beam && self.sore > 3.0 {
            let k = if danger { 0.35 } else { 1.0 };
            self.flame += here.power.mend * k * dt;
        }
        self.flame = self.flame.min(here.power.flame);
    }

    /// Take the blows of this step: whether the flame went out.
    pub fn suffer(&mut self, here: &Now, out: &mut Out) -> bool {
        self.flame = (self.flame + out.mend).min(here.power.flame);
        self.flame = (self.flame - out.chill).max(self.flame.min(KEPT));
        if out.hurt <= 0.0 {
            return false;
        }
        if self.sore < 0.7 {
            // (Still reeling from the last.)
            out.hurt = 0.0;
            out.knock = [0.0; 2];
            return false;
        }
        self.sore = 0.0;
        self.flame -= out.hurt;
        out.say("hurt");
        out.say("sound:hurt");
        if self.flame <= 0.0 {
            self.flame = 0.0;
            return true;
        }
        false
    }

    /// Which way the beam goes: at what it has found, or as you look.
    pub fn aim(&self, here: &Now) -> f64 {
        self.mark.map_or(here.view, |p| toward(here.at, p))
    }

    /// How far the last flare bursts.
    pub fn wide(&self, power: &Power) -> f64 {
        power.flare * if self.white { 1.6 } else { 1.0 }
    }

    /// How far off its light holds a shade.
    pub fn holds(&self, power: &Power) -> f64 {
        power.reach * (0.35 + 0.65 * self.flame / power.flame.max(1.0))
    }

    /// What the light takes, this step, from something `size` round at `p`.
    pub fn burns(&self, here: &Now, p: Place, size: f64, dt: f64) -> f64 {
        let d = flat(here.at, p);
        let mut took = 0.0;
        let level = (p[1] - here.at[1]).abs() < 9.0;
        if self.burst && d < self.wide(&here.power) + size && level {
            took += here.power.flare_burn * if self.white { 2.0 } else { 1.0 };
        }
        if self.beam && d < here.power.throw + size {
            let off = wrap(toward(here.at, p) - self.aim(here)).abs();
            if off < 0.24 + ((0.7 + size) / d.max(0.5)).atan() {
                took += here.power.burn * dt;
            }
        }
        took
    }
}

// --- what is thrown at you --------------------------------------------------

/// Dangers let loose on the land, by a shade or by the great one.
#[derive(Clone, Debug)]
pub enum Hazard {
    /// A ring of dark that runs out along the ground: jump it.
    Wave {
        at: Place,
        r: f64,
        speed: f64,
        reach: f64,
        hurt: f64,
        /// (It takes you once.)
        spent: bool,
        wait: f64,
    },
    /// Hands that come up out of the ground after a moment: be elsewhere.
    Grasp {
        at: Place,
        r: f64,
        age: f64,
        due: f64,
        hurt: f64,
        spent: bool,
    },
    /// A crow that goes round over `round` until `wait`, and then stoops: step
    /// aside, or turn any light on it.
    Crow {
        at: Place,
        v: Place,
        round: Place,
        age: f64,
        wait: f64,
        hurt: f64,
    },
    /// One of a dark flock, running: jump it, or stand in a gap.
    Runner {
        at: Place,
        way: f64,
        speed: f64,
        far: f64,
        hurt: f64,
        spent: bool,
    },
    /// A false light that goes round low over the ground: jump it.
    Ray {
        at: Place,
        way: f64,
        turn: f64,
        left: f64,
        far: f64,
        hurt: f64,
        spent: bool,
    },
    /// The dark closing in from all round: only the light of a burning lamp
    /// keeps it off.
    Dusk {
        at: Place,
        r: f64,
        speed: f64,
        safe: Vec<Place>,
        hurt: f64,
        spent: bool,
    },
    /// Thrown dark: step aside, or burst it with a flare.
    Bolt {
        at: Place,
        v: Place,
        age: f64,
        hurt: f64,
    },
}

/// How far a burning lamp keeps the dark off (m).
pub const SHELTER: f64 = 6.0;

#[derive(Default, Clone, Debug)]
pub struct Hazards(pub Vec<Hazard>);

impl Hazards {
    pub fn step(&mut self, here: &Now, lantern: &Lantern, out: &mut Out, dt: f64) {
        let you = here.at;
        let up = here.up();
        self.0.retain_mut(|h| match h {
            Hazard::Wave {
                at,
                r,
                speed,
                reach,
                hurt,
                spent,
                wait,
            } => {
                if *wait > 0.0 {
                    *wait -= dt;
                    if *wait <= 0.0 {
                        out.say("sound:toll");
                    }
                    return true;
                }
                let was = *r;
                *r += *speed * dt;
                let d = flat(*at, you);
                let level = ((here.ground)(at[0], at[2]) - you[1]).abs() < 9.0;
                // (Over it: it may still catch their landing.)
                if !*spent && level && up < 0.55 && d > was - 0.35 && d < *r + 0.35 {
                    *spent = true;
                    out.blow(*hurt, *at, you, 7.0);
                }
                *r < *reach
            }
            Hazard::Grasp {
                at,
                r,
                age,
                due,
                hurt,
                spent,
            } => {
                let was = *age;
                *age += dt;
                if was < *due && *age >= *due {
                    out.say("sound:grasp");
                }
                if *age >= *due && *age < *due + 0.45 && !*spent && up < 2.2 && flat(*at, you) < *r
                {
                    *spent = true;
                    out.blow(*hurt, *at, you, 5.0);
                }
                *age < *due + 0.9
            }
            Hazard::Crow {
                at,
                v,
                round,
                age,
                wait,
                hurt,
            } => {
                let was = *age;
                *age += dt;
                let (to, pace, turn) = if *age < *wait {
                    let a = toward(*round, *at) + 0.5;
                    let to = [
                        round[0] + 5.5 * a.sin(),
                        round[1] + 6.0,
                        round[2] + 5.5 * a.cos(),
                    ];
                    (to, 9.0, 4.0)
                } else {
                    if was < *wait {
                        out.say("sound:caw");
                    }
                    // (It cannot turn sharply once it stoops.)
                    let turn = if *age < *wait + 1.3 { 2.6 } else { 0.0 };
                    ([you[0], you[1] + 1.0, you[2]], 13.0, turn)
                };
                let d = far(*at, to).max(0.3);
                for k in 0..3 {
                    v[k] = ease(v[k], (to[k] - at[k]) / d * pace, turn, dt);
                    at[k] += v[k] * dt;
                }
                if lantern.burns(here, *at, 0.5, dt) > 0.0 {
                    out.say("sound:burst");
                    return false;
                }
                if far([you[0], you[1] + 1.0, you[2]], *at) < 0.95 {
                    out.blow(*hurt, [at[0] - v[0], 0.0, at[2] - v[2]], you, 4.0);
                    return false;
                }
                *age < *wait + 3.5 && at[1] > (here.ground)(at[0], at[2]) - 0.2
            }
            Hazard::Runner {
                at,
                way,
                speed,
                far,
                hurt,
                spent,
            } => {
                at[0] += way.sin() * *speed * dt;
                at[2] += way.cos() * *speed * dt;
                at[1] = (here.ground)(at[0], at[2]);
                *far -= *speed * dt;
                if !*spent && up < 0.75 && flat(*at, you) < 1.15 {
                    *spent = true;
                    out.blow(*hurt, *at, you, 7.0);
                }
                *far > 0.0
            }
            Hazard::Ray {
                at,
                way,
                turn,
                left,
                far,
                hurt,
                spent,
            } => {
                let (was, bearing, d) = (*way, toward(*at, you), flat(*at, you));
                *way += *turn * dt;
                *left -= dt;
                // Whether it went over them in this step, or stands on them.
                let gone = wrap(bearing - was) * turn.signum();
                let over = gone > -0.45 / d.max(1.0) && gone < turn.abs() * dt + 0.45 / d.max(1.0);
                if !*spent && over && up < 0.6 && d > 2.0 && d < *far {
                    *spent = true;
                    out.blow(*hurt, *at, you, 6.0);
                }
                // (Once for each time round.)
                if *spent && gone.abs() > 1.0 {
                    *spent = false;
                }
                *left > 0.0
            }
            Hazard::Dusk {
                at,
                r,
                speed,
                safe,
                hurt,
                spent,
            } => {
                *r -= *speed * dt;
                let kept = safe.iter().any(|p| flat(*p, you) < SHELTER);
                if !*spent && flat(*at, you) > *r {
                    *spent = true;
                    if kept {
                        out.say("sound:burst");
                        out.say("sheltered");
                    } else {
                        out.blow(
                            *hurt,
                            [2.0 * you[0] - at[0], 0.0, 2.0 * you[2] - at[2]],
                            you,
                            3.0,
                        );
                    }
                }
                *r > 0.5
            }
            Hazard::Bolt { at, v, age, hurt } => {
                *age += dt;
                for k in 0..3 {
                    at[k] += v[k] * dt;
                }
                let d = far([you[0], you[1] + 1.0, you[2]], *at);
                if lantern.burst && d < lantern.wide(&here.power) + 1.0 {
                    out.say("sound:burst");
                    return false;
                }
                if d < 1.05 {
                    out.blow(*hurt, [at[0] - v[0], 0.0, at[2] - v[2]], you, 6.0);
                    return false;
                }
                *age < 5.0 && at[1] > (here.ground)(at[0], at[2]) - 0.3
            }
        });
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub fn level(_: f64, _: f64) -> f64 {
        0.0
    }

    pub fn here(at: Place) -> Now<'static> {
        Now {
            land: 0,
            at,
            v: [0.0; 3],
            going: Going::Foot,
            view: 0.0,
            ground: &level,
            fires: &[],
            havens: &[],
            dark: 1.0,
            power: Power::default(),
            clock: 0.0,
        }
    }

    #[test]
    fn a_tap_flares_and_a_hold_throws_a_beam() {
        let h = here([0.0; 3]);
        let mut l = Lantern::default();
        let mut out = Out::default();
        l.step(true, 0, &h, true, &mut out, 0.05);
        l.step(false, 0, &h, true, &mut out, 0.05);
        assert!(l.burst && !l.beam);
        assert!(l.flame < 80.0);
        for _ in 0..10 {
            l.step(true, 0, &h, true, &mut out, 0.05);
        }
        assert!(l.beam);
        // Straight ahead burns; behind does not.
        assert!(l.burns(&h, [0.0, 0.0, 8.0], 0.5, 0.1) > 0.0);
        assert_eq!(l.burns(&h, [0.0, 0.0, -8.0], 0.5, 0.1), 0.0);
        // Using it never puts it out.
        for _ in 0..2000 {
            l.step(true, 0, &h, true, &mut out, 0.05);
        }
        assert!(l.flame >= KEPT);
    }

    #[test]
    fn a_ray_and_a_flock_can_be_jumped_and_a_lamp_keeps_the_dark_off() {
        let once = |h: Hazard, you: Place| {
            let h1 = here(you);
            let mut all = Hazards(vec![h]);
            let mut out = Out::default();
            for _ in 0..800 {
                all.step(&h1, &Lantern::default(), &mut out, 0.01);
            }
            assert!(all.0.is_empty());
            out.hurt
        };
        let ray = || Hazard::Ray {
            at: [0.0; 3],
            way: 0.0,
            turn: 1.2,
            left: 4.0,
            far: 30.0,
            hurt: 10.0,
            spent: false,
        };
        assert_eq!(once(ray(), [9.0, 0.0, 0.0]), 10.0);
        assert_eq!(once(ray(), [9.0, 1.0, 0.0]), 0.0);
        let runner = || Hazard::Runner {
            at: [0.0; 3],
            way: 0.0,
            speed: 9.0,
            far: 30.0,
            hurt: 10.0,
            spent: false,
        };
        assert_eq!(once(runner(), [0.4, 0.0, 9.0]), 10.0);
        assert_eq!(once(runner(), [0.4, 1.0, 9.0]), 0.0);
        assert_eq!(once(runner(), [1.5, 0.0, 9.0]), 0.0);
        let dusk = |safe| Hazard::Dusk {
            at: [0.0; 3],
            r: 40.0,
            speed: 12.0,
            safe,
            hurt: 10.0,
            spent: false,
        };
        assert_eq!(once(dusk(vec![]), [3.0, 1.0, 9.0]), 10.0);
        assert_eq!(once(dusk(vec![[0.0, 0.0, 9.0]]), [3.0, 0.0, 9.0]), 0.0);
    }

    #[test]
    fn a_wave_can_be_jumped() {
        for (up, hurt) in [(0.0, true), (1.2, false)] {
            let h = here([6.0, up, 0.0]);
            let mut all = Hazards(vec![Hazard::Wave {
                at: [0.0; 3],
                r: 0.0,
                speed: 9.0,
                reach: 14.0,
                hurt: 18.0,
                spent: false,
                wait: 0.0,
            }]);
            let mut out = Out::default();
            for _ in 0..200 {
                all.step(&h, &Lantern::default(), &mut out, 0.01);
            }
            assert_eq!(out.hurt > 0.0, hurt);
            assert!(all.0.is_empty());
        }
    }
}
