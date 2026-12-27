//! The band: plays a land's music (`scores.rs`) by what is going on. By
//! night one of them plays, with long rests; at dusk the others join; by day
//! the tune goes from hand to hand. The dark, and having to hurry, have
//! music of their own.

use super::calls::Rng;
use super::mix::{panned, soft, Ease, BLOCK};
use super::scores::{Chord, Score, Tune, SCORES};
use super::voices::{Sample, Voice, RATE};
use std::collections::HashMap;
use std::rc::Rc;

const OUT_RATE: f32 = super::calls::RATE;

/// What is going on, as far as the band minds.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mood {
    pub lit: usize,
    /// Day, dusk or night: 0 to 2.
    pub hour: usize,
    /// How far into a village (0 to 1).
    pub village: f32,
    /// 0 calm, 1 something is near, 2 a great one is.
    pub dread: usize,
    pub hurry: bool,
    /// How high and fast they fly (0 to 1), and whether at a gallop.
    pub soar: f32,
    pub gallop: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layer {
    Pad,
    Air,
    Pluck,
    Bass,
    Tune,
    Second,
    Glint,
    Beat,
    Strum,
    Dark,
    Run,
}
const LAYERS: usize = 11;

/// A note as it is asked for.
#[derive(Debug, Clone, Copy)]
struct Note {
    voice: Voice,
    pitch: f32,
    loud: f32,
    /// When (s from now) and for how long.
    at: f32,
    long: f32,
    pan: f32,
    layer: Layer,
}

/// A note sounding, or about to.
struct Ringing {
    sample: Rc<Sample>,
    at: f64,
    step: f64,
    /// Samples until it starts, and from then until it is let go.
    wait: i64,
    held: i64,
    age: f32,
    env: f32,
    loud: [f32; 2],
    pitch: f32,
    layer: Layer,
    voice: Voice,
    turn: f32,
}

/// The room they play in: eight delays, each heard by all the others.
struct Room {
    lines: [Vec<f32>; 8],
    at: [usize; 8],
    dull: [f32; 8],
    keep: [f32; 8],
}

impl Room {
    fn new(ring: f32) -> Room {
        let long = [1_687usize, 2_053, 2_389, 2_797, 3_251, 3_637, 4_093, 4_721];
        Room {
            lines: long.map(|n| vec![0.0; n]),
            at: [0; 8],
            dull: [0.0; 8],
            keep: long.map(|n| 10f32.powf(-3.0 * n as f32 / OUT_RATE / ring)),
        }
    }
    #[inline]
    fn run(&mut self, x: [f32; 2]) -> [f32; 2] {
        let mut v = [0.0f32; 8];
        for k in 0..8 {
            let heard = self.lines[k][self.at[k]];
            self.dull[k] += (heard - self.dull[k]) * 0.42;
            v[k] = self.dull[k] * self.keep[k];
        }
        let share = v.iter().sum::<f32>() * 0.25;
        for k in 0..8 {
            let line = &mut self.lines[k];
            line[self.at[k]] = x[k & 1] + v[k] - share;
            self.at[k] += 1;
            if self.at[k] == line.len() {
                self.at[k] = 0;
            }
        }
        [
            0.5 * (v[0] - v[2] + v[4] - v[6]),
            0.5 * (v[1] - v[3] + v[5] - v[7]),
        ]
    }
}

type Shelf = HashMap<(Voice, i32), Rc<Sample>>;

/// Notes, sounding in a room.
struct Stage {
    ringing: Vec<Ringing>,
    shelf: Shelf,
    room: Room,
    r: Rng,
}

impl Stage {
    fn new(ring: f32, shelf: Shelf) -> Stage {
        Stage {
            ringing: Vec::new(),
            shelf,
            room: Room::new(ring),
            r: Rng::new(41),
        }
    }

    /// Every third note is made; the others are those a little faster or
    /// slower.
    fn sample(&mut self, voice: Voice, pitch: f32) -> Rc<Sample> {
        let near = if voice.beaten() {
            60
        } else {
            (pitch / 3.0).round() as i32 * 3
        };
        let make = || Rc::new(voice.make(near));
        self.shelf.entry((voice, near)).or_insert_with(make).clone()
    }

    fn play(&mut self, n: Note) {
        let sample = self.sample(n.voice, n.pitch);
        let by = if n.voice.beaten() {
            n.pitch
        } else {
            n.pitch - sample.pitch
        };
        // A pad's note that goes on into the next chord is not begun again.
        if matches!(n.layer, Layer::Pad | Layer::Air) {
            let from = (n.at * OUT_RATE) as i64;
            let same = self.ringing.iter_mut().find(|o| {
                let ends = o.wait.max(0) + o.held;
                o.layer == n.layer
                    && o.pitch == n.pitch
                    && o.held > 0
                    && (ends - from).abs() < 9_600
            });
            if let Some(o) = same {
                o.held = from - o.wait.max(0) + (n.long * OUT_RATE) as i64;
                return;
            }
        }
        // (Nobody strikes twice alike.)
        let loud = n.loud * self.r.within(0.88, 1.08);
        self.ringing.push(Ringing {
            at: 0.0,
            step: f64::from((by / 12.0).exp2() * RATE / OUT_RATE),
            wait: (n.at * OUT_RATE) as i64,
            held: (n.long * OUT_RATE) as i64,
            age: 0.0,
            env: 0.0,
            loud: panned(n.pan).map(|g| g * loud),
            pitch: n.pitch,
            layer: n.layer,
            voice: n.voice,
            turn: self.r.within(0.0, 1.0),
            sample,
        });
    }

    fn block(&mut self, levels: &[[f32; 2]; LAYERS], wet: f32, out: &mut [[f32; 2]; BLOCK]) {
        let mut dry = [[0.0f32; 2]; BLOCK];
        let mut send = [[0.0f32; 2]; BLOCK];
        let mut lows = [[0.0f32; 2]; BLOCK];
        for o in &mut self.ringing {
            if o.wait >= BLOCK as i64 {
                o.wait -= BLOCK as i64;
                continue;
            }
            let from = o.wait.max(0) as usize;
            o.wait = 0;
            let breath = o.voice.breath();
            let mut step = o.step;
            let (mut up, mut down) = (1.0, 0.999_6);
            if let Some(b) = &breath {
                up = 1.0 / (b.rise * OUT_RATE);
                down = (-3.0 / (b.fall * OUT_RATE)).exp();
                // Straight at first, then it begins to shake.
                let shake = b.shake.0 * ((o.age - 0.35) / 0.6).clamp(0.0, 1.0);
                o.turn = (o.turn + b.shake.1 * BLOCK as f32 / OUT_RATE).fract();
                let bend = shake * (o.turn * std::f32::consts::TAU).sin()
                    - b.scoop * (-o.age / 0.05).exp();
                step *= f64::from((bend / 12.0).exp2());
            }
            let [was, now] = levels[o.layer as usize];
            let to = if o.voice == Voice::Bass || o.voice.beaten() {
                &mut lows
            } else {
                &mut dry
            };
            let wave = &o.sample.wave;
            let n = wave.len();
            for i in from..BLOCK {
                if o.held > 0 {
                    o.held -= 1;
                    o.env = (o.env + up).min(1.0);
                } else {
                    o.env *= down;
                }
                let k = o.at as usize;
                let u = (o.at - k as f64) as f32;
                let read = |j: usize| {
                    if j < n {
                        wave[j]
                    } else if o.sample.turns {
                        wave[j - n]
                    } else {
                        0.0
                    }
                };
                let (a, b, c, d) = (
                    if k > 0 {
                        wave[k - 1]
                    } else if o.sample.turns {
                        wave[n - 1]
                    } else {
                        0.0
                    },
                    wave[k],
                    read(k + 1),
                    read(k + 2),
                );
                let v = b + 0.5
                    * u
                    * (c - a + u * (2.0 * a - 5.0 * b + 4.0 * c - d + u * (3.0 * (b - c) + d - a)));
                // (Risen slowly, softly at both ends.)
                let e = o.env * o.env * (3.0 - 2.0 * o.env);
                let g = v * e * (was + (now - was) * i as f32 / BLOCK as f32);
                to[i][0] += g * o.loud[0];
                to[i][1] += g * o.loud[1];
                o.at += step;
                if o.at >= n as f64 {
                    if !o.sample.turns {
                        o.held = -1;
                        o.env = 0.0;
                        o.at = 0.0;
                        break;
                    }
                    o.at -= n as f64;
                }
            }
            o.age += BLOCK as f32 / OUT_RATE;
        }
        self.ringing
            .retain(|o| o.held > 0 || o.wait > 0 || o.env > 0.0008);
        for i in 0..BLOCK {
            for k in 0..2 {
                send[i][k] = dry[i][k] + 0.25 * lows[i][k];
            }
            let w = self.room.run(send[i]);
            for k in 0..2 {
                out[i][k] = soft(dry[i][k] + lows[i][k] + wet * w[k]);
            }
        }
    }
}

/// How an instrument sits: from which pitch to which.
fn reach(v: Voice) -> (f32, f32) {
    match v {
        Voice::Flute => (62.0, 93.0),
        Voice::Clarinet => (53.0, 82.0),
        Voice::Horn => (47.0, 72.0),
        Voice::Fiddle => (56.0, 88.0),
        Voice::Concertina => (52.0, 88.0),
        Voice::Shakuhachi => (55.0, 86.0),
        Voice::Bone => (60.0, 87.0),
        Voice::Celesta | Voice::Glass => (69.0, 100.0),
        _ => (48.0, 88.0),
    }
}

/// How loud a line is on it, beside the others.
fn weight(v: Voice) -> f32 {
    match v {
        Voice::Flute => 0.62,
        Voice::Clarinet => 0.62,
        Voice::Horn => 0.8,
        Voice::Fiddle => 0.5,
        Voice::Concertina => 0.5,
        Voice::Shakuhachi => 0.62,
        Voice::Bone => 0.6,
        Voice::Drone => 0.6,
        Voice::Celesta => 0.6,
        _ => 0.85,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Night,
    Day,
    Turn,
    Rest,
}

/// A stretch of bars.
#[derive(Debug, Clone, Copy)]
struct Pass {
    part: Part,
    from: usize,
    bars: usize,
    lead: Option<Voice>,
    /// Whether the rest of the band plays its fill, or only a few notes.
    full: bool,
}

pub struct Band {
    score: &'static Score,
    stage: Stage,
    mood: Mood,
    level: [Ease; LAYERS],
    passes: Vec<Pass>,
    bar: usize,
    /// Seconds to the next bar, and to the next beat of the other music.
    next: f32,
    other: f32,
    beats: usize,
    round: usize,
    pad: Vec<f32>,
    last: f32,
    begun: bool,
    r: Rng,
}

impl Band {
    pub fn new(land: usize, mood: Mood) -> Band {
        let score = &SCORES[land];
        Band {
            score,
            stage: Stage::new(score.ring, Shelf::new()),
            mood,
            level: [Ease::default(); LAYERS],
            passes: Vec::new(),
            bar: 0,
            next: 0.6,
            other: 0.0,
            beats: 0,
            round: 0,
            pad: vec![57.0, 62.0, 66.0],
            last: 60.0,
            begun: false,
            r: Rng::new(11 + land as u32),
        }
    }

    /// What is going on now.
    pub fn feel(&mut self, mood: Mood) {
        let was = self.mood;
        self.mood = mood;
        if !self.begun {
            return;
        }
        if mood.lit > was.lit {
            // (The beacon has a tune of its own: they wait for it.)
            self.passes.clear();
            self.round = 0;
            self.next = 6.6;
        } else if mood.hour != was.hour || (self.troubled(&was) && !self.troubled(&mood)) {
            self.passes.clear();
            self.next = self.next.max(1.4);
        }
        if self.troubled(&mood) && !self.troubled(&was) {
            (self.other, self.beats) = (0.0, 0);
        }
    }

    fn troubled(&self, m: &Mood) -> bool {
        m.dread > 0 || m.hurry
    }

    fn levels(&self) -> [f32; LAYERS] {
        let m = &self.mood;
        let by = |v: [f32; 3]| v[m.hour.min(2)];
        let v = m.village;
        let mut l = [0.0; LAYERS];
        l[Layer::Pad as usize] = by([0.17, 0.17, 0.19]);
        l[Layer::Air as usize] = 0.3 * m.soar;
        l[Layer::Pluck as usize] = by([0.62, 0.66, 0.85]);
        l[Layer::Bass as usize] = by([0.5, 0.42, 0.0]);
        l[Layer::Tune as usize] = by([0.78, 0.76, 0.66]) * (1.0 - 0.15 * m.soar);
        l[Layer::Second as usize] = by([0.4, if m.lit >= 2 { 0.32 } else { 0.0 }, 0.0]);
        l[Layer::Glint as usize] = by([0.34, 0.26, 0.2]);
        let drums = by([if m.lit >= 5 { 0.3 } else { 0.16 }, 0.0, 0.0]);
        l[Layer::Beat as usize] = drums.max(by([0.42, 0.36, 0.0]) * v.max(0.7 * m.gallop));
        l[Layer::Strum as usize] = by([0.3, 0.3, 0.0]) * v;
        if m.dread > 0 || m.hurry {
            let k = if m.dread == 1 && !m.hurry { 0.22 } else { 0.0 };
            l.iter_mut().for_each(|x| *x *= k);
        }
        l[Layer::Dark as usize] = [0.0, 0.6, 0.72][m.dread.min(2)];
        l[Layer::Run as usize] = if m.hurry && m.dread < 2 { 0.55 } else { 0.0 };
        l
    }

    pub fn block(&mut self, out: &mut [[f32; 2]; BLOCK]) {
        self.begun = true;
        let secs = BLOCK as f32 / OUT_RATE;
        while self.next < secs {
            let at = self.next.max(0.0);
            self.next = at + self.play_bar(at);
        }
        self.next -= secs;
        if self.troubled(&self.mood) {
            while self.other < secs {
                let at = self.other.max(0.0);
                self.other = at
                    + if self.mood.dread > 0 {
                        self.dark(at)
                    } else {
                        self.run(at)
                    };
            }
            self.other -= secs;
        }
        let to = self.levels();
        let mut levels = [[0.0; 2]; LAYERS];
        for k in 0..LAYERS {
            let was = self.level[k].0;
            let slow = if to[k] > was { 0.9 } else { 1.3 };
            levels[k] = [was, self.level[k].to(to[k], slow)];
        }
        self.stage.block(&levels, 0.42, out);
    }

    /// What to play next, for a while.
    fn plan(&mut self) {
        let s = self.score;
        let m = self.mood;
        let odd = self.round % 2;
        self.round += 1;
        let pass = |part, from, bars, lead, full| Pass {
            part,
            from,
            bars,
            lead,
            full,
        };
        let (n, d, t) = (s.night.bars(), s.day.bars(), s.turn.bars());
        let [a, b] = [s.band.leads[odd], s.band.leads[1 - odd]];
        // (Six to the bar and four are longer bars than three.)
        let rest = |secs: f32| ((secs / self.bar_secs()).round() as usize).max(1);
        self.passes = match m.hour {
            // By night, someone's window is open in a village.
            2 if m.village > 0.5 => vec![
                pass(Part::Day, 0, d, Some(Voice::Celesta), false),
                pass(Part::Rest, 0, rest(7.0), None, false),
            ],
            2 => vec![
                pass(Part::Night, 0, 2, None, false),
                pass(
                    Part::Night,
                    0,
                    n,
                    Some(if odd == 0 {
                        s.band.lone
                    } else {
                        s.band.plucked
                    }),
                    false,
                ),
                pass(Part::Rest, 0, rest(9.0), None, false),
            ],
            1 => {
                let mut p = vec![
                    pass(Part::Day, 0, 2, None, false),
                    pass(Part::Day, 0, d, Some(a), m.lit >= 2),
                ];
                if m.lit >= 2 {
                    p.push(pass(Part::Turn, 0, t, Some(b), true));
                }
                if m.lit >= 3 {
                    p.push(pass(Part::Day, d / 2, d / 2, Some(a), true));
                }
                p.push(pass(Part::Rest, 0, rest(11.0), None, false));
                p
            }
            _ => vec![
                pass(Part::Day, 0, 2, None, true),
                pass(Part::Day, 0, d, Some(a), true),
                pass(Part::Turn, 0, t, Some(b), true),
                pass(Part::Day, 0, d, Some(b), true),
                pass(Part::Day, d / 2, d / 2, Some(a), true),
                pass(Part::Rest, 0, rest(16.0), None, false),
            ],
        };
        self.passes.reverse();
        self.bar = 0;
    }

    fn bar_secs(&self) -> f32 {
        let quick = 1.0 + 0.06 * self.mood.village;
        self.score.beats * 60.0 / (self.score.pace[self.mood.hour.min(2)] * quick)
    }

    /// Everyone's notes for the next bar, `at` seconds from now; how long it
    /// is.
    fn play_bar(&mut self, at: f32) -> f32 {
        if self.passes.last().is_none_or(|p| self.bar >= p.bars) {
            self.passes.pop();
            self.bar = 0;
            if self.passes.is_empty() {
                self.plan();
            }
        }
        let p = self.passes[self.passes.len() - 1];
        let s = self.score;
        let band = &s.band;
        let mut long = self.bar_secs();
        // The last bar before a rest takes its time.
        if self.passes.len() == 2 && self.bar + 1 == p.bars {
            long *= 1.14;
        }
        let beat = long / s.beats;
        let night = self.mood.hour >= 2;
        let k = p.from + self.bar;
        self.bar += 1;
        let of = |part| match part {
            Part::Night => &s.night,
            Part::Day => &s.day,
            Part::Turn => &s.turn,
            Part::Rest if night => &s.night,
            Part::Rest => &s.day,
        };
        let tune: &'static Tune = of(p.part);
        if p.part == Part::Rest {
            // The chord it ended on, left to ring; by night a fifth goes on
            // under everything.
            let c = tune.chord(tune.bars() - 1);
            if self.bar == 1 {
                for (i, q) in c.ladder(46.0, 5).into_iter().enumerate() {
                    self.string(at + 0.13 * i as f32, q, 0.5 - 0.06 * i as f32);
                }
                self.pads(&c, at, long * 1.2);
            } else if night {
                let low = c.root(45.0);
                for q in [low, low + 7.0] {
                    self.hold(Layer::Pad, band.pads[0], q, at, long, 0.55);
                }
            }
            return long;
        }
        let c = tune.chord(k);
        self.pads(&c, at, long);
        // The bass, and its fifth half way through.
        let root = c.root(36.0);
        self.low(at, root, 1.0);
        if s.beats > 3.0 && p.full {
            let up = if c.has(root + 7.0) { root + 7.0 } else { root };
            self.low(at + beat * s.beats / 2.0, up, 0.6);
        }
        // The plucked one.
        let ladder = c.ladder(root + 9.0, 9);
        let figure = if p.full || !night && p.lead.is_none() {
            band.figure
        } else {
            band.sparse
        };
        for &(b, step, loud) in figure {
            if b > 0.0 && self.r.within(0.0, 1.0) < if night { 0.22 } else { 0.06 } {
                continue;
            }
            let late = self.r.within(0.0, 0.014);
            let q = if step == 0 {
                c.root(root + 7.0)
            } else {
                ladder[step as usize - 1]
            };
            self.string(at + b * beat + late, q, loud * 0.8);
        }
        // The tune.
        if let Some(lead) = p.lead {
            let (lo, hi) = reach(lead);
            let up = seat(tune, lo, hi);
            let written = tune.bar(k);
            let bars = tune.bars() as f32;
            // Each half of it swells and falls away.
            let u = (k as f32 / (bars / 2.0)).fract();
            let swell = 0.82 + 0.26 * (u * std::f32::consts::PI).sin();
            for (i, (b, len, q)) in written.iter().enumerate() {
                let late = self.r.within(-0.004, 0.018);
                let strong = if *b == 0.0 { 1.0 } else { 0.92 };
                let loud = weight(lead) * swell * strong;
                let note = Note {
                    voice: lead,
                    pitch: q + up,
                    loud,
                    at: (at + b * beat + late).max(0.0),
                    long: len * beat * if lead.breath().is_some() { 0.97 } else { 3.0 },
                    pan: if lead == band.leads[1] { 0.22 } else { -0.16 },
                    layer: Layer::Tune,
                };
                self.stage.play(note);
                // What is plucked has its long notes doubled by an octave.
                if lead.breath().is_none() && *len >= 2.0 {
                    let at = note.at + 0.5 * len * beat;
                    self.stage.play(Note {
                        pitch: note.pitch - 12.0,
                        at,
                        loud: 0.5 * loud,
                        ..note
                    });
                }
                // The one before slides up into it now and then.
                if i > 0 && *len >= 2.0 && self.r.below(5) == 0 && lead.breath().is_some() {
                    let from = written[i - 1].2 + up;
                    if (1.0..=4.0).contains(&(note.pitch - from).abs()) {
                        let at = (note.at - 0.09).max(0.0);
                        self.stage.play(Note {
                            pitch: from,
                            at,
                            long: 0.08,
                            loud: 0.5 * loud,
                            ..note
                        });
                    }
                }
            }
            // Someone answers under it.
            if p.full {
                self.answer(&c, &written, at, beat);
            }
        }
        // Glints.
        if self.r.within(0.0, 1.0) < if night { 0.3 } else { 0.4 } {
            let high = c.ladder(81.0, 5);
            let n = 1 + self.r.below(3);
            let first = self.r.below(3);
            let from = (1 + self.r.below(s.beats as usize - 1)) as f32;
            for i in 0..n {
                self.stage.play(Note {
                    voice: band.glint,
                    pitch: high[first + i],
                    loud: 0.6,
                    at: at + (from + 0.5 * i as f32) * beat,
                    long: 3.0,
                    pan: 0.5,
                    layer: Layer::Glint,
                });
            }
        }
        if !night {
            for &(b, voice, loud) in band.beat {
                self.stage.play(Note {
                    voice,
                    pitch: 0.0,
                    loud,
                    at: at + b * beat + self.r.within(0.0, 0.008),
                    long: 2.0,
                    pan: if voice == Voice::Drum { -0.05 } else { 0.3 },
                    layer: Layer::Beat,
                });
            }
            if self.mood.village > 0.05 {
                self.strum(&c, at, beat);
            }
        }
        long
    }

    fn string(&mut self, at: f32, pitch: f32, loud: f32) {
        self.stage.play(Note {
            voice: self.score.band.plucked,
            pitch,
            loud,
            at,
            long: 4.0,
            pan: ((pitch - 60.0) / 40.0).clamp(-0.5, 0.5),
            layer: Layer::Pluck,
        });
    }
    fn low(&mut self, at: f32, pitch: f32, loud: f32) {
        self.stage.play(Note {
            voice: Voice::Bass,
            pitch,
            loud,
            at,
            long: 3.0,
            pan: 0.0,
            layer: Layer::Bass,
        });
    }
    fn hold(&mut self, layer: Layer, voice: Voice, pitch: f32, at: f32, long: f32, loud: f32) {
        self.stage.play(Note {
            voice,
            pitch,
            loud,
            at,
            long: long + 0.02,
            pan: ((pitch * 7.0).rem_euclid(5.0) - 2.0) * 0.25,
            layer,
        });
    }

    /// The harmony, its voices each moving as little as they can.
    fn pads(&mut self, c: &Chord, at: f32, long: f32) {
        let n = if self.mood.hour == 0 { 4 } else { 3 };
        let mut best = (f32::MAX, Vec::new());
        for from in 52..=62 {
            let l = c.ladder(from as f32, n);
            let moved: f32 = l
                .iter()
                .enumerate()
                .map(|(i, p)| (p - self.pad.get(i).unwrap_or(p)).abs())
                .sum();
            let far = (l[0] - 56.0).abs() * 0.4;
            if moved + far < best.0 {
                best = (moved + far, l);
            }
        }
        self.pad = best.1;
        let [a, b] = self.score.band.pads;
        for (i, p) in self.pad.clone().into_iter().enumerate() {
            self.hold(Layer::Pad, if i < 2 { a } else { b }, p, at, long, 0.62);
        }
        if self.mood.soar > 0.02 || self.level[Layer::Air as usize].0 > 0.02 {
            for p in c.ladder(72.0, 2) {
                self.hold(Layer::Air, Voice::Choir, p, at, long, 0.5);
            }
        }
    }

    /// Someone under the tune, on the notes of the chord it leaves out.
    fn answer(&mut self, c: &Chord, tune: &[(f32, f32, f32)], at: f32, beat: f32) {
        let voice = self.score.band.second;
        let beats = self.score.beats;
        let sung = tune.first().map_or(-1, |n| (n.2 as i32).rem_euclid(12));
        let near = |from: f32| {
            (-7..=7)
                .map(|d| from + d as f32)
                .filter(|p| (52.0..=70.0).contains(p) && c.has(*p))
                .min_by_key(|p| {
                    let same = (*p as i32).rem_euclid(12) == sung;
                    (p - from).abs() as i32 + if same { 5 } else { 0 }
                })
                .unwrap_or(from)
        };
        let first = near(self.last);
        // While the tune holds a note, this one moves.
        let busy = tune.len() > 2;
        let half = (beats / 2.0).ceil();
        let second = near(first + if self.r.below(2) == 0 { 3.0 } else { -3.0 });
        let line = if busy || second == first {
            vec![(0.0, beats, first)]
        } else {
            vec![(0.0, half, first), (half, beats - half, second)]
        };
        for (b, len, pitch) in line {
            self.last = pitch;
            self.stage.play(Note {
                voice,
                pitch,
                loud: weight(voice),
                at: at + b * beat + 0.01,
                long: len * beat * 0.95,
                pan: 0.35,
                layer: Layer::Second,
            });
        }
    }

    fn strum(&mut self, c: &Chord, at: f32, beat: f32) {
        let on: &[f32] = match self.score.beats as i32 {
            3 => &[1.0, 2.0],
            6 => &[2.0, 3.0, 5.0],
            _ => &[1.0, 2.5, 3.0],
        };
        for (k, b) in on.iter().enumerate() {
            let mut notes = c.ladder(59.0, 4);
            if k % 2 == 1 {
                notes.reverse();
            }
            for (i, pitch) in notes.into_iter().enumerate() {
                self.stage.play(Note {
                    voice: self.score.band.strum,
                    pitch,
                    loud: 0.42,
                    at: at + b * beat + 0.013 * i as f32,
                    long: 0.22,
                    pan: -0.35,
                    layer: Layer::Strum,
                });
            }
        }
    }

    /// The land's own low note, in the dark.
    fn deep(&self) -> f32 {
        let t = &self.score.night;
        t.chord(t.bars() - 1).root(36.0)
    }

    /// Something is out there: a heart, and two notes too close together.
    /// For a great one, all of it runs.
    fn dark(&mut self, at: f32) -> f32 {
        let low = self.deep();
        let k = self.beats;
        self.beats += 1;
        let note = |voice, pitch, loud, at, long, pan| Note {
            voice,
            pitch,
            loud,
            at,
            long,
            pan,
            layer: Layer::Dark,
        };
        if self.mood.dread < 2 {
            self.stage
                .play(note(Voice::Taiko, -3.0, 0.75, at, 2.0, 0.0));
            self.stage
                .play(note(Voice::Taiko, -5.0, 0.45, at + 0.3, 2.0, 0.0));
            if k.is_multiple_of(3) {
                self.stage
                    .play(note(Voice::Drone, low + 12.0, 0.5, at, 5.2, -0.3));
                self.stage
                    .play(note(Voice::Strings, low + 13.0, 0.3, at + 1.8, 2.4, 0.4));
            }
            return 1.75;
        }
        // Eight to a bar; four bars, and round again.
        let eighth = 60.0 / 118.0 / 2.0;
        let (step, bar) = (k % 8, (k / 8) % 4);
        let root = low + [0.0, -4.0, 5.0, 1.0][bar];
        let figure = [0.0, 0.0, 12.0, 0.0, 3.0, 0.0, 7.0, 6.0];
        let hard = if step % 3 == 0 && step < 7 {
            0.95
        } else {
            0.55
        };
        self.stage.play(note(
            Voice::Dulcimer,
            root + 12.0 + figure[step],
            hard * 0.7,
            at,
            0.2,
            -0.2,
        ));
        self.stage
            .play(note(Voice::Bass, root, hard * 0.9, at, 0.25, 0.0));
        if step == 0 || step == 3 || step == 6 {
            let deep = if step == 0 { -2.0 } else { 0.0 };
            self.stage.play(note(Voice::Taiko, deep, 1.0, at, 2.0, 0.1));
        }
        if step == 0 {
            let long = 8.0 * eighth;
            for (i, up) in [12.0, 19.0, 24.0, 27.0].into_iter().enumerate() {
                let q = root + up;
                let pan = 0.3 * i as f32 - 0.45;
                self.stage.play(note(Voice::Choir, q, 0.42, at, long, pan));
            }
            self.stage
                .play(note(Voice::Drone, root + 12.0, 0.4, at, long, 0.0));
        }
        eighth
    }

    /// Against the clock: the day's chords, running.
    fn run(&mut self, at: f32) -> f32 {
        let eighth = 60.0 / 138.0 / 2.0;
        let k = self.beats;
        self.beats += 1;
        let t = &self.score.day;
        let c = t.chord(k / 8);
        let step = k % 8;
        let root = c.root(48.0);
        let ladder = c.ladder(root, 6);
        let q = ladder[[0, 2, 3, 2, 4, 2, 3, 1][step]];
        let note = |voice, pitch, loud, at, long, pan| Note {
            voice,
            pitch,
            loud,
            at,
            long,
            pan,
            layer: Layer::Run,
        };
        let hard = if step.is_multiple_of(3) { 0.9 } else { 0.6 };
        self.stage
            .play(note(self.score.band.plucked, q + 12.0, hard, at, 1.0, 0.15));
        self.stage
            .play(note(Voice::Shaker, 0.0, 0.08 + 0.14 * hard, at, 1.0, 0.35));
        if step.is_multiple_of(3) {
            self.stage.play(note(Voice::Drum, 0.0, 0.85, at, 1.0, 0.0));
        }
        if step == 0 || step == 4 {
            self.stage
                .play(note(Voice::Bass, root - 12.0, 0.9, at, 1.0, 0.0));
        }
        if step == 0 {
            for p in c.ladder(60.0, 3) {
                self.stage
                    .play(note(Voice::Strings, p, 0.35, at, 8.0 * eighth, -0.2));
            }
        }
        eighth
    }

    /// The tune a beacon wakes when it is the `nth` to burn: each has a note
    /// more of it than the last, and the sixth finishes it. Left and right
    /// by turns.
    pub fn beacon(&mut self, nth: usize) -> Vec<f32> {
        let nth = nth.clamp(1, 6);
        let key = self.score.key;
        let mut stage = Stage::new(
            self.score.ring * 1.25,
            std::mem::take(&mut self.stage.shelf),
        );
        let mut play = |voice, pitch, loud, at, long, pan| {
            stage.play(Note {
                voice,
                pitch,
                loud,
                at,
                long,
                pan,
                layer: Layer::Tune,
            });
        };
        let tune = [-5.0, 0.0, 2.0, 4.0, 7.0, 9.0, 12.0];
        let last = nth;
        let gap = 0.27;
        for (i, up) in tune[..=last].iter().enumerate() {
            let at = 0.12 + gap * i as f32 + if i == last { 0.06 } else { 0.0 };
            let loud = 0.42 + 0.05 * i as f32;
            play(Voice::Harp, key + up, loud, at, 4.0, -0.15);
            play(Voice::Celesta, key + 12.0 + up, 0.6 * loud, at, 4.0, 0.2);
            if i == last {
                play(
                    self.score.band.lone,
                    seated(self.score.band.lone, key + 12.0 + up),
                    0.26,
                    at,
                    2.2,
                    0.0,
                );
            }
        }
        let end = 0.18 + gap * last as f32;
        // The chord each ends on: home, away, home, further, and home.
        let chord: &[f32] = [
            &[0.0, 7.0, 12.0][..],
            &[-5.0, 2.0, 7.0, 11.0],
            &[0.0, 4.0, 7.0, 12.0],
            &[-3.0, 4.0, 7.0, 12.0],
            &[-7.0, 0.0, 5.0, 9.0, 12.0],
            &[0.0, 4.0, 7.0, 12.0, 16.0],
        ][nth - 1];
        let long = if nth == 6 { 4.6 } else { 2.4 };
        play(Voice::Taiko, 0.0, 0.7, 0.0, 2.0, 0.0);
        play(Voice::Taiko, -2.0, 0.85, end, 2.0, 0.0);
        play(
            Voice::Bass,
            key - 24.0 + chord[0].rem_euclid(12.0),
            0.7,
            end,
            3.0,
            0.0,
        );
        for (i, up) in chord.iter().enumerate() {
            let pan = 0.7 * (i as f32 / (chord.len() - 1) as f32 - 0.5);
            // It gathers under the tune and opens on its last note.
            play(
                Voice::Choir,
                key + up,
                0.2,
                (end - 0.75).max(0.0),
                long,
                pan,
            );
            play(
                Voice::Strings,
                key + up,
                0.16,
                (end - 0.6).max(0.0),
                long,
                -pan,
            );
            play(
                Voice::Harp,
                key - 12.0 + up,
                0.34,
                end + 0.05 * i as f32,
                4.0,
                pan,
            );
        }
        if nth == 6 {
            for (i, up) in [0.0, 4.0, 7.0, 12.0, 16.0, 19.0, 24.0]
                .into_iter()
                .enumerate()
            {
                let at = end + 0.5 + 0.17 * i as f32;
                play(
                    Voice::Glass,
                    key + 12.0 + up,
                    0.22,
                    at,
                    4.0,
                    0.12 * i as f32 - 0.36,
                );
            }
        }
        let secs = end + long + 2.2;
        let n = (secs * OUT_RATE) as usize / BLOCK;
        let levels = [[1.0; 2]; LAYERS];
        let mut all = Vec::with_capacity(n * BLOCK * 2);
        for k in 0..n {
            let mut out = [[0.0; 2]; BLOCK];
            stage.block(&levels, 0.5, &mut out);
            let fade = ((n - k) as f32 / 60.0).min(1.0);
            all.extend(out.as_flattened().iter().map(|v| 0.85 * v * fade));
        }
        self.stage.shelf = stage.shelf;
        all
    }
}

/// How far to move a whole tune so that an instrument can play it.
fn seat(tune: &Tune, lo: f32, hi: f32) -> f32 {
    let all = || (0..tune.bars()).flat_map(|b| tune.bar(b)).map(|n| n.2);
    let (least, most) = (all().fold(127.0, f32::min), all().fold(0.0, f32::max));
    let mut up = 0.0;
    while least + up < lo {
        up += 12.0;
    }
    while most + up > hi {
        up -= 12.0;
    }
    up
}

fn seated(v: Voice, mut pitch: f32) -> f32 {
    let (lo, hi) = reach(v);
    while pitch > hi {
        pitch -= 12.0;
    }
    while pitch < lo {
        pitch += 12.0;
    }
    pitch
}
