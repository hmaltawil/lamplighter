//! Pim Ferrow, who carries the night post, and goes the way of every trial
//! at the pace of the next medal there is to be had: to be ridden, flown,
//! rowed and run against. (Nobody bumps into Pim: they keep to one side.)

use super::dark::{ease, wrap};
use super::pace::Pace;
use super::trials::{By, Course};
use crate::gfx::roam::character::{self as body, Dress, Seat};
use crate::gfx::roam::horse::{self as gait, Stance};
use crate::gfx::roam::{colour, Horse, Mesh};
use crate::horse::HorseLook;
use crate::parts::{Person, Set};

pub const NAME: &str = "Pim Ferrow";

/// What Pim has to say to someone who came in with no medal, with each of
/// the four, and to one who has them all and still runs.
pub const WORDS: [&str; 6] = [
    "You went the pretty way round. Nothing wrong with the pretty way.",
    "Bronze. I had one of those for years before anybody asked to see it.",
    "Silver. Well now. I shall have to start getting up earlier.",
    "Gold. I was not waiting for you there, whatever they tell you.",
    "That was my own time, and now it is yours. I shall say I let you.",
    "Still at it? Good. The post never got quicker by itself.",
];

pub struct Rival {
    pub pace: Pace,
    /// As last drawn, so that turns are leant into.
    heading: f64,
    lean: f64,
}

impl Rival {
    pub fn new(c: &Course, time: f64) -> Rival {
        Rival {
            pace: Pace::new(c, time),
            heading: c.heading,
            lean: 0.0,
        }
    }

    /// Drawn as they go.
    pub fn draw(
        &mut self,
        set: &mut Set,
        t: f64,
        ground: &dyn Fn(f64, f64) -> f64,
        boat: &body::Boat,
    ) {
        let (at, way, pace) = self.pace.place(t, ground);
        // (Set down with the rest of the frame: about 60 of them a second.)
        let dt: f64 = 1.0 / 60.0;
        let was = self.heading;
        self.heading = wrap(was + wrap(way - was) * (1.0 - (-7.0 * dt).exp()));
        let turning = wrap(self.heading - was) / dt;
        let most: f64 = if self.pace.by == By::Glider {
            0.6
        } else {
            0.25
        };
        self.lean = ease(self.lean, (0.45 * turning).clamp(-most, most), 4.0, dt);
        if set.away(at) > 240.0 {
            return;
        }
        let dress = clothes();
        let heading = self.heading as f32;
        let time = set.t + 11.0;
        let gone = self.pace.gone(t).0;
        let mut m = Mesh::default();
        let mut on = body::Moves {
            heading,
            lean: self.lean as f32,
            time,
            ..Default::default()
        };
        match self.pace.by {
            By::Foot => {
                on.speed = pace as f32;
                on.stride = (gone / 2.9).rem_euclid(1.0) as f32;
            }
            By::Glider => {
                on.glide = 1.0;
                body::glider(&mut m, &on, &dress);
            }
            By::Boat => {
                on.sit = 1.0;
                let mut f = body::frame(heading, on.lean + 0.03 * (time * 1.3).sin());
                f.pos = [0.0, -0.05, 0.0];
                boat.paint(&mut m, &f);
            }
            By::Horse => {
                let mut gallop = gait::Moves {
                    speed: pace as f32,
                    time,
                    ..Default::default()
                };
                gallop.stride =
                    (gone / f64::from(gait::stride(gallop.speed))).rem_euclid(1.0) as f32;
                let stance = Stance::new(&gallop);
                let (a, b) = (at, 3.0);
                let (s, c) = self.heading.sin_cos();
                let rise = ground(a[0] + b * s, a[2] + b * c) - ground(a[0] - b * s, a[2] - b * c);
                let pitch = (rise / (2.0 * b)).atan() as f32;
                let frame = body::pitched(&body::frame(heading, on.lean), pitch);
                on.ride = 1.0;
                on.seat = Seat::on(&stance, &gallop, pitch);
                let look = HorseLook {
                    coat: 4,
                    cloth: [132, 36, 34],
                    ..Default::default()
                };
                set.horses.push(Horse {
                    at,
                    bones: stance.set(&body::matrix(&frame)),
                    slots: look.slots(),
                });
                let j = body::joints(&on);
                body::reins(&mut m, &frame, &stance, Some(j.grip), colour(look.tack));
                let hook = body::crook(&frame, &stance);
                body::lantern(&mut m, hook, [0.0; 3], 0.8, &dress);
            }
        }
        if matches!(self.pace.by, By::Foot | By::Glider) {
            let j = body::joints(&on);
            let hook = body::lantern_hook(&j, &on);
            body::lantern(&mut m, hook, [0.0; 3], 0.8, &dress);
        }
        set.model(&m, at, 0.0, 1.0);
        set.person(&Person {
            at,
            moves: on,
            dress: &dress,
            hat: true,
        });
    }
}

/// The post's red, and a hat that has been rained on.
pub fn clothes() -> Dress {
    Dress {
        cape: colour([150, 40, 36]),
        tunic: colour([150, 40, 36]),
        shirt: colour([214, 204, 180]),
        trousers: colour([52, 50, 62]),
        trim: colour([224, 176, 84]),
        scarf: Some(colour([226, 206, 150])),
        hat: colour([70, 52, 46]),
        band: colour([224, 176, 84]),
        hair: colour([150, 78, 34]),
        ..Default::default()
    }
}
