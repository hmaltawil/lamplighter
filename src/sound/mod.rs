//! What there is to hear. The land: VeloForge's birds, wind and water
//! (`mix.rs`, `calls.rs`), with fires and villages (`near.rs`). The music:
//! a tune for each land by night and by day (`scores.rs`), and a band to
//! play it (`music.rs`) on instruments of its own (`voices.rs`).
//!
//! `cargo run --release -p lamplighter-listen` writes it all to be listened
//! to.

mod calls;
mod mix;
mod music;
mod near;
mod scores;
mod voices;

pub use calls::Caller;
pub use mix::Sounds;
pub use music::{Band, Mood};
pub use voices::Voice;

use mix::{Heard, Mixer, Shore, BLOCK};

pub struct Ears {
    mixer: Mixer,
    heard: Heard,
}

impl Ears {
    pub fn new(land: usize, sounds: &'static Sounds) -> Ears {
        Ears {
            mixer: Mixer::new(7 + land as u32),
            heard: Heard {
                wind: 0.4,
                land: 0.9,
                riding: true,
                speed: 0.0,
                sounds,
                hour: 2,
                rain: false,
                blow: 0.0,
                water: None,
                village: 0.0,
                land_no: land,
                fire: (0.0, 0.0),
            },
        }
    }

    /// What there is to hear: the speed, the hour (0 day to 2 night), how
    /// near the water is (-1 lake to 1 sea, 0 none) and on which side, how
    /// far into a village, and how near a fire is and on which side; then
    /// two for the music, how hard it rains (0 to 1) and how hard it blows.
    pub fn hear(&mut self, now: &[f32]) {
        let &[speed, hour, water, side, village, fire, fire_side, ..] = now else {
            return;
        };
        let h = &mut self.heard;
        h.speed = speed;
        h.hour = hour as usize;
        let shore = if water < 0.0 { Shore::Lake } else { Shore::Sea };
        h.water = (water != 0.0).then_some((shore, water.abs(), side));
        h.village = village;
        h.fire = (fire, fire_side);
        if let &[rain, blow] = &now[now.len().min(9)..] {
            h.rain = rain > 0.3;
            h.blow = blow;
            h.wind = 0.4 + 0.03 * blow;
        }
    }

    /// The next `blocks` hundredths of a second, left and right by turns.
    pub fn mix(&mut self, blocks: usize) -> Vec<f32> {
        fill(blocks, |out| self.mixer.block(Some(&self.heard), out))
    }
}

/// So many blocks of whatever `next` makes.
pub fn fill(blocks: usize, mut next: impl FnMut(&mut [[f32; 2]; BLOCK])) -> Vec<f32> {
    let mut all = Vec::with_capacity(blocks * BLOCK * 2);
    for _ in 0..blocks {
        let mut out = [[0.0f32; 2]; BLOCK];
        next(&mut out);
        all.extend(out.as_flattened());
    }
    all
}
