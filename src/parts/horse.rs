//! The horse as someone to know: its name, what it likes to eat, and how
//! far it trusts the lamplighter, which grows as they go about together.
//! How it moves is `game/ride.rs`.

use super::Part;
use crate::game::{Here, Way};
use crate::gfx::roam::colour;
use crate::horse::COATS;
use crate::rules::item;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// The trust each step of it takes, the first being how they start.
const STEPS: [f64; 5] = [0.0, 14.0, 45.0, 100.0, 190.0];

/// What it eats, what it likes best first, how much it thinks of it, and
/// the colour of a mouthful.
const TREATS: [(&str, f64, [u8; 3]); 6] = [
    ("cake", 14.0, [196, 150, 84]),
    ("apple", 6.0, [168, 52, 34]),
    ("petal", 5.0, [236, 176, 190]),
    ("blossom", 5.0, [226, 214, 140]),
    ("reed", 3.0, [126, 150, 78]),
    ("straw", 3.0, [220, 182, 88]),
];

const PAT: f64 = 2.0;
/// Seconds before stroking it again is anything new, and before it has room
/// for another mouthful once it has had [`FULL`] of them.
const AGAIN: f64 = 75.0;
const DIGESTS: f64 = 100.0;
const FULL: f64 = 3.0;
/// Metres ridden together for each bit of trust, and what a beacon lit with
/// it standing by is worth.
const TOGETHER: f64 = 450.0;
const BY_A_BEACON: f64 = 3.0;

/// The longest name it can have.
const NAME: usize = 16;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    name: String,
    trust: f64,
    /// Metres ridden, for the page.
    ridden: f64,
    met: bool,
}

#[derive(Default)]
pub struct Horse {
    kept: Kept,
    /// Seconds until stroking it counts again, and how full it is.
    stroked: f64,
    full: f64,
    /// Metres ridden since they were last put down.
    since: f64,
}

/// Which step of trust that much of it is.
fn step_of(trust: f64) -> usize {
    STEPS.iter().rposition(|s| trust >= *s).unwrap_or(0)
}

/// A name as it is kept: letters and what goes between them, not too long.
fn tidy(name: &str) -> String {
    let name: String = name
        .chars()
        .filter(|c| c.is_alphabetic() || " '’-.".contains(*c))
        .collect();
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    name.chars()
        .take(NAME)
        .collect::<String>()
        .trim()
        .to_string()
}

impl Horse {
    fn called(&self) -> &str {
        if self.kept.name.is_empty() {
            "the horse"
        } else {
            &self.kept.name
        }
    }

    fn trusts(&mut self, here: &mut Here, more: f64) {
        let was = step_of(self.kept.trust);
        self.kept.trust = (self.kept.trust + more).min(STEPS[4] + 60.0);
        let now = step_of(self.kept.trust);
        if now > was {
            here.event(format!("horse:trust:{now}"));
            here.sound("made");
            here.save();
        }
        here.trusted(now as u8);
    }

    /// What there is in the bag for it: what it likes best, but nothing
    /// they may want for something else before what is plentiful.
    fn treat(here: &Here) -> Option<(&'static str, f64, [u8; 3])> {
        TREATS
            .into_iter()
            .skip(1)
            .find(|t| here.pack().has(t.0) > 0)
    }

    fn feed(&mut self, here: &mut Here, treat: (&str, f64, [u8; 3])) {
        if !here.take(treat.0, 1) {
            return;
        }
        here.fuss(Some(colour(treat.2)));
        self.full += 1.0;
        self.trusts(here, treat.1);
        here.save();
    }
}

impl Part for Horse {
    fn id(&self) -> &'static str {
        "horse"
    }

    fn load(&mut self, kept: Value) {
        self.kept = serde_json::from_value(kept).unwrap_or_default();
        self.kept.name = tidy(&self.kept.name);
        if !(self.kept.trust.is_finite() && self.kept.trust >= 0.0) {
            self.kept.trust = 0.0;
        }
    }

    fn save(&self) -> Value {
        serde_json::to_value(&self.kept).unwrap_or_default()
    }

    fn arrive(&mut self, here: &mut Here) {
        here.trusted(step_of(self.kept.trust) as u8);
    }

    fn step(&mut self, here: &mut Here) {
        self.stroked = (self.stroked - here.dt).max(0.0);
        self.full = (self.full - here.dt / DIGESTS).max(0.0);
        if here.way() == Way::Horse {
            self.since += here.speed() * here.dt;
            if self.since > TOGETHER {
                self.kept.ridden += self.since;
                self.since = 0.0;
                self.trusts(here, 1.0);
            }
            return;
        }
        if here.pressing().is_some() || here.fussing() || !here.by_horse() {
            return;
        }
        let name = self.called().to_string();
        let treat = Self::treat(here).filter(|_| self.full + 1.0 <= FULL);
        if let Some(t) = treat {
            let what = item(t.0).map_or(String::new(), |i| i.name.to_lowercase());
            let some = if t.0 == "apple" { "an apple" } else { &what };
            if here.offer(format!("[E] Give {name} {some}, [F] ride")) {
                self.feed(here, t);
            }
        } else if here.offer(format!("[E] Stroke {name}, [F] ride")) {
            here.fuss(None);
            if self.stroked <= 0.0 {
                self.stroked = AGAIN;
                self.trusts(here, PAT);
                here.save();
            }
        } else {
            return;
        }
        if here.fussing() && !self.kept.met {
            self.kept.met = true;
            here.event("horse:met");
        }
    }

    fn heard(&mut self, here: &mut Here, event: &str) {
        if event.starts_with("lit:") && here.horse_away() < 60.0 {
            self.trusts(here, BY_A_BEACON);
        }
    }

    /// `{ "book": true }` for its page, `{ "name": "..." }` to name it, and
    /// `{ "feed": id }`.
    fn does(&mut self, here: &mut Here, what: &Value) -> Result<Value, String> {
        if let Some(name) = what["name"].as_str() {
            self.kept.name = tidy(name);
            here.save();
        } else if let Some(id) = what["feed"].as_str() {
            let treat = TREATS.into_iter().find(|t| t.0 == id);
            let treat = treat.ok_or("It would not eat that.")?;
            if here.way() != Way::Foot || !here.by_horse() {
                return Err("Stand by its head first.".into());
            }
            if self.full + 1.0 > FULL {
                return Err("It has had enough for now.".into());
            }
            if here.pack().has(id) == 0 {
                return Err("There is none in the bag.".into());
            }
            self.feed(here, treat);
        }
        let step = step_of(self.kept.trust);
        let (from, to) = (STEPS[step], STEPS.get(step + 1));
        let coat = here.horse().coat % COATS.len();
        Ok(json!({
            "name": self.kept.name,
            "coat": COATS[coat].name,
            "trust": step,
            "on": to.map_or(1.0, |to| (self.kept.trust - from) / (to - from)),
            "ridden": self.kept.ridden + self.since,
            "near": here.way() == Way::Foot && here.by_horse(),
            "full": self.full + 1.0 > FULL,
            "eats": TREATS.map(|t| t.0),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trust_grows_a_step_at_a_time() {
        assert_eq!(step_of(0.0), 0);
        assert_eq!(step_of(13.9), 0);
        assert_eq!(step_of(14.0), 1);
        assert_eq!(step_of(1e6), 4);
    }

    #[test]
    fn names_are_kept_short_and_plain() {
        assert_eq!(tidy("  Old   Ember "), "Old Ember");
        assert_eq!(tidy("<b>Zoë</b>"), "bZoëb");
        assert_eq!(tidy("O'Malley-Smith the Third of That Name").len(), 16);
        assert_eq!(tidy("123"), "");
    }

    #[test]
    fn it_eats_things_there_are() {
        for (id, ..) in TREATS {
            assert!(item(id).is_some(), "{id}");
        }
    }
}
