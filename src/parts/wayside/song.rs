//! Five that sing, in a ring by the lane: they give out a tune, and want
//! it given back. After that they are there to be played.

use super::words;
use crate::game::{Here, Way};
use crate::gfx::roam::rests::{arc, RING};
use crate::gfx::roam::survey::Place;
use crate::gfx::roam::wayside::Stop;

/// How long each round's tune is.
const ROUNDS: [usize; 3] = [3, 4, 5];
/// Seconds from one note to the next as they sing.
const BEAT: f64 = 0.62;

#[derive(Default)]
enum Turn {
    /// Waiting to be listened to.
    #[default]
    Quiet,
    /// Singing: seconds until the next note, and which that is.
    Sings(f64, usize),
    /// Heard out: how many have been given back.
    Waits(usize),
}

#[derive(Default)]
pub struct Song {
    at: Option<Stop>,
    pub places: Vec<Place>,
    /// How lately each has sounded, 1 to 0.
    pub rung: [f32; 5],
    tune: Vec<usize>,
    round: usize,
    turn: Turn,
    seed: u32,
}

/// What came of a step.
#[derive(PartialEq)]
pub enum Came {
    Nothing,
    /// They have the whole of it back.
    Sung,
}

impl Song {
    pub fn new(stop: Option<Stop>, land: usize) -> Song {
        let places = stop.map_or_else(Vec::new, |s| {
            (0..5)
                .map(|k| {
                    // (From the front, clockwise as seen from above.)
                    let a = s.facing + arc(k);
                    [s.at[0] + RING * a.sin(), s.at[1], s.at[2] + RING * a.cos()]
                })
                .collect()
        });
        Song {
            at: stop,
            places,
            seed: 77 + land as u32 * 1031,
            ..Default::default()
        }
    }

    /// Which way the `k`th faces: the middle.
    pub fn facing(&self, k: usize) -> f64 {
        self.at.map_or(0.0, |s| s.facing + arc(k)) + std::f64::consts::PI
    }

    fn sound(&mut self, here: &mut Here, k: usize) {
        self.rung[k] = 1.0;
        here.sound(&format!("way-{}-{k}", here.land()));
    }

    /// A new tune: never the same note three times, nor the last twice.
    fn compose(&mut self) {
        let mut next = || {
            self.seed = (self.seed)
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223);
            (self.seed >> 9) as usize
        };
        self.tune.clear();
        while self.tune.len() < ROUNDS[self.round] {
            let k = next() % 5;
            if self.tune.last() != Some(&k) {
                self.tune.push(k);
            }
        }
    }

    pub fn step(&mut self, here: &mut Here, sung: bool) -> Came {
        let dt = here.dt;
        for r in &mut self.rung {
            *r = (*r - 1.1 * dt as f32).max(0.0);
        }
        let Some(stop) = self.at else {
            return Came::Nothing;
        };
        let away = here.away(stop.at);
        if away > 26.0 {
            (self.turn, self.round) = (Turn::Quiet, 0);
            return Came::Nothing;
        }
        if let Turn::Sings(left, k) = &mut self.turn {
            *left -= dt;
            if *left <= 0.0 {
                let n = *k;
                (*left, *k) = (BEAT, n + 1);
                match self.tune.get(n).copied() {
                    Some(note) => self.sound(here, note),
                    None => self.turn = Turn::Waits(0),
                }
            }
            return Came::Nothing;
        }
        if here.way() != Way::Foot || (here.at()[1] - stop.at[1]).abs() > 3.0 {
            return Came::Nothing;
        }
        let (listen, touch) = words::SINGERS[here.land()];
        let near = (self.places.iter().enumerate())
            .map(|(k, p)| (k, here.away(*p)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((k, _)) = near.filter(|n| n.1 < 1.75) {
            if !here.offer(format!("[E] {touch}")) {
                return Came::Nothing;
            }
            self.sound(here, k);
            let Turn::Waits(got) = self.turn else {
                return Came::Nothing;
            };
            if self.tune.get(got) != Some(&k) {
                here.sound("dull");
                here.say(None, words::AGAIN);
                self.turn = Turn::Sings(1.5, 0);
            } else if got + 1 < self.tune.len() {
                self.turn = Turn::Waits(got + 1);
            } else if self.round + 1 < ROUNDS.len() {
                self.round += 1;
                self.compose();
                here.say(None, words::MORE);
                self.turn = Turn::Sings(1.6, 0);
            } else {
                (self.turn, self.round) = (Turn::Quiet, 0);
                self.rung = [1.0; 5];
                return Came::Sung;
            }
        } else if !sung && away < 2.5 && here.offer(format!("[E] {listen}")) {
            // (Again from the start of this round, if they have lost it.)
            if self.tune.is_empty() || matches!(self.turn, Turn::Quiet) {
                self.compose();
                here.say(None, words::SING);
            }
            self.turn = Turn::Sings(0.5, 0);
        }
        Came::Nothing
    }

    /// For a script that plays: the next to touch, or none while they sing.
    pub fn next(&self) -> Option<Place> {
        match self.turn {
            Turn::Waits(got) => self.tune.get(got).map(|k| self.places[*k]),
            _ => None,
        }
    }
}
