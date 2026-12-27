//! What the land sounds like, worked out as it plays: the air at your
//! speed, the leaves, the water and whoever calls. `Mixer::block` makes the
//! next hundredth of a second of it from what is going on (`Heard`), always
//! moving gently from one state to the next, so nothing clicks or jumps.
//! From VeloForge, without its bike.

use super::calls::{self, Caller, Filter, Rng, Tuning, RATE};
use super::near::{Fire, Near};
use std::f32::consts::{FRAC_PI_4, TAU};
/// Frames in a block (a hundredth of a second), each a left and a right.
pub const BLOCK: usize = 480;
pub const BLOCK_SECS: f32 = BLOCK as f32 / RATE;
/// How loud the ride is, turned right up: at the usual volume, about as
/// loud as the background of a game, under music and the beeps.
const LOUD: f32 = 2.2;

/// What a scenery sounds like (one entry each in `scenery.rs`).
#[derive(Debug, PartialEq)]
pub struct Sounds {
    /// Wind in leaves, and running water nearby (0 to 1).
    pub leaves: f32,
    pub brook: f32,
    /// Who calls by day, at sunset and at night, and how long it is on
    /// average between one call of theirs and the next (s).
    pub callers: [&'static [(Caller, f32)]; 3],
}

/// The water a scenery has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shore {
    Lake,
    Sea,
}

/// What the ride is doing, as far as it can be heard.
#[derive(Debug, Clone, Copy)]
pub struct Heard {
    /// How loud the wind is, and the land around you.
    pub wind: f32,
    pub land: f32,
    /// The clock is running (else only the land is heard, softer).
    pub riding: bool,
    /// Metres a second.
    pub speed: f32,
    pub sounds: &'static Sounds,
    /// Day, sunset or night: 0 to 2.
    pub hour: usize,
    /// How hard it rains, 0 to 1.
    pub rain: f32,
    /// How hard it blows, metres a second, whether or not you move.
    pub blow: f32,
    /// The water beside the road, how near it is (0 to 1) and on which
    /// side (-1 left, 1 right).
    pub water: Option<(Shore, f32, f32)>,
    /// How far into a village, and which land's.
    pub village: f32,
    pub land_no: usize,
    /// The nearest fire: how near (0 to 1), and on which side.
    pub fire: (f32, f32),
}

/// Something playing once.
pub struct Voice {
    pub samples: Vec<f32>,
    pub at: usize,
    pub loud: f32,
    /// Where it is: metres ahead of you and to your right. (0, 0) is with
    /// you, in the middle.
    pub ahead: f32,
    pub side: f32,
    pub echo: f32,
    /// Left and right as they were at the end of the last block, and the
    /// high notes the air takes on the way.
    gain: Option<[f32; 2]>,
    dull: f32,
}

impl Voice {
    pub fn new(samples: Vec<f32>, loud: f32, ahead: f32, side: f32, echo: f32) -> Voice {
        Voice {
            samples,
            at: 0,
            loud,
            ahead,
            side,
            echo,
            gain: None,
            dull: 0.0,
        }
    }
}

/// A value that follows another over about `secs`.
#[derive(Default, Clone, Copy)]
pub struct Ease(pub f32);

impl Ease {
    pub fn to(&mut self, target: f32, secs: f32) -> f32 {
        self.0 += (target - self.0) * (1.0 - (-BLOCK_SECS / secs).exp());
        self.0
    }
}

/// A wandering value from 0 to 1: gusts, and the like.
pub struct Drift {
    from: f32,
    to: f32,
    u: f32,
    /// How long it takes from one value to the next (s).
    secs: f32,
}

impl Drift {
    pub fn new(secs: f32) -> Drift {
        Drift {
            from: 0.5,
            to: 0.5,
            u: 1.0,
            secs,
        }
    }
    pub fn step(&mut self, r: &mut Rng) -> f32 {
        self.u += BLOCK_SECS / self.secs;
        if self.u >= 1.0 {
            self.u = 0.0;
            self.from = self.to;
            self.to = r.within(0.0, 1.0);
        }
        let s = self.u * self.u * (3.0 - 2.0 * self.u);
        self.from + (self.to - self.from) * s
    }
}

/// A level that glides over each block from what it was to what it is.
#[derive(Default, Clone, Copy)]
pub struct Level {
    was: f32,
    step: f32,
}

impl Level {
    pub fn set(&mut self, to: f32) {
        self.step = (to - self.was) / BLOCK as f32;
    }
    #[inline]
    pub fn next(&mut self) -> f32 {
        self.was += self.step;
        self.was
    }
    pub fn silent(&self) -> bool {
        self.was.abs() < 1e-6 && self.step.abs() < 1e-9
    }
}

/// Hiss, shaped: what wind, tyres, leaves, surf and rain are made of. Its
/// two sides are different, so it is all around you.
pub struct Bed {
    noise: Rng,
    first: [Filter; 2],
    second: [Filter; 2],
    left: Level,
    right: Level,
}

impl Bed {
    pub fn new(seed: u32) -> Bed {
        Bed {
            noise: Rng::new(seed),
            first: Default::default(),
            second: Default::default(),
            left: Level::default(),
            right: Level::default(),
        }
    }

    /// Add a block of it: noise around `freq` (the wider the lower `q`),
    /// nothing above `top`, `loud`, with `pan` from -1 (left) to 1.
    pub fn add(&mut self, out: &mut [[f32; 2]], freq: f32, q: f32, top: f32, loud: f32, pan: f32) {
        let [l, r] = panned(pan);
        self.left.set(loud * l);
        self.right.set(loud * r);
        if self.left.silent() && self.right.silent() {
            return;
        }
        let (around, below) = (Tuning::new(freq, q), Tuning::new(top, 0.6));
        for o in out {
            let g = [self.left.next(), self.right.next()];
            for k in 0..2 {
                let x = self.noise.noise();
                let x = self.first[k].run(x, &around).band;
                o[k] += g[k] * self.second[k].run(x, &below).low;
            }
        }
    }
}

/// How loud on the left and on the right (1 each in the middle).
pub fn panned(pan: f32) -> [f32; 2] {
    let a = (pan.clamp(-1.0, 1.0) + 1.0) * FRAC_PI_4;
    [
        a.cos() * std::f32::consts::SQRT_2,
        a.sin() * std::f32::consts::SQRT_2,
    ]
}

/// The room of the open land: four delays feeding each other.
struct Echo {
    lines: [Vec<f32>; 4],
    at: [usize; 4],
    dull: [f32; 4],
}

impl Echo {
    fn new() -> Echo {
        Echo {
            lines: [2_939, 3_803, 4_643, 5_557].map(|n| vec![0.0; n]),
            at: [0; 4],
            dull: [0.0; 4],
        }
    }
    #[inline]
    fn run(&mut self, x: f32, keep: f32) -> [f32; 2] {
        let mut v = [0.0; 4];
        for k in 0..4 {
            let heard = self.lines[k][self.at[k]];
            self.dull[k] += (heard - self.dull[k]) * 0.45;
            v[k] = self.dull[k] * keep;
        }
        // Each line hears all the others, none of it lost or gained.
        let half = 0.5 * (v[0] + v[1] + v[2] + v[3]);
        for k in 0..4 {
            self.lines[k][self.at[k]] = x + v[k] - half;
            self.at[k] = (self.at[k] + 1) % self.lines[k].len();
        }
        [v[0] + v[2], v[1] + v[3]]
    }
}

pub struct Mixer {
    r: Rng,
    // How loud each part is now, on its way to what is asked for.
    wind_loud: Ease,
    land: Ease,
    speed: Ease,
    blow: Ease,
    wet: Ease,
    water: Ease,
    water_side: Ease,
    gust: Drift,
    breeze: Drift,
    wind: Bed,
    rumble: Bed,
    leaves: Bed,
    brook: [Bed; 2],
    bubbles: [Drift; 2],
    surf: [Bed; 2],
    lap: Bed,
    lapping: Drift,
    rain: Bed,
    drops: Drops,
    waves: [f32; 2],
    voices: Vec<Voice>,
    fire: Fire,
    near: Near,
    /// Each caller of the scenery's, and how long until it calls (s).
    waiting: Vec<(Caller, f32, f32)>,
    place: Option<(&'static Sounds, usize)>,
    echo: Echo,
    far: bool,
}

impl Mixer {
    pub fn new(seed: u32) -> Mixer {
        let mut r = Rng::new(seed);
        let mut bed = || Bed::new(r.bits());
        let (wind, rumble, leaves) = (bed(), bed(), bed());
        let (brook, surf, lap, rain) = ([bed(), bed()], [bed(), bed()], bed(), bed());
        Mixer {
            wind_loud: Ease(0.0),
            land: Ease(0.0),
            speed: Ease(0.0),
            blow: Ease(0.0),
            wet: Ease(0.0),
            water: Ease(0.0),
            water_side: Ease(0.0),
            gust: Drift::new(1.7),
            breeze: Drift::new(3.6),
            wind,
            rumble,
            leaves,
            brook,
            bubbles: [Drift::new(0.09), Drift::new(0.13)],
            surf,
            lap,
            lapping: Drift::new(0.7),
            rain,
            drops: Drops::default(),
            waves: [0.0, 0.45],
            voices: Vec::new(),
            fire: Fire::new(r.bits()),
            near: Near::default(),
            waiting: Vec::new(),
            place: None,
            echo: Echo::new(),
            far: false,
            r,
        }
    }

    /// The next block: `out` is `BLOCK` pairs of samples from -1 to 1.
    pub fn block(&mut self, heard: Option<&Heard>, out: &mut [[f32; 2]; BLOCK]) {
        *out = [[0.0; 2]; BLOCK];
        let riding = heard.is_some_and(|h| h.riding);
        let wind = self
            .wind_loud
            .to(LOUD * heard.map_or(0.0, |h| h.wind), 0.12);
        let land = heard.map_or(0.0, |h| {
            1.3 * LOUD * h.land * if riding { 1.0 } else { 0.55 }
        });
        let land = self.land.to(land, 0.35);
        let loudest = wind.max(land);
        let mut far = [0.0f32; BLOCK];

        if let Some(h) = heard {
            self.air(h, wind, out);
            self.land(h, land, out);
            self.call(h);
        } else if loudest > 1e-4 {
            // Going quiet: the beds stop by themselves, a block at a time.
            self.stop(out);
        }
        self.play(heard, land, out, &mut far);

        // The echo runs on after what made it.
        if self.far {
            let mut loudest = 0.0f32;
            for (o, x) in out.iter_mut().zip(&far) {
                let e = self.echo.run(*x, 0.72);
                o[0] += 0.5 * e[0];
                o[1] += 0.5 * e[1];
                loudest = loudest.max(e[0].abs());
            }
            self.far = loudest > 1e-5 || far.iter().any(|x| *x != 0.0);
        }

        for o in out.iter_mut() {
            for v in o {
                *v = soft(*v);
            }
        }
    }

    /// The air past your ears.
    fn air(&mut self, h: &Heard, wind: f32, out: &mut [[f32; 2]]) {
        let on = f32::from(u8::from(h.riding));
        let speed = self.speed.to(h.speed * on, 0.25);
        // Louder and brighter the faster it comes.
        let gust = self.gust.step(&mut self.r);
        let blow = self.blow.to(h.blow, 1.5);
        let air = (speed * (0.88 + 0.24 * gust)).max(blow * (0.35 + gust));
        let push = (air / 11.0).powf(1.35).min(2.4);
        let hollow = 260.0 + 34.0 * air;
        let pan = 0.25 * (gust - 0.5);
        self.wind.add(
            out,
            hollow,
            0.55,
            900.0 + 130.0 * air,
            wind * 0.2 * push,
            pan,
        );
        self.rumble.add(
            out,
            95.0,
            0.7,
            240.0,
            wind * 0.28 * push * (0.6 + 0.8 * gust),
            -pan,
        );
    }

    /// The land around you.
    fn land(&mut self, h: &Heard, land: f32, out: &mut [[f32; 2]]) {
        let s = h.sounds;
        let breeze = self.breeze.step(&mut self.r);
        let sway = 0.35 + 0.9 * breeze * breeze;
        self.leaves.add(
            out,
            2600.0,
            0.45,
            6500.0,
            land * 0.045 * s.leaves * sway * (1.0 + 0.16 * h.blow),
            0.5 * breeze - 0.25,
        );

        // A brook: a run of small swirls, on either side.
        for (k, (b, d)) in self.brook.iter_mut().zip(&mut self.bubbles).enumerate() {
            let v = d.step(&mut self.r);
            let freq = [620.0, 1300.0][k] * (0.75 + 0.6 * v);
            let loud = land * [0.085, 0.06][k] * s.brook * (0.4 + v);
            b.add(out, freq, 2.2, 5000.0, loud, [-0.35, 0.3][k]);
        }

        // The water: rollers breaking on the shore, or a lake's lapping.
        let (shore, near, side) = h.water.unwrap_or((Shore::Lake, 0.0, 0.0));
        let near = self.water.to(near, 1.0);
        let side = self.water_side.to(side * 0.55, 1.0);
        let sea = f32::from(u8::from(shore == Shore::Sea));
        for (k, b) in self.surf.iter_mut().enumerate() {
            let every = [9.5, 13.0][k];
            self.waves[k] = (self.waves[k] + BLOCK_SECS / every).fract();
            let u = self.waves[k];
            // It gathers, breaks, and draws back over the shingle.
            let swell = if u < 0.38 {
                (u / 0.38).powi(3)
            } else {
                (-(u - 0.38) * 5.0).exp()
            };
            let loud = land * 0.24 * sea * (0.08 + 0.92 * near) * (0.16 + 0.84 * swell);
            let freq = 330.0 + 480.0 * swell + if u > 0.38 { 900.0 * (u - 0.38) } else { 0.0 };
            b.add(
                out,
                freq,
                0.4,
                1100.0 + 4200.0 * swell,
                loud,
                side + [-0.25, 0.25][k],
            );
        }
        let v = self.lapping.step(&mut self.r);
        let lake = land * 0.13 * (1.0 - sea) * near * v * v;
        self.lap
            .add(out, 420.0 + 520.0 * v, 1.6, 2600.0, lake, side);

        // Rain: a hiss that thickens as it sets in.
        let wet = land * self.wet.to(h.rain, 1.0);
        self.rain
            .add(out, 5200.0 - 1400.0 * wet, 0.4, 9000.0, wet * 0.09, 0.0);
        self.drops.add(out, wet, &mut self.r);

        self.fire.add(out, land * h.fire.0, h.fire.1, &mut self.r);
        self.near.add(out, h, land, &mut self.voices, &mut self.r);
    }

    /// Whoever's turn it is to call.
    fn call(&mut self, h: &Heard) {
        let place = (h.sounds, h.hour.min(2));
        if self.place != Some(place) {
            self.place = Some(place);
            self.waiting = place.0.callers[place.1]
                .iter()
                .map(|&(who, every)| (who, every, self.r.within(0.1, 1.0) * every))
                .collect();
        }
        if h.land <= 0.0 {
            return;
        }
        for i in 0..self.waiting.len() {
            let (who, every, left) = &mut self.waiting[i];
            let who = *who;
            // Rain sends most of them under cover.
            *left -= if h.rain > 0.3 && who != Caller::Frogs {
                BLOCK_SECS * 0.2
            } else {
                BLOCK_SECS
            };
            if *left > 0.0 {
                continue;
            }
            *left = *every * self.r.within(0.45, 1.55);
            // A great many at once would be a din.
            if self.voices.len() > 14 {
                continue;
            }
            let (loud, near, off, echo) = who.range();
            let dist = self.r.within(near, off);
            // Ahead of you, off to one side; gulls and ducks over the water.
            let by_water = matches!(who, Caller::Duck | Caller::Gull);
            let side = match h.water {
                Some((_, _, side)) if by_water && self.r.below(5) > 0 => side,
                _ => [-1.0, 1.0][self.r.below(2)],
            };
            let angle = self.r.within(0.25, 1.3);
            let (ahead, side) = (dist * angle.cos(), side * dist * angle.sin());
            let samples = calls::call(who, &mut self.r);
            self.voices
                .push(Voice::new(samples, loud, ahead, side, echo));
        }
    }

    /// Everything that plays once: where it is by now, and so how loud.
    fn play(&mut self, heard: Option<&Heard>, land: f32, out: &mut [[f32; 2]], far: &mut [f32]) {
        let moved = heard.map_or(0.0, |h| if h.riding { h.speed * BLOCK_SECS } else { 0.0 });
        for v in &mut self.voices {
            let dist = v.ahead.hypot(v.side);
            // Half as loud 40 m further on; the callers' own distances are
            // taken off their loudness here.
            let loud = v.loud * land * 40.0 / (40.0 + dist);
            let pan = if dist > 0.1 {
                0.85 * v.side / (dist + 2.0)
            } else {
                0.0
            };
            let to = panned(pan).map(|g| g * loud);
            let was = v.gain.unwrap_or(to);
            v.gain = Some(to);
            if v.ahead != 0.0 {
                v.ahead -= moved;
            }
            let air = (-dist / 260.0).exp();
            let n = BLOCK.min(v.samples.len() - v.at);
            let echo = v.echo * loud;
            for (i, x) in v.samples[v.at..v.at + n].iter().enumerate() {
                v.dull += (x - v.dull) * air;
                let u = i as f32 / BLOCK as f32;
                for k in 0..2 {
                    out[i][k] += v.dull * (was[k] + (to[k] - was[k]) * u);
                }
                far[i] += v.dull * echo;
            }
            v.at += n;
            self.far |= echo > 0.0;
        }
        // Once a ride is out of hearing, so is all that belongs to it.
        let over = heard.is_none() && land < 1e-3;
        self.voices.retain(|v| v.at < v.samples.len() && !over);
    }

    /// The beds and the bike fade out where there is no ride any more.
    fn stop(&mut self, out: &mut [[f32; 2]]) {
        let quiet = Heard {
            wind: 0.0,
            land: 0.0,
            riding: false,
            speed: 0.0,
            sounds: self.place.map_or(&NOWHERE, |p| p.0),
            hour: self.place.map_or(0, |p| p.1),
            rain: 0.0,
            blow: 0.0,
            water: None,
            village: 0.0,
            land_no: 0,
            fire: (0.0, 0.0),
        };
        let land = self.land.0;
        let wind = self.wind_loud.0;
        self.air(&quiet, wind, out);
        self.land(&quiet, land, out);
    }
}

const NOWHERE: Sounds = Sounds {
    leaves: 0.0,
    brook: 0.0,
    callers: [&[]; 3],
};

/// Loud moments are rounded off rather than cut.
pub fn soft(v: f32) -> f32 {
    const KNEE: f32 = 0.7;
    let a = v.abs();
    if a <= KNEE {
        v
    } else {
        (KNEE + (1.0 - KNEE) * ((a - KNEE) / (1.0 - KNEE)).tanh()) * v.signum()
    }
}

/// Raindrops on the hat, one by one.
#[derive(Default)]
struct Drops {
    level: Level,
    /// Each one's pitch, age (s), loudness and place.
    falling: Vec<(f32, f32, f32, f32)>,
}

impl Drops {
    fn add(&mut self, out: &mut [[f32; 2]], loud: f32, r: &mut Rng) {
        self.level.set(loud * 0.17);
        if self.level.silent() {
            return;
        }
        // Forty or so a second when it pours.
        if r.within(0.0, 1.0) < 40.0 * loud.min(1.0) * BLOCK_SECS {
            self.falling.push((
                r.within(1500.0, 4200.0),
                -r.within(0.0, BLOCK_SECS),
                r.within(0.1, 1.0).powi(2),
                r.within(-0.8, 0.8),
            ));
        }
        for o in out {
            let g = self.level.next();
            for (pitch, age, loud, pan) in &mut self.falling {
                *age += 1.0 / RATE;
                if *age > 0.0 {
                    let v = g * *loud * (*age * *pitch * TAU).sin() * (-*age / 0.0022).exp();
                    o[0] += v * (1.0 - *pan);
                    o[1] += v * (1.0 + *pan);
                }
            }
        }
        self.falling.retain(|d| d.1 < 0.02);
    }
}
