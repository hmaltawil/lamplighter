//! The instruments the game's music is played on. None is a recording: a
//! plucked string is a delay that hears itself, a struck bar is a handful of
//! tones, and what is blown or bowed is built from its overtones, each a
//! little blurred, as in PADsynth. Each note is made once and kept.

use super::calls::{Filter, Rng, Tuning};
use std::f32::consts::TAU;

/// Samples a second: half the ear's fill, and plenty for soft things.
pub const RATE: f32 = 24_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Voice {
    // Plucked and hammered.
    Harp,
    Lute,
    Dulcimer,
    Koto,
    Kantele,
    Bass,
    // Struck.
    Celesta,
    Glass,
    Bowl,
    // Many at once.
    Strings,
    Choir,
    // One, blown or bowed.
    Flute,
    Clarinet,
    Horn,
    Fiddle,
    Concertina,
    Shakuhachi,
    Bone,
    Drone,
    // Beaten: their pitch is nearly nothing.
    Drum,
    Taiko,
    Shaker,
    Sleigh,
    Wood,
}

/// One note of an instrument.
pub struct Sample {
    pub wave: Vec<f32>,
    /// Its pitch as it is (a MIDI number).
    pub pitch: f32,
    /// Whether it goes round for as long as it is held.
    pub turns: bool,
}

/// How a blown or bowed note begins, and how it shakes.
pub struct Breath {
    pub rise: f32,
    pub fall: f32,
    /// Vibrato: how wide (semitones) and how fast (a second).
    pub shake: (f32, f32),
    /// How far under its pitch it starts (semitones).
    pub scoop: f32,
}

pub fn hz(midi: f32) -> f32 {
    440.0 * ((midi - 69.0) / 12.0).exp2()
}

impl Voice {
    /// How it is breathed or bowed: nothing for what is plucked or struck.
    pub fn breath(self) -> Option<Breath> {
        let b = |rise, fall, wide, fast, scoop| {
            Some(Breath {
                rise,
                fall,
                shake: (wide, fast),
                scoop,
            })
        };
        match self {
            Voice::Strings => b(0.9, 1.3, 0.0, 0.0, 0.0),
            Voice::Choir => b(1.1, 1.6, 0.06, 4.6, 0.0),
            Voice::Drone => b(1.6, 2.4, 0.04, 3.1, 0.0),
            Voice::Flute => b(0.07, 0.16, 0.13, 4.9, 0.15),
            Voice::Clarinet => b(0.06, 0.16, 0.06, 4.4, 0.1),
            Voice::Horn => b(0.13, 0.4, 0.05, 4.2, 0.25),
            Voice::Fiddle => b(0.09, 0.2, 0.17, 5.4, 0.3),
            Voice::Concertina => b(0.05, 0.1, 0.0, 0.0, 0.0),
            Voice::Shakuhachi => b(0.12, 0.35, 0.26, 4.1, 0.8),
            Voice::Bone => b(0.1, 0.3, 0.18, 4.4, 0.5),
            _ => None,
        }
    }

    /// Whether it is played by pitch at all.
    pub fn beaten(self) -> bool {
        matches!(
            self,
            Voice::Drum | Voice::Taiko | Voice::Shaker | Voice::Sleigh | Voice::Wood
        )
    }

    /// The note, made: `pitch` is a whole MIDI number.
    pub fn make(self, pitch: i32) -> Sample {
        let f = hz(pitch as f32);
        let mut r = Rng::new(pitch as u32 * 31 + self as u32 * 977 + 5);
        let r = &mut r;
        // Low strings ring longer than high ones.
        let long = (220.0 / f).powf(0.45).clamp(0.35, 1.7);
        let (mut wave, turns) = match self {
            Voice::Harp => (
                pluck(
                    r,
                    f,
                    3.4 * long,
                    0.42,
                    0.18,
                    1900.0,
                    0.12,
                    &[(190.0, 1.0, 0.5), (420.0, 1.3, 0.3)],
                ),
                false,
            ),
            Voice::Lute => (
                pluck(
                    r,
                    f,
                    1.7 * long,
                    0.34,
                    0.12,
                    2400.0,
                    0.3,
                    &[(130.0, 1.5, 0.7), (300.0, 2.0, 0.8), (900.0, 1.5, 0.25)],
                ),
                false,
            ),
            Voice::Koto => (
                pluck(
                    r,
                    f,
                    2.7 * long,
                    0.2,
                    0.09,
                    3600.0,
                    0.35,
                    &[(260.0, 1.5, 0.5), (780.0, 2.0, 0.35)],
                ),
                false,
            ),
            Voice::Dulcimer | Voice::Kantele => {
                // Two strings to a note, never quite together.
                let (t, soft, at, cut) = if self == Voice::Dulcimer {
                    (1.9, 0.18, 0.13, 3200.0)
                } else {
                    (4.4, 0.12, 0.3, 2600.0)
                };
                let body = [(240.0, 1.5, 0.4), (1100.0, 1.5, 0.2)];
                let mut a = pluck(r, f, t * long, soft, at, cut, 0.2, &body);
                let b = pluck(r, f * 1.0022, t * long, soft, at + 0.02, cut, 0.2, &body);
                for (a, b) in a.iter_mut().zip(b) {
                    *a += 0.8 * b;
                }
                (a, false)
            }
            Voice::Bass => (
                pluck(r, f, 2.2, 0.5, 0.3, 420.0, 0.06, &[(90.0, 1.2, 0.8)]),
                false,
            ),
            Voice::Celesta => (
                struck(
                    f,
                    &[
                        (1.0, 1.0, 1.1 * long),
                        (2.0, 0.1, 0.5),
                        (4.02, 0.3, 0.32),
                        (8.2, 0.05, 0.09),
                    ],
                ),
                false,
            ),
            Voice::Glass => (
                struck(
                    f,
                    &[
                        (1.0, 1.0, 1.7 * long),
                        (1.004, 0.5, 1.9 * long),
                        (2.76, 0.2, 0.5),
                        (5.4, 0.07, 0.16),
                    ],
                ),
                false,
            ),
            Voice::Bowl => (
                struck(
                    f,
                    &[
                        (1.0, 1.0, 3.4),
                        (1.006, 0.6, 3.0),
                        (2.71, 0.4, 1.6),
                        (5.15, 0.16, 0.7),
                        (8.4, 0.05, 0.25),
                    ],
                ),
                false,
            ),
            Voice::Strings => (
                blurred(r, f, 26.0, 0.0, |n, f| {
                    n.powf(-1.15)
                        * low(f, 2600.0)
                        * (0.7 + bump(f, 450.0, 200.0) + 0.5 * bump(f, 1300.0, 500.0))
                }),
                true,
            ),
            Voice::Choir => (
                blurred(r, f, 30.0, 0.012, |n, f| {
                    n.powf(-0.9)
                        * (0.05
                            + bump(f, 520.0, 170.0)
                            + 0.55 * bump(f, 950.0, 180.0)
                            + 0.16 * bump(f, 2650.0, 320.0)
                            + 0.6 * bump(f, 280.0, 140.0))
                }),
                true,
            ),
            Voice::Drone => (
                blurred(r, f, 9.0, 0.02, |n, f| {
                    n.powf(-0.85)
                        * low(f, 1500.0)
                        * (0.6 + bump(f, 380.0, 150.0) + 0.7 * bump(f, 1050.0, 300.0))
                }),
                true,
            ),
            Voice::Flute => (
                blurred(r, f, 1.6, 0.05, |n, _| {
                    among(n, &[1.0, 0.34, 0.13, 0.05, 0.02])
                }),
                true,
            ),
            Voice::Shakuhachi => (
                blurred(r, f, 2.4, 0.16, |n, _| {
                    among(n, &[1.0, 0.5, 0.22, 0.05, 0.05, 0.02])
                }),
                true,
            ),
            Voice::Bone => (
                blurred(r, f, 3.0, 0.11, |n, _| {
                    among(n, &[1.0, 0.12, 0.2, 0.03, 0.05])
                }),
                true,
            ),
            Voice::Clarinet => (
                blurred(r, f, 1.2, 0.02, |n, f| {
                    among(n, &[1.0, 0.03, 0.46, 0.05, 0.24, 0.07, 0.13, 0.05, 0.05])
                        * low(f, 3000.0)
                }),
                true,
            ),
            Voice::Horn => (
                blurred(r, f, 2.6, 0.01, |n, f| {
                    among(n, &[1.0, 0.85, 0.6, 0.36, 0.22, 0.13, 0.08, 0.05]) * low(f, 1000.0)
                }),
                true,
            ),
            Voice::Fiddle => (
                blurred(r, f, 3.2, 0.015, |n, f| {
                    n.powf(-1.0)
                        * low(f, 4200.0)
                        * (0.45
                            + bump(f, 480.0, 120.0)
                            + 0.8 * bump(f, 850.0, 200.0)
                            + 0.7 * bump(f, 2500.0, 600.0))
                }),
                true,
            ),
            Voice::Concertina => {
                // Two reeds, a hair apart.
                let reed =
                    |n: f32, f: f32| n.powf(-0.8) * low(f, 3000.0) * (0.5 + bump(f, 900.0, 500.0));
                let mut a = blurred(r, f, 1.0, 0.008, reed);
                let b = blurred(r, f * 1.0045, 1.0, 0.0, reed);
                for (a, b) in a.iter_mut().zip(b) {
                    *a += 0.45 * b;
                }
                (a, true)
            }
            Voice::Drum => (beaten(r, 96.0, 74.0, 0.2, 0.3, 900.0), false),
            Voice::Taiko => (beaten(r, 104.0, 64.0, 0.34, 0.34, 600.0), false),
            Voice::Wood => (
                struck(
                    620.0,
                    &[(1.0, 1.0, 0.035), (2.6, 0.5, 0.018), (4.1, 0.2, 0.01)],
                ),
                false,
            ),
            Voice::Shaker => (shaken(r, 5200.0, 0.055), false),
            Voice::Sleigh => {
                let mut all = vec![0.0; (0.5 * RATE) as usize];
                for _ in 0..9 {
                    let at = (r.within(0.0, 0.05) * RATE) as usize;
                    let f = r.within(3100.0, 6400.0);
                    let one = struck(f, &[(1.0, 1.0, r.within(0.03, 0.09)), (1.51, 0.6, 0.03)]);
                    for (a, v) in all[at..].iter_mut().zip(one) {
                        *a += v;
                    }
                }
                (all, false)
            }
        };
        even(&mut wave, turns);
        Sample {
            wave,
            pitch: pitch as f32,
            turns,
        }
    }
}

/// As loud as any other: by what is heard of it, not by its peak.
fn even(wave: &mut [f32], turns: bool) {
    let n = if turns {
        wave.len()
    } else {
        wave.len().min((0.25 * RATE) as usize)
    };
    let power = wave[..n].iter().map(|v| v * v).sum::<f32>() / n as f32;
    let peak = wave.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let k = (0.16 / power.sqrt().max(1e-6)).min(0.95 / peak.max(1e-6));
    wave.iter_mut().for_each(|v| *v *= k);
}

fn bump(f: f32, at: f32, wide: f32) -> f32 {
    (-((f - at) / wide).powi(2)).exp()
}
fn low(f: f32, top: f32) -> f32 {
    1.0 / (1.0 + (f / top).powi(4)).sqrt()
}
fn among(n: f32, all: &[f32]) -> f32 {
    all.get(n as usize - 1).copied().unwrap_or(0.0)
}

/// A string plucked at `at` of its length, ringing for `t60` seconds: `soft`
/// is how fast its high notes die, `cut` how bright it is (Hz), `grit` how
/// much of the finger is heard, `body` the wood it is on (Hz, Q, how much).
#[allow(clippy::too_many_arguments)]
fn pluck(
    r: &mut Rng,
    f: f32,
    t60: f32,
    soft: f32,
    at: f32,
    cut: f32,
    grit: f32,
    body: &[(f32, f32, f32)],
) -> Vec<f32> {
    let period = RATE / f;
    // The damping is itself a delay of `soft` samples; the rest is made up
    // by an all-pass, so that it is in tune.
    let whole = (period - soft - 0.2).floor().max(2.0);
    let rest = period - soft - whole;
    let c = (1.0 - rest) / (1.0 + rest);
    let n = whole as usize;
    // The string as it is let go: every overtone it can have, but those
    // with a still point where the finger is. (Out of step with each other,
    // or they would all meet in one click.)
    let mut line = vec![0.0f32; n];
    let mut k = 1.0;
    while k * f < RATE * 0.42 && k <= whole / 2.0 {
        let a = (k * at * std::f32::consts::PI).sin().abs().max(0.04)
            * k.powf(-0.9)
            * (-k * f / cut).exp();
        let phase = r.within(0.0, TAU);
        for (i, v) in line.iter_mut().enumerate() {
            *v += a * (i as f32 / n as f32 * k * TAU + phase).sin();
        }
        k += 1.0;
    }
    let strength = (line.iter().map(|v| v * v).sum::<f32>() / n as f32).sqrt();
    let keep = 10f32.powf(-3.0 * period / RATE / t60);
    let len = ((t60 * 0.85).min(4.0) * RATE) as usize;
    let mut out = Vec::with_capacity(len);
    let mut nail = 0.0;
    let (mut k, mut x1, mut ax, mut ay) = (0, 0.0f32, 0.0f32, 0.0f32);
    let tuned: Vec<_> = body
        .iter()
        .map(|b| (Tuning::at(b.0, b.1, RATE), b.2))
        .collect();
    let mut wood = vec![Filter::default(); body.len()];
    for i in 0..len {
        let x = line[k];
        let damped = keep * ((1.0 - soft) * x + soft * x1);
        x1 = x;
        let y = c * damped + ax - c * ay;
        (ax, ay) = (damped, y);
        line[k] = y;
        k = (k + 1) % n;
        let mut v = x;
        for (w, (t, much)) in wood.iter_mut().zip(&tuned) {
            v += much * w.run(x, t).band;
        }
        let end = ((len - i) as f32 / (0.12 * RATE)).min(1.0);
        let start = (i as f32 / 24.0).min(1.0);
        // The nail or the hammer on it.
        nail += (r.noise() - nail) * 0.45;
        v += 1.6 * grit * strength * nail * (-(i as f32) / 90.0).exp();
        out.push(v * end * start);
    }
    out
}

/// Something struck: (times the pitch, how loud, how long to a third).
fn struck(f: f32, parts: &[(f32, f32, f32)]) -> Vec<f32> {
    let longest = parts.iter().fold(0.0f32, |m, p| m.max(p.2));
    let n = ((longest * 5.0).min(6.0) * RATE) as usize;
    let mut out = vec![0.0f32; n];
    for (i, &(times, loud, dies)) in parts.iter().enumerate() {
        let f = f * times;
        if f > RATE * 0.45 {
            continue;
        }
        let turn = f / RATE;
        let mut at = i as f32 * 0.137;
        let keep = (-1.0 / (dies * RATE)).exp();
        let mut g = loud;
        for (k, o) in out.iter_mut().enumerate() {
            let rise = (k as f32 / 30.0).min(1.0);
            let end = ((n - k) as f32 / 1200.0).min(1.0);
            *o += g * rise * end * (at * TAU).sin();
            at = (at + turn).fract();
            g *= keep;
        }
    }
    out
}

/// A skin falling from one pitch to another, and the slap on it.
fn beaten(r: &mut Rng, from: f32, to: f32, dies: f32, slap: f32, top: f32) -> Vec<f32> {
    let n = (dies * 5.0 * RATE) as usize;
    let mut at = 0.0f32;
    let mut dull = [0.0f32; 2];
    let k = 1.0 - (-TAU * top / RATE).exp();
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            let f = to + (from - to) * (-t / 0.035).exp();
            at = (at + f / RATE).fract();
            dull[0] += k * (r.noise() - dull[0]);
            dull[1] += k * (dull[0] - dull[1]);
            let skin =
                (at * TAU).sin() + 0.35 * (at * TAU * 1.59).sin() * (-t / (0.3 * dies)).exp();
            let start = (t / 0.002).min(1.0);
            start * (skin * (-t / dies).exp() + 3.0 * slap * dull[1] * (-t / 0.03).exp())
        })
        .collect()
}

fn shaken(r: &mut Rng, f: f32, dies: f32) -> Vec<f32> {
    let t = Tuning::at(f, 0.8, RATE);
    let mut b = Filter::default();
    (0..(dies * 6.0 * RATE) as usize)
        .map(|i| {
            let s = i as f32 / RATE;
            b.run(r.noise(), &t).band * (s / 0.012).min(1.0) * (-s / dies).exp()
        })
        .collect()
}

/// Many players of one note, or one who is alive: each overtone, as loud as
/// `loud` has it (which one, its Hz), spread over `cents`, with `air` of
/// breath about them. It goes round without a seam.
fn blurred(r: &mut Rng, f: f32, cents: f32, air: f32, loud: impl Fn(f32, f32) -> f32) -> Vec<f32> {
    const N: usize = 1 << 16;
    let bin = RATE / N as f32;
    let mut spec = vec![0.0f32; N / 2];
    let mut n = 1.0;
    let mut total = 0.0;
    while n * f < RATE * 0.46 {
        let a = loud(n, n * f);
        if a > 1e-4 {
            total += a * a;
            // (Spread wider the higher, as voices are.)
            let wide = ((cents / 1200.0).exp2() - 1.0) * f * n.powf(0.85);
            let w = (wide / bin).max(0.35);
            let mid = n * f / bin;
            let reach = (w * 3.5).ceil() as i32 + 1;
            // One alone is steady, with a little life about it; many beat
            // against each other. As much in all, however wide the spread.
            let share = a / w.sqrt();
            if cents < 5.0 {
                let b = mid.round() as usize;
                for (b, much) in [(b, 1.0), (b - 1, 0.05 * cents), (b + 1, 0.05 * cents)] {
                    if (1..N / 2).contains(&b) {
                        spec[b] += a * much;
                    }
                }
                n += 1.0;
                continue;
            }
            for k in -reach..=reach {
                let b = mid.round() as i32 + k;
                if b > 0 && (b as usize) < N / 2 {
                    let d = (b as f32 - mid) / w;
                    spec[b as usize] += share * (-0.5 * d * d).exp();
                }
            }
        }
        n += 1.0;
    }
    if air > 0.0 {
        // (Breath sits about the note and an octave or two over it.)
        let level = air * total.sqrt() / (f * 3.0 / bin).sqrt();
        for (b, s) in spec.iter_mut().enumerate() {
            let hz = b as f32 * bin;
            let shape = bump(hz, f * 1.5, f * 1.6) + 0.35 * bump(hz, 3400.0, 1900.0);
            *s += level * shape * (0.4 + 0.6 * r.within(0.0, 1.0));
        }
    }
    let mut re = vec![0.0f32; N];
    let mut im = vec![0.0f32; N];
    for (b, s) in spec.iter().enumerate().skip(1) {
        if *s > 1e-7 {
            let (sin, cos) = (r.within(0.0, TAU)).sin_cos();
            (re[b], im[b]) = (s * cos, s * sin);
            (re[N - b], im[N - b]) = (re[b], -im[b]);
        }
    }
    fourier(&mut re, &mut im);
    re
}

/// The Fourier transform, in place.
fn fourier(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if j > i {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let turn: Vec<[f32; 2]> = (0..n / 2)
        .map(|k| {
            let (s, c) = (std::f64::consts::TAU * k as f64 / n as f64).sin_cos();
            [c as f32, s as f32]
        })
        .collect();
    let mut half = 1;
    while half < n {
        let skip = n / (2 * half);
        for from in (0..n).step_by(2 * half) {
            for k in 0..half {
                let [c, s] = turn[k * skip];
                let (a, b) = (from + k, from + k + half);
                let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                re[a] += x;
                im[a] += y;
            }
        }
        half *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PITCHED: [Voice; 19] = [
        Voice::Harp,
        Voice::Lute,
        Voice::Dulcimer,
        Voice::Koto,
        Voice::Kantele,
        Voice::Bass,
        Voice::Celesta,
        Voice::Glass,
        Voice::Bowl,
        Voice::Strings,
        Voice::Choir,
        Voice::Flute,
        Voice::Clarinet,
        Voice::Horn,
        Voice::Fiddle,
        Voice::Concertina,
        Voice::Shakuhachi,
        Voice::Bone,
        Voice::Drone,
    ];

    /// How much of `f` there is in a wave.
    fn share(wave: &[f32], f: f64) -> f64 {
        let turn = std::f64::consts::TAU * f / f64::from(RATE);
        let n = wave.len() as f64;
        let (mut c, mut s) = (0.0, 0.0);
        for (i, v) in wave.iter().enumerate() {
            let hann = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n).cos();
            let (sin, cos) = (turn * i as f64).sin_cos();
            c += f64::from(*v) * hann * cos;
            s += f64::from(*v) * hann * sin;
        }
        c.hypot(s)
    }

    /// How each begins: a peak far over the rest of it is a click.
    #[test]
    fn none_of_them_clicks() {
        for v in PITCHED.into_iter().filter(|v| v.breath().is_none()) {
            for p in [48, 60, 72, 84] {
                let w = v.make(p).wave;
                let peak = w.iter().fold(0.0f32, |m, x| m.max(x.abs()));
                let n = w.len().min(1_500);
                let rms = (w[..n].iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt();
                let jump = w.windows(2).fold(0.0f32, |m, x| m.max((x[1] - x[0]).abs()));
                println!(
                    "{v:?} {p}: peak {peak:.2}, {:.1} times the rest, jump {jump:.2}",
                    peak / rms
                );
                assert!(peak / rms < 5.0, "{v:?} {p}");
            }
        }
    }

    /// Together they would sour, if one were a tenth of a half step off.
    #[test]
    fn every_instrument_is_in_tune() {
        for v in PITCHED {
            let pitches: &[i32] = if v == Voice::Bass {
                &[36, 45]
            } else {
                &[48, 60, 72, 81, 90]
            };
            for &p in pitches {
                let s = v.make(p);
                let wave = &s.wave[..s.wave.len().min(24_000)];
                let f = f64::from(hz(p as f32));
                let best = (-60i32..=60)
                    .map(|c| (c, share(wave, f * (f64::from(c) / 1200.0).exp2())))
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .expect("one of them");
                println!(
                    "{v:?} {p}: {} cents, {:.1} s",
                    best.0,
                    s.wave.len() as f32 / RATE
                );
                // (Many at once waver about it.)
                let many = matches!(v, Voice::Strings | Voice::Choir);
                assert!(
                    best.0.abs() <= if many { 30 } else { 10 },
                    "{v:?} {p} is {} cents off",
                    best.0
                );
                assert!(wave.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
            }
        }
    }
}
