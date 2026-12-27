//! The weather: each land has two or three kinds of its own, which come and
//! go while you are in it. Between them the sky is clear, and nothing in the
//! game waits for any of them.

use super::*;

/// One kind of weather a land has.
struct Spell {
    weather: Weather,
    /// The hours it comes at: night, dusk and day.
    at: [bool; 3],
    /// Said the first time it comes, on each visit.
    says: &'static str,
}

const fn spell(weather: Weather, at: [bool; 3], says: &'static str) -> Spell {
    Spell { weather, at, says }
}

const ALWAYS: [bool; 3] = [true; 3];

/// By land, in the order they come round.
const SPELLS: [&[Spell]; 6] = [
    &[
        spell(
            Weather::Mist,
            ALWAYS,
            "Mist is coming up out of the furrows. It never stays for breakfast.",
        ),
        spell(
            Weather::Shower,
            [false, true, true],
            "Rain with the sun still out. Look away from the sun, and up.",
        ),
        spell(
            Weather::Cloudy,
            ALWAYS,
            "Cloud over the Vale. The windmills have been hoping for it.",
        ),
    ],
    &[
        spell(
            Weather::Rain,
            ALWAYS,
            "Rain on the lake. The ducks regard it as an extension.",
        ),
        spell(
            Weather::Fog,
            ALWAYS,
            "Fog off the water. The castle has gone, for now.",
        ),
        spell(
            Weather::Shower,
            [false, true, true],
            "A shower, and the sun behind it.",
        ),
    ],
    &[
        spell(
            Weather::Storm,
            ALWAYS,
            "A storm is coming over the pass. The cows went in some time ago.",
        ),
        spell(
            Weather::Fog,
            ALWAYS,
            "That is not fog. That is a cloud, and you are in it.",
        ),
    ],
    &[
        spell(
            Weather::Gale,
            ALWAYS,
            "Wind off the sea. A sail would go a long way in this.",
        ),
        spell(
            Weather::Shower,
            [false, true, true],
            "A shower blowing through. The washing is out, of course.",
        ),
        spell(
            Weather::Fog,
            [true, true, false],
            "Sea fog. This is what the lighthouse is for.",
        ),
    ],
    &[
        spell(
            Weather::Blossom,
            ALWAYS,
            "The wind has found the cherry trees.",
        ),
        spell(
            Weather::Shower,
            ALWAYS,
            "Rain from a clear sky. They say foxes hold their weddings in it.",
        ),
        spell(
            Weather::Mist,
            ALWAYS,
            "Mist on the lake. The boats seem to be standing on nothing.",
        ),
    ],
    &[
        spell(
            Weather::Snow,
            ALWAYS,
            "Snow. The spruces bow a little lower.",
        ),
        spell(
            Weather::Glitter,
            [false, true, true],
            "The air itself is freezing, and it shines. Look at the sun, a little to one side.",
        ),
        spell(
            Weather::Snow,
            [true, false, false],
            "More snow. It has the whole night.",
        ),
    ],
];

/// How long it is clear before the first and between spells, how long one
/// lasts, and how long it takes to come and to go (seconds).
const FIRST: f64 = 100.0;
const CLEAR: f64 = 150.0;
const LASTS: f64 = 95.0;
const COMES: f64 = 14.0;

pub struct Skies {
    /// Which of the land's spells is on, or next.
    turn: usize,
    left: f64,
    on: bool,
    said: usize,
    /// What the sky is doing, and how much of it there is, 0 to 1.
    pub weather: Weather,
    pub much: f64,
    /// Lightning: how bright just now, when the next is, and thunder still
    /// on its way.
    pub flash: f64,
    strike: f64,
    thunder: Option<f64>,
    /// No flashes, for whoever asks for less motion.
    pub gentle: bool,
    /// Held as it is (for pictures).
    pub held: Option<Weather>,
}

impl Default for Skies {
    fn default() -> Skies {
        Skies {
            turn: 0,
            left: FIRST,
            on: false,
            said: 0,
            weather: Weather::Clear,
            much: 0.0,
            flash: 0.0,
            strike: 4.0,
            thunder: None,
            gentle: false,
            held: None,
        }
    }
}

impl Skies {
    /// The sky of another land, for the same player.
    pub fn afresh(&self) -> Skies {
        Skies {
            gentle: self.gentle,
            ..Skies::default()
        }
    }

    /// Move on `dt` seconds. `fair`: something is going on that wants a clear
    /// view. What there is to say or hear of it goes to `tell`.
    pub fn step(
        &mut self,
        land: usize,
        hour: TimeOfDay,
        fair: bool,
        dt: f64,
        tell: &mut dyn FnMut(String),
    ) {
        if let Some(w) = self.held {
            (self.weather, self.much) = (w, 1.0);
        } else {
            self.come_and_go(land, hour, fair, dt, tell);
        }
        self.storm(dt, tell);
    }

    fn come_and_go(
        &mut self,
        land: usize,
        hour: TimeOfDay,
        fair: bool,
        dt: f64,
        tell: &mut dyn FnMut(String),
    ) {
        let spells = SPELLS[land];
        self.left -= dt;
        if self.on && (self.left <= 0.0 || fair) {
            self.on = false;
            self.turn += 1;
            self.left = CLEAR;
        } else if !self.on && self.left <= 0.0 && !fair && self.much <= 0.0 {
            let hour = match hour {
                TimeOfDay::Night => 0,
                TimeOfDay::Evening => 1,
                TimeOfDay::Day => 2,
            };
            let next = (0..spells.len())
                .map(|k| (self.turn + k) % spells.len())
                .find(|k| spells[*k].at[hour]);
            let Some(k) = next else { return };
            (self.turn, self.on, self.left) = (k, true, LASTS);
            self.weather = spells[k].weather;
            tell(format!("weather:{:?}", self.weather).to_lowercase());
            if self.said & (1 << k) == 0 {
                self.said |= 1 << k;
                let v = serde_json::json!({ "who": null, "text": spells[k].says });
                tell(format!("said:{v}"));
            }
        }
        // (It clears sooner for what wants it.)
        let by = dt / if fair { COMES / 3.0 } else { COMES };
        self.much = (self.much + if self.on { by } else { -by }).clamp(0.0, 1.0);
        if self.much == 0.0 && !self.on {
            self.weather = Weather::Clear;
        }
    }

    fn storm(&mut self, dt: f64, tell: &mut dyn FnMut(String)) {
        self.flash = (self.flash - dt * 2.6).max(0.0);
        if let Some(t) = &mut self.thunder {
            *t -= dt;
            if *t <= 0.0 {
                self.thunder = None;
                tell("sound:thunder".into());
            }
        }
        if self.weather != Weather::Storm || self.much < 0.7 {
            return;
        }
        self.strike -= dt;
        if self.strike <= 0.0 {
            // (As far apart as they feel like, never two at once.)
            let r = (self.left * 7.31).sin().abs();
            self.strike = 8.0 + 9.0 * r;
            self.thunder = Some(0.8 + 3.0 * (1.0 - r));
            if !self.gentle {
                self.flash = 1.0;
            }
        }
    }

    /// How hard it rains, and how hard it blows (metres a second).
    pub fn rain(&self) -> f64 {
        match self.weather {
            Weather::Rain | Weather::Storm => self.much,
            Weather::Shower => 0.6 * self.much,
            _ => 0.0,
        }
    }
    pub fn blows(&self) -> f64 {
        self.much
            * match self.weather {
                Weather::Gale => 13.0,
                Weather::Storm => 9.0,
                Weather::Blossom => 7.0,
                Weather::Snow => 5.0,
                _ => 0.0,
            }
    }
}
