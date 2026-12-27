//! What is heard close by: a fire burning, and a village going about its
//! day.

use super::calls::{rasp, swell, Filter, Rng, Strip, Tuning, RATE};
use super::mix::{panned, Bed, Drift, Heard, Level, Voice, BLOCK_SECS};
use std::f32::consts::TAU;

/// A great fire: its draught, and the wood in it giving way.
pub struct Fire {
    roar: Bed,
    flicker: Drift,
    level: Level,
    pops: Vec<Pop>,
}

struct Pop {
    age: f32,
    loud: f32,
    dies: f32,
    pan: [f32; 2],
    tuned: Tuning,
    body: Filter,
}

impl Fire {
    pub fn new(seed: u32) -> Fire {
        Fire {
            roar: Bed::new(seed),
            flicker: Drift::new(0.16),
            level: Level::default(),
            pops: Vec::new(),
        }
    }

    pub fn add(&mut self, out: &mut [[f32; 2]], loud: f32, side: f32, r: &mut Rng) {
        let v = self.flicker.step(r);
        let pan = 0.7 * side;
        self.roar.add(
            out,
            150.0 + 90.0 * v,
            0.6,
            700.0,
            loud * 0.13 * (0.55 + 0.6 * v),
            pan,
        );
        self.level.set(loud);
        if self.level.silent() {
            self.pops.clear();
            return;
        }
        // They come in flurries.
        if r.within(0.0, 1.0) < BLOCK_SECS * (4.0 + 26.0 * v * v) {
            let hard = r.within(0.05, 1.0).powi(3);
            self.pops.push(Pop {
                age: -r.within(0.0, BLOCK_SECS),
                loud: 0.05 + 0.5 * hard,
                dies: r.within(0.0008, 0.002) + 0.006 * hard,
                pan: panned((pan + r.within(-0.25, 0.25)).clamp(-1.0, 1.0)),
                tuned: Tuning::new(r.within(900.0, 4200.0) * (1.0 - 0.5 * hard), 1.6),
                body: Filter::default(),
            });
        }
        for o in out {
            let g = self.level.next();
            for p in &mut self.pops {
                p.age += 1.0 / RATE;
                if p.age > 0.0 {
                    let x = r.noise() * (-p.age / p.dies).exp();
                    let v = g * p.loud * p.body.run(x, &p.tuned).band;
                    o[0] += v * p.pan[0];
                    o[1] += v * p.pan[1];
                }
            }
        }
        self.pops.retain(|p| p.age < 0.06);
    }
}

/// What goes on in a village.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doing {
    /// A smith at the anvil.
    Hammer,
    /// Wood being split.
    Chop,
    Hens,
    Rooster,
    Dog,
    /// A bell in a small tower, telling the hour.
    Bell,
    /// Someone home late: a knock, and a latch.
    Door,
    /// Lines tapping on a mast.
    Rigging,
    /// A glass bell in the wind.
    WindBell,
    /// Bamboo that fills with water, tips and knocks.
    Bamboo,
    /// The night watch's two sticks.
    Clappers,
    /// A cartwheel, dry on its axle.
    Cart,
}

use Doing::*;
/// Each land's, by day, at dusk and by night, and how long it is between one
/// and the next (s).
type Day = [&'static [(Doing, f32)]; 3];
const DOINGS: [Day; 6] = [
    [
        &[
            (Hammer, 16.0),
            (Hens, 9.0),
            (Chop, 24.0),
            (Dog, 45.0),
            (Rooster, 70.0),
            (Cart, 38.0),
        ],
        &[
            (Hens, 16.0),
            (Dog, 34.0),
            (Bell, 75.0),
            (Door, 30.0),
            (Cart, 40.0),
        ],
        &[(Dog, 48.0), (Door, 34.0), (Bell, 110.0)],
    ],
    [
        &[
            (Rigging, 9.0),
            (Hammer, 24.0),
            (Hens, 14.0),
            (Bell, 90.0),
            (Cart, 44.0),
        ],
        &[(Rigging, 11.0), (Bell, 70.0), (Door, 32.0), (Dog, 50.0)],
        &[(Rigging, 15.0), (Door, 34.0), (Bell, 110.0)],
    ],
    [
        &[
            (Chop, 13.0),
            (Hammer, 28.0),
            (Dog, 42.0),
            (Rooster, 80.0),
            (Bell, 100.0),
        ],
        &[(Chop, 22.0), (Bell, 60.0), (Dog, 40.0), (Door, 32.0)],
        &[(Door, 34.0), (Dog, 55.0), (Bell, 100.0)],
    ],
    [
        &[
            (Rigging, 7.0),
            (Hammer, 22.0),
            (Hens, 20.0),
            (Bell, 85.0),
            (Cart, 36.0),
        ],
        &[(Rigging, 9.0), (Bell, 65.0), (Door, 28.0), (Dog, 50.0)],
        &[(Rigging, 13.0), (Door, 34.0), (Dog, 60.0)],
    ],
    [
        &[(WindBell, 8.0), (Bamboo, 15.0), (Chop, 38.0), (Hens, 30.0)],
        &[(WindBell, 8.0), (Bamboo, 16.0), (Door, 40.0)],
        &[(WindBell, 13.0), (Bamboo, 19.0), (Clappers, 30.0)],
    ],
    [
        &[(Chop, 14.0), (Hammer, 26.0), (Dog, 26.0), (Bell, 95.0)],
        &[(Chop, 20.0), (Dog, 32.0), (Bell, 65.0), (Door, 32.0)],
        &[(Dog, 44.0), (Door, 32.0), (Bell, 90.0)],
    ],
];

/// A few people talking, too far off for the words.
struct Talk {
    r: Rng,
    turn: f32,
    pitch: f32,
    left: f32,
    /// The syllable now: how loud, and its two resonances.
    loud: f32,
    level: f32,
    vowel: [f32; 2],
    body: [Filter; 2],
    dull: f32,
    pan: [f32; 2],
    home: f32,
}

impl Talk {
    fn new(seed: u32, home: f32, pan: f32) -> Talk {
        Talk {
            r: Rng::new(seed),
            turn: 0.0,
            pitch: home,
            left: 0.0,
            loud: 0.0,
            level: 0.0,
            vowel: [500.0, 1200.0],
            body: Default::default(),
            dull: 0.0,
            pan: panned(pan),
            home,
        }
    }

    fn add(&mut self, out: &mut [[f32; 2]], loud: f32) {
        self.left -= BLOCK_SECS;
        if self.left <= 0.0 {
            let r = &mut self.r;
            // A syllable; now and then the end of what they had to say.
            let quiet = r.below(9) == 0;
            self.left = if quiet {
                r.within(0.7, 3.2)
            } else {
                r.within(0.11, 0.24)
            };
            self.loud = if quiet { 0.0 } else { r.within(0.45, 1.0) };
            self.pitch = if quiet {
                self.home * r.within(1.0, 1.2)
            } else {
                (self.pitch * r.within(0.94, 1.045)).clamp(self.home * 0.8, self.home * 1.35)
            };
            let vowels = [
                [320.0, 850.0],
                [430.0, 1650.0],
                [620.0, 1100.0],
                [480.0, 900.0],
                [300.0, 1900.0],
            ];
            self.vowel = vowels[r.below(5)];
        }
        let shut = if self.left < 0.035 { 0.15 } else { 1.0 };
        let tuned = self.vowel.map(|f| Tuning::new(f, 4.0));
        for o in out {
            self.level += (self.loud * shut - self.level) * 0.0009;
            self.turn += self.pitch / RATE;
            let click = if self.turn >= 1.0 { 9.0 } else { 0.0 };
            self.turn = self.turn.fract();
            let x = click + 0.12 * self.r.noise();
            let v = self.body[0].run(x, &tuned[0]).band + 0.4 * self.body[1].run(x, &tuned[1]).band;
            self.dull += (v - self.dull) * 0.11;
            let v = self.dull * self.level * loud;
            o[0] += v * self.pan[0];
            o[1] += v * self.pan[1];
        }
    }
}

#[derive(Default)]
pub struct Near {
    place: Option<(usize, usize)>,
    waiting: Vec<(Doing, f32, f32)>,
    talk: Vec<Talk>,
}

impl Near {
    pub fn add(
        &mut self,
        out: &mut [[f32; 2]],
        h: &Heard,
        land: f32,
        to: &mut Vec<Voice>,
        r: &mut Rng,
    ) {
        if h.village <= 0.02 {
            return;
        }
        let place = (h.land_no.min(5), h.hour.min(2));
        if self.place != Some(place) {
            self.place = Some(place);
            self.waiting = DOINGS[place.0][place.1]
                .iter()
                .map(|&(what, every)| (what, every, r.within(0.05, 0.8) * every))
                .collect();
        }
        if self.talk.is_empty() {
            for (home, pan) in [(112.0, -0.5), (205.0, 0.35), (138.0, 0.7)] {
                self.talk.push(Talk::new(r.bits(), home, pan));
            }
        }
        // Fewer are about by night.
        let about = [1.0, 0.9, 0.35][place.1] * h.village * land * 0.02;
        for t in &mut self.talk {
            t.add(out, about);
        }
        for (what, every, left) in &mut self.waiting {
            *left -= BLOCK_SECS;
            if *left > 0.0 || to.len() > 16 {
                continue;
            }
            *left = *every * r.within(0.5, 1.5);
            let (loud, near, off, echo) = what.range();
            // Further the further out you are.
            let dist = r.within(near, off) + 50.0 * (1.0 - h.village);
            let a = r.within(-1.4, 1.4);
            to.push(Voice::new(
                what.heard(r),
                loud * (0.35 + 0.65 * h.village),
                dist * a.cos(),
                dist * a.sin(),
                echo,
            ));
        }
    }
}

impl Doing {
    /// As `Caller::range`: how loud, from how near to how far, and its echo.
    fn range(self) -> (f32, f32, f32, f32) {
        match self {
            Hammer => (0.07, 20.0, 55.0, 0.5),
            Chop => (0.12, 18.0, 55.0, 0.5),
            Hens => (0.045, 10.0, 30.0, 0.1),
            Rooster => (0.07, 30.0, 80.0, 0.5),
            Dog => (0.09, 40.0, 110.0, 0.7),
            Bell => (0.13, 50.0, 110.0, 0.6),
            Door => (0.09, 10.0, 30.0, 0.25),
            Rigging => (0.04, 15.0, 45.0, 0.3),
            WindBell => (0.04, 6.0, 25.0, 0.4),
            Bamboo => (0.12, 12.0, 35.0, 0.5),
            Clappers => (0.12, 40.0, 110.0, 0.9),
            Cart => (0.03, 14.0, 35.0, 0.1),
        }
    }

    fn heard(self, r: &mut Rng) -> Vec<f32> {
        let mut s = Strip::default();
        match self {
            Hammer => {
                let f = r.within(1250.0, 1500.0);
                let ring = [
                    (1.0, 0.5, 0.12),
                    (1.62, 0.8, 0.2),
                    (2.71, 0.6, 0.11),
                    (4.05, 0.35, 0.05),
                    (5.9, 0.2, 0.02),
                ];
                let mut t = 0.0;
                for _ in 0..3 + r.below(5) {
                    s.struck(t, f, r.within(0.7, 1.0), &ring);
                    thud(&mut s, t, 300.0, 0.02, 0.8, r);
                    // It falls back once by itself.
                    if r.below(3) > 0 {
                        s.struck(t + 0.17, f * 1.01, 0.22, &ring);
                    }
                    t += r.within(0.52, 0.66);
                }
            }
            Chop => {
                let mut t = 0.0;
                for _ in 0..2 + r.below(3) {
                    thud(&mut s, t, r.within(420.0, 560.0), 0.028, 1.0, r);
                    thud(&mut s, t + 0.004, 160.0, 0.05, 0.8, r);
                    // The two halves, falling.
                    if r.below(2) == 0 {
                        thud(&mut s, t + 0.28, 700.0, 0.02, 0.35, r);
                        thud(&mut s, t + 0.37, 820.0, 0.02, 0.25, r);
                    }
                    t += r.within(1.3, 1.9);
                }
            }
            Hens => {
                let mut t = 0.0;
                for _ in 0..3 + r.below(6) {
                    let f = r.within(330.0, 430.0);
                    let len = r.within(0.06, 0.11);
                    rasp(
                        &mut s,
                        t,
                        len,
                        f * 1.1,
                        f * 0.85,
                        r.within(0.4, 1.0),
                        [900.0, 1900.0],
                        0.15,
                        r,
                    );
                    t += r.within(0.13, 0.5);
                }
                if r.below(3) == 0 {
                    let f = r.within(480.0, 560.0);
                    rasp(
                        &mut s,
                        t,
                        0.42,
                        f * 0.8,
                        f * 1.25,
                        0.9,
                        [1000.0, 2100.0],
                        0.12,
                        r,
                    );
                }
            }
            Rooster => {
                let f = r.within(500.0, 560.0);
                let mut t = 0.0;
                for (len, a, b) in [
                    (0.16, 1.0, 1.25),
                    (0.13, 1.3, 1.35),
                    (0.32, 1.45, 1.8),
                    (0.85, 1.7, 1.05),
                ] {
                    let hoarse = &[0.8, 0.6, 0.4, 0.22, 0.1];
                    s.tone(
                        t,
                        len,
                        |u| f * (a + (b - a) * u),
                        |u| 0.9 * swell(u),
                        hoarse,
                    );
                    t += len + 0.03;
                }
            }
            Dog => {
                let f = r.within(230.0, 420.0);
                let mut t = 0.0;
                for _ in 0..2 + r.below(4) {
                    let loud = r.within(0.7, 1.0);
                    rasp(
                        &mut s,
                        t,
                        0.13,
                        f * 1.25,
                        f * 0.75,
                        loud,
                        [f * 2.4, f * 4.6],
                        0.5,
                        r,
                    );
                    t += r.within(0.24, 0.6);
                }
            }
            Bell => {
                let f = r.within(410.0, 470.0);
                let bell = [
                    (0.5, 0.35, 1.7),
                    (1.0, 1.0, 1.3),
                    (1.19, 0.5, 0.9),
                    (1.5, 0.3, 0.7),
                    (2.0, 0.6, 0.6),
                    (2.74, 0.25, 0.3),
                    (4.1, 0.12, 0.12),
                ];
                for k in 0..3 + r.below(3) {
                    s.struck(k as f32 * 1.55, f, r.within(0.85, 1.0), &bell);
                }
            }
            Door => {
                let f = r.within(190.0, 260.0);
                for (t, loud) in [(0.0, 0.8), (0.21, 1.0), (0.4, 0.75)] {
                    thud(&mut s, t, f, 0.03, loud, r);
                }
                // The latch, and the hinge.
                for (t, loud) in [(1.35, 0.4), (1.43, 0.55)] {
                    s.struck(t, 1900.0, loud, &[(1.0, 0.6, 0.012), (2.3, 0.5, 0.008)]);
                }
                let g = r.within(290.0, 360.0);
                rasp(
                    &mut s,
                    1.55,
                    0.55,
                    g,
                    g * 1.5,
                    0.2,
                    [1250.0, 2600.0],
                    0.05,
                    r,
                );
                thud(&mut s, 2.6, 130.0, 0.05, 0.9, r);
            }
            Rigging => {
                let f = r.within(1700.0, 2500.0);
                let mut t = 0.0;
                for _ in 0..2 + r.below(5) {
                    s.struck(
                        t,
                        f,
                        r.within(0.3, 1.0),
                        &[(1.0, 1.0, 0.07), (2.4, 0.5, 0.04), (3.9, 0.25, 0.02)],
                    );
                    t += r.within(0.16, 0.7);
                }
            }
            WindBell => {
                let f = r.within(2100.0, 2700.0);
                let mut t = 0.0;
                for _ in 0..1 + r.below(4) {
                    s.struck(
                        t,
                        f,
                        r.within(0.3, 1.0),
                        &[(1.0, 1.0, 0.9), (1.003, 0.5, 0.8), (2.71, 0.25, 0.2)],
                    );
                    t += r.within(0.18, 0.9);
                }
            }
            Bamboo => {
                // The water it lets go, then the knock.
                let mut t = 0.0;
                for _ in 0..14 {
                    let f = r.within(900.0, 1900.0);
                    s.whistle(t, 0.03, f, f * 1.35, r.within(0.03, 0.1));
                    t += r.within(0.02, 0.05);
                }
                s.struck(
                    t + 0.12,
                    r.within(410.0, 470.0),
                    1.0,
                    &[(1.0, 1.0, 0.055), (2.6, 0.5, 0.025), (5.1, 0.25, 0.01)],
                );
                thud(&mut s, t + 0.12, 300.0, 0.02, 0.4, r);
            }
            Clappers => {
                let f = r.within(1150.0, 1300.0);
                for t in [0.0, 0.62] {
                    s.struck(
                        t,
                        f,
                        1.0,
                        &[(1.0, 1.0, 0.05), (2.3, 0.55, 0.03), (3.7, 0.25, 0.015)],
                    );
                }
            }
            Cart => {
                let f = r.within(420.0, 560.0);
                for k in 0..4 {
                    let t = k as f32 * 0.95;
                    let g = f * r.within(0.96, 1.04);
                    s.tone(
                        t,
                        0.5,
                        |u| {
                            g * (1.0 + 0.22 * (u * std::f32::consts::PI).sin())
                                * (1.0 + 0.01 * (u * 21.0 * TAU).sin())
                        },
                        |u| swell(u) * 0.5,
                        &[0.7, 0.5, 0.35, 0.2],
                    );
                    thud(&mut s, t + 0.6, 95.0, 0.05, 0.6, r);
                }
            }
        }
        s.done()
    }
}

/// Something dull and heavy, or wooden.
fn thud(s: &mut Strip, at: f32, f: f32, dies: f32, loud: f32, r: &mut Rng) {
    let first = (at * RATE) as usize;
    let n = (dies * 7.0 * RATE) as usize;
    if s.0.len() < first + n {
        s.0.resize(first + n, 0.0);
    }
    let t = Tuning::new(f, 3.0);
    let mut body = Filter::default();
    for (i, o) in s.0[first..first + n].iter_mut().enumerate() {
        let u = i as f32 / RATE;
        let x = r.noise() * (-u / 0.004).exp() * 3.0;
        let rung = (u * f * TAU).sin() * (-u / dies).exp() * (u / 0.001).min(1.0);
        *o += loud * (0.8 * rung + body.run(x, &t).band);
    }
}
