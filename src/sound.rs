//! What the land sounds like: VeloForge's birds, wind, water and bike
//! (`src/sound`), mixed for someone who may be on foot or in the air.

mod calls;
mod mix;
mod recorded;

pub use calls::Caller;
pub use mix::Sounds;

use crate::route::Scenery;
use mix::{Heard, Mixer, Moment, Shore, BLOCK};

pub struct Ears {
    mixer: Mixer,
    heard: Heard,
}

impl Ears {
    pub fn new(scenery: Scenery) -> Ears {
        Ears {
            mixer: Mixer::new(7),
            heard: Heard {
                bike: 0.0,
                chain: 0.0,
                wind: 0.4,
                land: 0.9,
                chain_sound: mix::ChainSound::Soft,
                tyre_sound: mix::TyreSound::Soft,
                riding: true,
                speed: 0.0,
                cadence: 0.0,
                effort: 0.0,
                draft: 0.0,
                sounds: &scenery.spec().sounds,
                hour: 2,
                rain: false,
                blow: 0.0,
                water: None,
            },
        }
    }

    /// What there is to hear: `now` is speed, whether on the bike, the
    /// pedals' turns a minute, the hour (0 day to 2 night), and how near the
    /// water is (-1 lake to 1 sea, 0 none).
    pub fn hear(&mut self, now: &[f32]) {
        let &[speed, bike, cadence, hour, water, rain, blow] = now else {
            return;
        };
        let h = &mut self.heard;
        h.speed = speed;
        h.bike = 0.7 * bike;
        h.chain = 0.5 * bike;
        h.cadence = cadence;
        h.effort = if cadence > 0.0 { 0.8 } else { 0.0 };
        h.rain = rain > 0.3;
        h.blow = blow;
        h.wind = 0.4 + 0.03 * blow;
        h.hour = hour as usize;
        h.water = (water != 0.0).then_some((
            if water < 0.0 { Shore::Lake } else { Shore::Sea },
            water.abs(),
            0.0,
        ));
    }

    pub fn chime(&mut self) {
        self.mixer.moment(Moment::Gate);
    }

    /// The next `blocks` hundredths of a second, left and right by turns.
    pub fn mix(&mut self, blocks: usize) -> Vec<f32> {
        let mut all = Vec::with_capacity(blocks * BLOCK * 2);
        for _ in 0..blocks {
            let mut out = [[0.0f32; 2]; BLOCK];
            self.mixer.block(Some(&self.heard), &mut out);
            all.extend(out.as_flattened());
        }
        all
    }
}
