//! Light that comes of what happens: the burst when a beacon catches, coins
//! that fly to the lantern, sparks for a find or a trial won; and what
//! glimmers in each land after dark.

use super::*;
use crate::gfx::roam::math::{add, lerp, sub};
use crate::gfx::roam::sparks::{self, GOLD};

/// What a burst of light is for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum What {
    /// Beacon number so-and-so has caught.
    Beacon(usize),
    /// So many sparks' worth of glims.
    Coins(usize),
    Find,
    /// The lantern is lit, or filled.
    Lantern,
    Won,
    Rank,
}

impl What {
    /// How long there is something of it to see (seconds).
    fn lasts(self) -> f64 {
        match self {
            What::Beacon(_) => 9.0,
            What::Coins(_) => 1.7,
            What::Find => 1.0,
            What::Lantern => 0.9,
            What::Won => 4.5,
            What::Rank => 3.2,
        }
    }
}

struct Burst {
    what: What,
    at: Place,
    born: f64,
    /// Which way they looked then.
    way: f32,
}

#[derive(Default)]
pub struct Glow {
    bursts: Vec<Burst>,
    /// Glims and rank as they were a frame ago.
    had: Option<(u32, u32)>,
}

/// How fast the light of a beacon goes out over the land (m/s), how long
/// after it catches, and how far it can be seen to go.
const WAVE: f64 = 95.0;
const WAVE_AFTER: f64 = 0.35;
const WAVE_FAR: f64 = 620.0;

/// The same for each spark every time: a number from 0 to 1.
fn own(k: usize, n: usize) -> f32 {
    let x = ((k * 7 + n * 131 + 17) as f32 * 12.9898).sin() * 43_758.547;
    x - x.floor()
}

/// Where a spark let fly at `v` is after `t` seconds: the air slows it at
/// `drag`, and it falls at `g`.
fn flown(v: V3, drag: f32, g: f32, t: f32) -> V3 {
    let k = (1.0 - (-drag * t).exp()) / drag;
    [v[0] * k, v[1] * k - g * (t - k) / drag, v[2] * k]
}

impl Glow {
    /// What has happened since the last frame.
    fn see(
        &mut self,
        events: &[String],
        pack: (u32, u32),
        (at, way): (Place, f32),
        plan: &Plan,
        now: f64,
    ) {
        self.bursts
            .retain(|b| (0.0..b.what.lasts()).contains(&(now - b.born)));
        let mut new = |what, at| {
            if self.bursts.len() < 12 {
                self.bursts.push(Burst {
                    what,
                    at,
                    born: now,
                    way,
                });
            }
        };
        for e in events {
            let mut words = e.split(':');
            match (words.next(), words.next()) {
                (Some("lit"), Some(k)) => {
                    let k = k.parse().unwrap_or(0usize);
                    if let Some(b) = plan.beacons.get(k) {
                        new(What::Beacon(k), *b);
                    }
                }
                (Some("got"), _) => new(What::Find, at),
                (Some("sound"), Some("light")) => new(What::Lantern, at),
                (Some("sound"), Some("medal")) => new(What::Won, at),
                _ => {}
            }
        }
        if let Some((glims, rank)) = self.had {
            if pack.0 > glims {
                new(What::Coins((5 + (pack.0 - glims) as usize / 4).min(30)), at);
            }
            if pack.1 > rank {
                new(What::Rank, at);
            }
        }
        self.had = Some(pack);
    }
}

impl Game {
    /// How bright the nearest fire burns, a beacon in full being 1; how far
    /// the light of one just lit has come, and how bright it still is.
    pub(super) fn blaze(&self, fire: Place) -> V3 {
        let t = self.clock as f32;
        let flicker = 0.93 + 0.05 * (t * 7.1).sin() * (t * 3.3).sin() + 0.03 * (t * 13.7).sin();
        let mut burns = 1.0;
        if let (Some(plan), None) = (&self.plan, self.thrown) {
            for (b, k) in plan.beacons.iter().zip(self.burning) {
                if far(*b, fire) < 1.0 {
                    burns = k * k;
                }
            }
        }
        let wave = self.glow.bursts.iter().rev().find_map(|b| {
            let r = (self.clock - b.born - WAVE_AFTER) * WAVE;
            let shown = matches!(b.what, What::Beacon(_)) && far(b.at, fire) < 1.0;
            (shown && (0.0..WAVE_FAR).contains(&r)).then_some(r)
        });
        let (r, bright) = match wave {
            Some(r) if !self.skies.gentle => (r as f32, (1.0 - r / WAVE_FAR).powf(1.4) as f32),
            _ => (0.0, 0.0),
        };
        [burns * flicker, r, bright]
    }

    /// Everything that glows of itself, added to `m`; `rel` is where the
    /// mesh has a place.
    pub(super) fn set_alight(&mut self, m: &mut Mesh, plan: &Plan, rel: &dyn Fn(Place) -> V3) {
        let now = self.clock;
        let at = self.lantern;
        let has = (self.pack.glims, self.pack.rank());
        self.glow
            .see(&self.events, has, (at, self.view[0] as f32), plan, now);

        let lantern = rel(at);
        let t = (now % 3600.0) as f32;
        let night = match self.hour_now() {
            TimeOfDay::Night => 1.0,
            TimeOfDay::Evening => 0.45,
            TimeOfDay::Day => 0.0,
        };
        if self.showing.is_none() && self.pack.light > 0.0 {
            let burns = wares::FLAMES[self.dress.fit.flame].falls;
            let full = (self.pack.light / self.stats.get(Stat::Light)).clamp(0.0, 1.0) as f32;
            let top = burns.iter().fold(0.01f32, |a, b| a.max(*b));
            let c = scale(burns, 1.0 / top);
            let k = (0.12 + 0.3 * night) * (0.4 + 0.6 * full) * (0.95 + 0.05 * (t * 9.0).sin());
            sparks::halo(m, lantern, 0.85, scale(c, k), 0.0);
            if night > 0.0 {
                self.dust(m, lantern, scale(c, 0.55 * night), t);
            }
        }
        for b in &self.glow.bursts {
            let from = rel([b.at[0], b.at[1], b.at[2]]);
            let age = (now - b.born) as f32;
            match b.what {
                What::Beacon(_) => {
                    let foot = rel([b.at[0], self.stands_on(b.at), b.at[2]]);
                    let gentle = self.skies.gentle;
                    catches(m, add(foot, [0.0, props::BOWL + 0.4, 0.0]), age, gentle);
                }
                What::Coins(n) => coins(m, from, lantern, n, age),
                What::Find => found(m, from, age),
                What::Lantern => {
                    let k = (-age * 5.0).exp();
                    sparks::halo(m, lantern, 1.6, scale(GOLD, 0.9 * k), 0.0);
                    puff(m, lantern, 9, 1.5, age / 0.9, GOLD);
                }
                What::Won => won(m, from, b.way, age),
                What::Rank => rose(m, rel(self.you.at), age),
            }
        }
        if night > 0.0 {
            self.after_dark(m, night, t, rel);
        }
    }

    /// Dust adrift in the lantern's light.
    fn dust(&self, m: &mut Mesh, lantern: V3, c: V3, t: f32) {
        const BOX: f32 = 7.0;
        for k in 0..34 {
            let s = [own(k, 1), own(k, 2), own(k, 3)];
            let drift = [0.10, 0.03, 0.07];
            // Pinned to the land: they stay where they hang as you go by.
            let d: V3 = std::array::from_fn(|i| {
                let v = s[i] * BOX + drift[i] * t + 0.25 * (t * (0.4 + s[i]) + s[2] * 40.0).sin();
                (v - lantern[i]).rem_euclid(BOX) - BOX / 2.0
            });
            let near = 1.0 - (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() / (BOX / 2.0);
            if near > 0.0 {
                let c = scale(c, near * near * (0.6 + 0.4 * (t * 1.3 + s[0] * 50.0).sin()));
                sparks::spark(m, add(lantern, d), 0.009, c, [0.0; 3]);
            }
        }
    }

    /// What glimmers in the land about you once it is dark: glow-worms on
    /// the pass, the sea off the coast, frost in the lantern's light.
    fn after_dark(&self, m: &mut Mesh, night: f32, t: f32, rel: &dyn Fn(Place) -> V3) {
        let (cell, n) = match self.land {
            2 => (6.5, 5),
            3 => (4.5, 8),
            5 => (1.1, 7),
            _ => return,
        };
        let p = self.you.at;
        let (cx, cz) = ((p[0] / cell).floor() as i64, (p[2] / cell).floor() as i64);
        let water = self.water().unwrap_or(-1e9);
        for i in -n..=n {
            for j in -n..=n {
                let (x, z) = (cx + i, cz + j);
                let k = (x.rem_euclid(997) * 131 + z.rem_euclid(991) * 7) as usize;
                let [a, b, c] = [own(k, 5), own(k, 6), own(k, 7)];
                if a > 0.55 {
                    continue;
                }
                let q = [
                    (x as f64 + f64::from(b)) * cell,
                    0.0,
                    (z as f64 + f64::from(c)) * cell,
                ];
                let edge = 1.0 - (far(p, q) / (cell * n as f64)).min(1.0) as f32;
                let edge = (edge * 3.0).min(1.0);
                let Some(g) = self.ground(q[0], q[2]).filter(|_| edge > 0.0) else {
                    continue;
                };
                let beat = (t * (0.5 + 0.6 * b) + 40.0 * c).sin();
                match self.land {
                    2 if g > water => {
                        let k = edge * night * (0.55 + 0.45 * beat);
                        let at = rel([q[0], g + 0.16, q[2]]);
                        sparks::spark(m, at, 0.035, scale([0.42, 0.75, 0.16], k), [0.0; 3]);
                        sparks::halo(m, at, 0.4, scale([0.2, 0.4, 0.08], 0.4 * k), 0.0);
                    }
                    3 if g < water - 0.2 => {
                        // Seldom, and only for a moment.
                        let k = edge * night * ((beat - 0.8) * 5.0).max(0.0);
                        if k > 0.0 {
                            let at = rel([q[0], water + 0.05, q[2]]);
                            let long = [0.12 + 0.1 * b, 0.0, 0.04];
                            sparks::spark(m, at, 0.05, scale([0.16, 0.5, 0.72], 1.2 * k), long);
                        }
                    }
                    5 if g > water => {
                        // Each shows as you come to stand just so.
                        let turn = (p[0] + 0.7 * p[2]) as f32 * 2.0 + t * 0.35;
                        let k = ((turn * (0.6 + b) + 60.0 * a).sin() - 0.86).max(0.0) * 7.0;
                        if k > 0.0 {
                            let at = rel([q[0], g + 0.02, q[2]]);
                            let c = lerp([1.0, 0.75, 0.45], [0.7, 0.85, 1.0], c);
                            sparks::spark(m, at, 0.011, scale(c, 1.5 * k * edge), [0.0; 3]);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

/// A handful of sparks out of `p`, gone when `f` is 1.
fn puff(m: &mut Mesh, p: V3, n: usize, fast: f32, f: f32, c: V3) {
    for k in 0..n {
        let a = k as f32 * 2.4 + own(k, 1);
        let up = own(k, 2) * 1.6 - 0.5;
        let v = scale([a.cos(), up, a.sin()], fast * (0.5 + 0.7 * own(k, 3)));
        let at = |f: f32| add(p, flown(v, 3.0, 1.5, f));
        let c = scale(c, 1.5 * (1.0 - f).max(0.0).powi(2));
        sparks::spark(m, at(f), 0.014, c, scale(sub(at(f + 0.03), at(f)), 0.5));
    }
}

/// A beacon catches: a flash (none if `gentle`), rays, and a fountain of
/// sparks that come down round it.
fn catches(m: &mut Mesh, p: V3, age: f32, gentle: bool) {
    let bright = if gentle { 0.3 } else { 1.3 };
    let flash = (age * 9.0).min(1.0) * (-(age - 0.1).max(0.0) * 1.5).exp();
    sparks::halo(m, p, 15.0, scale([1.0, 0.45, 0.11], bright * flash), 0.02);
    if age < 3.5 {
        let k = (age * 3.0).min(1.0) * (1.0 - age / 3.5).powi(2);
        let r = 6.0 + 5.0 * (1.0 - (-age * 2.0).exp());
        sparks::rays(m, p, r, scale([1.0, 0.46, 0.12], 0.9 * k), age * 0.35);
    }
    for k in 0..150 {
        // Most of them at once, and more for a while after.
        let after = 0.12 + 1.6 * own(k, 1) * own(k, 1);
        let life = 1.8 + 2.4 * own(k, 2);
        let t = age - after;
        if !(0.0..life).contains(&t) {
            continue;
        }
        let a = own(k, 3) * std::f32::consts::TAU;
        let wide = 1.0 + 4.2 * own(k, 4);
        let v = [a.cos() * wide, 9.0 + 11.0 * own(k, 5), a.sin() * wide];
        let at = |t: f32| add(p, flown(v, 1.1, 5.5, t));
        let f = t / life;
        let c = lerp([1.0, 0.50, 0.12], [1.0, 0.16, 0.02], (f * 1.5).min(1.0));
        let wink = 0.7 + 0.3 * (t * 26.0 + own(k, 6) * 60.0).sin();
        let long = scale(sub(at(t + 0.035), at(t)), 0.6);
        let c = scale(c, 1.7 * (1.0 - f).powf(1.2) * wink);
        sparks::spark(m, at(t), 0.03, c, long);
    }
}

/// Glims: they leap up in front, hang a moment, and fly into the lantern.
fn coins(m: &mut Mesh, from: V3, lantern: V3, n: usize, age: f32) {
    for k in 0..n {
        let t = age - 0.35 * own(k, 1);
        let whole = 0.85 + 0.4 * own(k, 2);
        if !(0.0..whole).contains(&t) {
            continue;
        }
        let a = k as f32 * 2.4;
        let v = [
            a.cos() * (1.0 + 2.0 * own(k, 3)),
            3.6 + 2.4 * own(k, 4),
            a.sin() * (1.0 + 2.0 * own(k, 3)),
        ];
        let at = |t: f32| {
            let u = (t / whole).clamp(0.0, 1.0);
            lerp(add(from, flown(v, 3.2, 3.0, t)), lantern, u * u * u * u)
        };
        let shine = 0.65 + 0.35 * (t * 30.0 + k as f32).sin();
        let long = scale(sub(at(t + 0.02), at(t)), 0.6);
        let c = scale([1.0, 0.50, 0.08], 1.6 * shine * (t * 10.0).min(1.0));
        sparks::spark(m, at(t), 0.018, c, long);
    }
    // The lantern takes them in.
    let k = ((age - 0.8) * 5.0).clamp(0.0, 1.0) * (1.7 - age).max(0.0) / 0.9;
    sparks::halo(m, lantern, 1.1, scale(GOLD, 0.8 * k), 0.0);
}

/// Something picked up.
fn found(m: &mut Mesh, p: V3, age: f32) {
    sparks::halo(m, p, 0.9, scale(GOLD, 0.6 * (-age * 6.0).exp()), 0.0);
    puff(m, p, 12, 2.1, age, [1.0, 0.82, 0.5]);
}

/// A trial won: embers thrown high, that open out like flowers.
fn won(m: &mut Mesh, p: V3, way: f32, age: f32) {
    const COLOURS: [V3; 3] = [[1.0, 0.50, 0.10], [1.0, 0.26, 0.04], [1.0, 0.70, 0.34]];
    for (n, c) in COLOURS.into_iter().enumerate() {
        let t = age - 0.55 * n as f32;
        if t < 0.0 {
            continue;
        }
        // Ahead of them, where they are looking.
        let a = way + [-0.32, 0.30, 0.02][n];
        let top = [a.sin() * 24.0, [8.0, 9.5, 12.0][n], -a.cos() * 24.0];
        let up = |t: f32| {
            let u = (t / 0.8).min(1.0);
            let ahead = scale(top, 0.75 + 0.25 * u);
            add(p, [ahead[0], top[1] * u * (2.0 - u), ahead[2]])
        };
        if t < 0.8 {
            let long = scale(sub(up(t), up((t - 0.09).max(0.0))), 0.5);
            sparks::spark(m, up(t), 0.05, scale(c, 1.8), long);
            continue;
        }
        let (t, mid) = (t - 0.8, add(p, top));
        sparks::halo(m, mid, 6.0, scale(c, 0.8 * (-t * 6.0).exp()), 0.0);
        for k in 0..70 {
            let life = 1.5 + 0.9 * own(k, n);
            if t >= life {
                continue;
            }
            // Evenly over a ball.
            let y = 1.0 - 2.0 * (k as f32 + 0.5) / 70.0;
            let (r, a) = ((1.0 - y * y).sqrt(), k as f32 * 2.399_963);
            let v = scale([r * a.cos(), y, r * a.sin()], 9.5 + 2.0 * own(k, 8));
            let at = |t: f32| add(mid, flown(v, 2.1, 2.6, t));
            let f = t / life;
            let wink = 0.7 + 0.3 * (t * 24.0 + own(k, 9) * 60.0).sin();
            let long = scale(sub(at(t + 0.04), at(t)), 0.6);
            sparks::spark(m, at(t), 0.05, scale(c, 1.6 * (1.0 - f) * wink), long);
        }
    }
}

/// A rank more: light that winds up round them from the ground.
fn rose(m: &mut Mesh, foot: V3, age: f32) {
    let k = (age * 3.0).min(1.0) * (1.0 - age / 3.2).max(0.0);
    let mid = add(foot, [0.0, 1.2, 0.0]);
    sparks::halo(m, mid, 3.0, scale(GOLD, 0.35 * k), 0.0);
    for n in 0..64 {
        let t = age - 1.3 * n as f32 / 64.0;
        if !(0.0..1.8).contains(&t) {
            continue;
        }
        let at = |t: f32| {
            let a = n as f32 * std::f32::consts::PI + t * 4.2;
            let r = 1.05 - 0.3 * t;
            add(foot, [r * a.cos(), 0.1 + 1.9 * t, r * a.sin()])
        };
        let c = lerp([1.0, 0.5, 0.12], [1.0, 0.86, 0.55], t / 1.8);
        let long = scale(sub(at(t + 0.05), at(t)), 0.5);
        let bright = (t * 6.0).min(1.0) * (1.0 - t / 1.8);
        sparks::spark(m, at(t), 0.018, scale(c, 1.5 * bright), long);
    }
}
