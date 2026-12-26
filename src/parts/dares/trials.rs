//! The trials: gates to go through in order against the clock, by glider,
//! horse and boat, or on foot where there is no water.

use super::dark::*;
use serde::{Deserialize, Serialize};

/// The most a medal may take, as shares of a trial's par: bronze, silver,
/// gold.
const SHARES: [f64; 3] = [1.6, 1.25, 1.0];
/// Each land asks a little more.
const HARDER: f64 = 0.02;
/// Seconds added for a gate gone by.
const MISSED: f64 = 3.0;
/// How often your run is written down, to be raced against (s).
const EVERY: f64 = 0.5;

/// How a trial is gone round.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum By {
    Glider,
    Horse,
    Boat,
    Foot,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Gate {
    pub at: Place,
    pub heading: f64,
    pub climb: f64,
    /// Half its width.
    pub r: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Course {
    pub by: By,
    pub start: Place,
    pub heading: f64,
    pub gates: Vec<Gate>,
    /// What a good run takes (s), before anything is bought.
    pub par: f64,
}

/// The best run at a trial so far.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Best {
    /// Seconds; nought if it has not been finished.
    #[serde(default)]
    pub time: f64,
    #[serde(default)]
    pub medal: u8,
    /// Where you were every half second, in decimetres from the start.
    #[serde(default)]
    pub trail: Vec<[i32; 3]>,
}

pub struct Run {
    pub k: usize,
    pub gate: usize,
    pub clock: f64,
    /// Seconds to the start.
    pub ready: f64,
    pub missed: usize,
    /// Gates gone through near the middle, one after another.
    pub clean: usize,
    trail: Vec<[i32; 3]>,
    stray: f64,
    was: Place,
}

#[derive(Default)]
pub struct Trials {
    pub courses: Vec<Course>,
    pub best: Vec<Best>,
    pub on: Option<Run>,
}

/// What the game is to do for a trial.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Do {
    /// Stand (or sit, or hang) at the start, facing the way it goes.
    Hold(usize),
    Go,
    /// A gate taken: how well (0 to 1).
    Push(f64),
    Finished {
        k: usize,
        medal: u8,
        /// The medal had before.
        before: u8,
    },
    Over,
}

pub fn going(by: By) -> Going {
    match by {
        By::Glider => Going::Glide,
        By::Horse => Going::Horse,
        By::Boat => Going::Boat,
        By::Foot => Going::Foot,
    }
}

pub fn name(by: By) -> &'static str {
    match by {
        By::Glider => "Kite run",
        By::Horse => "Night post",
        By::Boat => "Lamp regatta",
        By::Foot => "Fell run",
    }
}

/// The times to beat for bronze, silver and gold.
pub fn times(c: &Course, land: usize) -> [f64; 3] {
    SHARES.map(|s| (c.par * (s - HARDER * land as f64) * 10.0).round() / 10.0)
}

fn medal(c: &Course, land: usize, time: f64) -> u8 {
    times(c, land).iter().filter(|t| time <= **t).count() as u8
}

/// Minutes, seconds and tenths.
pub fn clock(t: f64) -> String {
    let tenths = (t * 10.0).round() as i64;
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}

impl Trials {
    /// The trial whose post is within reach.
    pub fn by(&self, p: Place) -> Option<usize> {
        self.courses.iter().position(|c| {
            let reach = if c.by == By::Boat { 7.0 } else { 3.6 };
            flat(c.start, p) < reach && (c.start[1] - p[1]).abs() < 5.0
        })
    }

    pub fn begin(&mut self, k: usize, out: &mut Out) {
        self.on = Some(Run {
            k,
            gate: 0,
            clock: 0.0,
            ready: 3.0,
            missed: 0,
            clean: 0,
            trail: Vec::new(),
            stray: 0.0,
            was: self.courses[k].start,
        });
        out.say(format!("begun:{k}"));
        out.say("sound:count");
    }

    pub fn give_up(&mut self, out: &mut Out) {
        if self.on.take().is_some() {
            out.say("over");
        }
    }

    pub fn step(&mut self, here: &Now, again: bool, out: &mut Out, dt: f64) -> Option<Do> {
        let run = self.on.as_mut()?;
        let c = &self.courses[run.k];
        if again && run.clock > 1.0 {
            let k = run.k;
            self.begin(k, out);
            return Some(Do::Hold(k));
        }
        if run.ready > 0.0 {
            let was = run.ready.ceil();
            run.ready -= dt;
            if run.ready <= 0.0 {
                out.say("sound:go");
                out.say("go");
                return Some(Do::Go);
            }
            if run.ready.ceil() < was {
                out.say("sound:count");
            }
            return Some(Do::Hold(run.k));
        }
        run.clock += dt;
        while run.trail.len() as f64 * EVERY < run.clock && run.trail.len() < 1200 {
            let d: [i32; 3] =
                std::array::from_fn(|i| ((here.at[i] - c.start[i]) * 10.0).round() as i32);
            run.trail.push(d);
        }
        let was = std::mem::replace(&mut run.was, here.at);
        let g = c.gates[run.gate];
        // Which side of it they are on, and which they were.
        let (s, co) = g.heading.sin_cos();
        let along = |p: Place| (p[0] - g.at[0]) * s + (p[2] - g.at[2]) * co;
        let (a, b) = (along(was), along(here.at));
        let mut did = None;
        if a < 0.0 && b >= 0.0 {
            let u = -a / (b - a).max(1e-6);
            let p: Place = std::array::from_fn(|i| was[i] + (here.at[i] - was[i]) * u);
            let mut off = ((p[0] - g.at[0]) * co - (p[2] - g.at[2]) * s).abs();
            if c.by == By::Glider {
                off = off.hypot(p[1] + 1.2 - g.at[1]);
            }
            let right = here.going == going(c.by);
            let through = right && off < g.r + 0.5;
            // (Going by on the far side of a hill is not going by.)
            if through || off < 45.0 {
                run.gate += 1;
                if through {
                    let clean = off < g.r * 0.5;
                    run.clean = if clean { run.clean + 1 } else { 0 };
                    out.say(format!("gate:{}:{}:{}", run.gate, c.gates.len(), run.clean));
                    out.say(format!("sound:ring{}", 1 + run.gate % 9));
                    did = Some(Do::Push(if clean { 1.0 } else { 0.4 }));
                } else {
                    run.missed += 1;
                    run.clean = 0;
                    out.say("missed");
                    out.say("sound:dull");
                }
            }
        }
        if run.gate >= c.gates.len() {
            let k = run.k;
            let time = run.clock + MISSED * run.missed as f64;
            let won = medal(c, here.land, time);
            let best = &mut self.best[k];
            let before = best.medal;
            let first = best.time <= 0.0;
            if first || time < best.time {
                best.time = (time * 100.0).round() / 100.0;
                best.trail = std::mem::take(&mut run.trail);
            }
            best.medal = before.max(won);
            out.say(format!(
                "done:{k}:{won}:{:.2}:{}:{}",
                time,
                u8::from(first || time <= best.time),
                run.missed
            ));
            out.say(if won > 0 { "sound:medal" } else { "sound:note" });
            self.on = None;
            return Some(Do::Finished {
                k,
                medal: won,
                before,
            });
        }
        // Too far off, or not going as it is to be gone.
        let off = flat(g.at, here.at) > 40.0 + 1.6 * flat(g.at, self.last(run_gate(&self.on)));
        let run = self.on.as_mut()?;
        let c = &self.courses[run.k];
        let wrong = here.going != going(c.by) && !(c.by == By::Glider && run.clock < 1.0);
        run.stray = if off || wrong { run.stray + dt } else { 0.0 };
        if run.stray > 6.0 || run.clock > c.par * 4.0 {
            self.give_up(out);
            return Some(Do::Over);
        }
        did
    }

    /// The gate before gate `n` of the run now on (or the start).
    fn last(&self, n: usize) -> Place {
        let Some(run) = &self.on else {
            return [0.0; 3];
        };
        let c = &self.courses[run.k];
        if n > 0 {
            c.gates[n - 1].at
        } else {
            c.start
        }
    }

    /// Where your best run was just now, and a little before: newest first.
    pub fn ghost(&self) -> Vec<Place> {
        let Some(run) = &self.on else {
            return Vec::new();
        };
        let trail = &self.best[run.k].trail;
        let start = self.courses[run.k].start;
        let at = |t: f64| -> Option<Place> {
            let f = t / EVERY;
            let i = f as usize;
            let (a, b) = (trail.get(i)?, trail.get(i + 1)?);
            let u = f.fract();
            Some(std::array::from_fn(|k| {
                start[k] + (a[k] as f64 + (b[k] - a[k]) as f64 * u) / 10.0
            }))
        };
        (0..12)
            .map_while(|k| {
                let t = run.clock - 0.12 * k as f64;
                if t < 0.0 {
                    None
                } else {
                    at(t)
                }
            })
            .collect()
    }
}

fn run_gate(run: &Option<Run>) -> usize {
    run.as_ref().map_or(0, |r| r.gate)
}

#[cfg(test)]
mod tests {
    use super::super::dark::tests::here;
    use super::*;

    fn straight() -> Trials {
        let gates = (1..=4)
            .map(|k| Gate {
                at: [0.0, 0.0, 50.0 * k as f64],
                heading: 0.0,
                climb: 0.0,
                r: 2.5,
            })
            .collect();
        Trials {
            courses: vec![Course {
                by: By::Foot,
                start: [0.0; 3],
                heading: 0.0,
                gates,
                par: 21.0,
            }],
            best: vec![Best::default()],
            on: None,
        }
    }

    fn run(t: &mut Trials, speed: f64, off: f64) -> Option<Do> {
        let mut out = Out::default();
        t.begin(0, &mut out);
        let mut h = here([off, 0.0, 0.0]);
        for _ in 0..20_000 {
            let did = t.step(&h, false, &mut out, 0.01);
            if matches!(did, Some(Do::Finished { .. } | Do::Over)) {
                return did;
            }
            if !matches!(did, Some(Do::Hold(_))) {
                h.at[2] += speed * 0.01;
            }
        }
        None
    }

    #[test]
    fn medals_go_by_time_and_gates_gone_by_cost() {
        let mut t = straight();
        let Some(Do::Finished { medal, before, .. }) = run(&mut t, 10.0, 0.0) else {
            panic!("not finished")
        };
        assert_eq!((medal, before), (3, 0));
        assert!((t.best[0].time - 20.0).abs() < 0.1);
        // Beside the gates: twelve seconds more, and the best stands.
        let Some(Do::Finished { medal, before, .. }) = run(&mut t, 10.0, 6.0) else {
            panic!("not finished")
        };
        assert_eq!((medal, before), (1, 3));
        assert!((t.best[0].time - 20.0).abs() < 0.1);
        assert_eq!(t.best[0].medal, 3);
        assert_eq!(clock(83.46), "1:23.5");
    }
}
