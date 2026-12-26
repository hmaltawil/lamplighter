//! The post's jobs: made up from a number, as many as anyone wants.

use super::places::Lay;
use super::story::{person, Spot, Task, Thing, Who, PEOPLE, VILLAGES};
use super::Now;
use lamplighter_rules::pack::RICHER;
use serde::{Deserialize, Serialize};

/// Jobs done for each rise in what the post pays, and the names that go
/// with them.
pub const RISE: u32 = 5;
pub const NAMES: [&str; 6] = [
    "New at the post",
    "Known at the post",
    "Trusted with parcels",
    "Trusted with secrets",
    "Pride of the post",
    "Legend of the post",
];

pub fn standing(jobs: u32) -> usize {
    (jobs / RISE).min(5) as usize
}

/// Work taken from the post: worked out again from its number.
#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
pub struct Job {
    pub land: usize,
    pub seed: u32,
}

/// A job as its number has it.
pub struct Work {
    pub now: Now,
    /// Glims, as they are in the Vale, and as they come out here.
    pub pays: u32,
    pub worth: u32,
    /// How it is asked, and what is said of it once it is done.
    pub asks: String,
    pub done: &'static str,
}

/// Numbers that look drawn from a hat, the same for the same seed.
pub struct Dice(pub u32);

impl Dice {
    pub fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let mut x = self.0;
        x ^= x >> 15;
        x = x.wrapping_mul(0x2c1b_3c6d);
        x ^= x >> 12;
        f64::from(x) / f64::from(u32::MAX)
    }
    pub fn of(&mut self, n: usize) -> usize {
        ((self.roll() * n as f64) as usize).min(n - 1)
    }
}

pub fn seed_of(id: &str, step: usize) -> u32 {
    id.bytes().fold(2_166_136_261 ^ step as u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(16_777_619)
    })
}

/// Who hands out work in a land.
pub fn post(land: usize) -> Who {
    let p = PEOPLE.iter().find(|p| p.post && p.land == land);
    p.expect("a post in every land").who
}

/// How many kinds of job a land has. (Strays only where there are herds.)
fn kinds(land: usize) -> u32 {
    match land {
        0 | 2 | 5 => 4,
        _ => 3,
    }
}

/// The three on offer, of different kinds, once `turn` have been taken.
pub fn offers(land: usize, turn: u32) -> [Job; 3] {
    let turn = turn + 1;
    [0, 1, 2].map(|k| Job {
        land,
        seed: (turn * 13 + land as u32 * 101) * 12 + (turn + k) % kinds(land),
    })
}

const NUMBERS: [&str; 11] = [
    "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
];

pub fn work(j: Job, jobs: u32, lay: &Lay) -> Work {
    let mut d = Dice(j.seed.wrapping_mul(7919) ^ 0x5bd1_e995);
    for _ in 0..3 {
        d.roll();
    }
    let rise = 1.0 + 0.1 * standing(jobs) as f64;
    let made = |task, goal: String, hint: &str, pays: f64, asks: String, done| {
        let pays = (pays * rise).round() as u32;
        Work {
            now: Now {
                task,
                goal,
                hint: hint.into(),
            },
            pays,
            worth: (f64::from(pays) * RICHER[j.land]).round() as u32,
            asks,
            done,
        }
    };
    match j.seed % kinds(j.land) {
        0 => {
            let v = d.of(3);
            let (to, name) = match d.of(5) {
                0 => (Spot::Beacon(4), "the far beacon".to_string()),
                1 => (Spot::Beacon(3), "the beacon beyond the rings".to_string()),
                _ => (Spot::Door(v, d.of(6)), VILLAGES[j.land][v].to_string()),
            };
            let far = match (lay.spot(to), lay.stand(post(j.land))) {
                (Some((p, _)), Some(q)) => (p[0] - q[0]).hypot(p[2] - q[2]),
                _ => 600.0,
            };
            // (Roads are not straight.)
            let within = (30.0 + far / 5.5).round();
            let (what, noun) = [(Thing::Parcel, "parcel"), (Thing::Letter, "letter")][d.of(2)];
            made(
                Task::Carry { what, to, within },
                format!("Take the {noun} to {name}"),
                "Before the time is up. Riding is quickest.",
                (16.0 + far / 45.0).min(45.0),
                format!("A {noun} for {name}, within {} seconds", within as u32),
                "Delivered",
            )
        }
        1 => {
            let n = 6 + d.of(4);
            let from = 60.0 + 40.0 * d.of(12) as f64;
            made(
                Task::Lamps { from, n, gap: 45.0 },
                "Light the road's lamps".into(),
                "Pass close by each and it will catch from your lantern.",
                11.0 + 2.0 * n as f64,
                format!("A lamp round: {} lamps along the road", NUMBERS[n]),
                "A lamp round",
            )
        }
        2 => {
            let n = 4 + d.of(4);
            let (what, name) = [
                (Thing::Letter, "letters"),
                (Thing::Bell, "bells"),
                (Thing::Parcel, "parcels"),
            ][d.of(3)];
            let round = Spot::Beacon([0, 3, 5][d.of(3)]);
            made(
                Task::Find {
                    what,
                    n,
                    round,
                    wide: 130.0,
                    up: 0.0,
                    within: None,
                },
                format!("Find the lost {name}"),
                "They shine a little. Look about the marked ground.",
                12.0 + 3.6 * n as f64,
                format!("Lost property: {} {name}", NUMBERS[n]),
                "Lost property",
            )
        }
        _ => {
            let n = 2 + d.of(3);
            let beasts = if j.land == 5 { "reindeer" } else { "sheep" };
            let to = post(j.land);
            made(
                Task::Herd {
                    n,
                    round: Spot::Beacon([0, 5][d.of(2)]),
                    wide: 140.0,
                    to,
                },
                "Bring in the strays".into(),
                &format!(
                    "Go near and they follow your lantern. Lead them to {}.",
                    person(to).name
                ),
                14.0 + 7.0 * n as f64,
                format!("Strays: {} {beasts}, wanted back", NUMBERS[n]),
                "Strays brought in",
            )
        }
    }
}
