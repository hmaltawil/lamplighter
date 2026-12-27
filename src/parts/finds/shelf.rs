//! The shelf in each land's first village, where what was found is set out
//! for everyone to see; and what the village gives for it.

use super::{glims, Finds, Found, View};
use crate::game::{Here, Way};
use crate::gfx::roam::finds::{self, Find, SHELF, TREASURES};
use crate::gfx::roam::math::add;
use crate::gfx::roam::survey::Place;
use crate::gfx::roam::Mesh;
use crate::rules::making::{CAKE, GUST, KEEPSAKES, NEEDLE, TREASURE};
use crate::rules::Reward;

pub struct Shelf {
    pub at: Place,
    pub village: String,
    heading: f64,
    /// Seconds until the next is set down, while some are still in hand.
    next: Option<f64>,
}

/// What the village gives when so many are on the shelf, and what is said.
/// The last goes with the land's keepsake.
const THANKS: [(usize, Reward, &str); 3] = [
    (
        2,
        Reward {
            items: &[(NEEDLE, 1)],
            ..glims(6, 2)
        },
        "Somebody has left a needle in the place for the next one.",
    ),
    (
        4,
        Reward {
            items: &[(GUST, 1), (CAKE, 1)],
            ..glims(12, 4)
        },
        "People have begun to stop here on their way to the well. There is a cake on the shelf, and it is for you.",
    ),
    (
        TREASURES,
        glims(20, 10),
        "A full shelf. Tonight there are more lights in the windows than there were.",
    ),
];

impl Found {
    /// How many treasures are found and not yet on the shelf.
    pub fn to_set_out(&self) -> usize {
        let both = self.treasures.iter().zip(&self.out);
        both.filter(|(found, out)| **found && !**out).count()
    }
}

impl Finds {
    /// Stand the shelf by the street of the first village.
    pub fn put_up_shelf(&mut self, here: &mut Here) {
        let plan = here.plan();
        self.shelf = plan.villages.first().and_then(|v| {
            let s = v.stands.get(2).or(v.stands.first())?;
            Some(Shelf {
                at: s.at,
                village: v.name.clone(),
                heading: s.heading,
                next: None,
            })
        });
        // (Those who had the keepsake before there was a shelf.)
        if here.pack().has(KEEPSAKES[self.land]) > 0 {
            let found = self.found();
            found.out = found.treasures;
        }
        if let Some(s) = &self.shelf {
            let (sin, cos) = s.heading.sin_cos();
            for by in [-0.55, 0.55] {
                here.solid([s.at[0] + by * cos, s.at[1], s.at[2] - by * sin], 0.42, 1.9);
            }
        }
    }

    /// Set down what they have brought, one after another.
    pub fn set_out(&mut self, here: &mut Here) {
        let due = self.found().to_set_out();
        let Some(s) = self.shelf.as_mut().filter(|_| due > 0) else {
            return;
        };
        let by = here.near(here.grounded(s.at), 2.9) && here.way() == Way::Foot;
        let Some(next) = &mut s.next else {
            let one = if due == 1 { "" } else { ", all of it" };
            if by && here.offer(format!("[E] Set out what you found{one}")) {
                s.next = Some(0.0);
            }
            return;
        };
        *next -= here.dt;
        if *next > 0.0 {
            return;
        }
        s.next = (due > 1).then_some(0.55);
        let land = self.land;
        let f = self.found();
        let Some(k) = (0..TREASURES).find(|&k| f.treasures[k] && !f.out[k]) else {
            return;
        };
        f.out[k] = true;
        let n = f.out.iter().filter(|o| **o).count();
        here.sound(&format!("touch-{}", TREASURE[land][k]));
        here.event(format!("finds:out:{n}"));
        for (i, (_, reward, says)) in THANKS.iter().enumerate().filter(|(_, t)| t.0 == n) {
            // (The key that a full set has always had.)
            let whole = n == TREASURES;
            let key = self.key(
                if whole { "set" } else { "shelf" },
                if whole { 0 } else { i },
            );
            if !here.give_once(&key, reward, "What the shelf brought") {
                continue;
            }
            here.say(None, says);
            here.sound("made");
            if whole {
                here.pack_mut().put(KEEPSAKES[land], 1);
                here.event(format!("finds:set:{}", KEEPSAKES[land]));
                here.sound("treasure");
                here.rejoice();
            }
        }
        here.save();
    }

    pub(super) fn draw_shelf(&self, m: &mut Mesh, v: &View) {
        let Some(s) = self.shelf.as_ref().filter(|s| v.away(s.at) < 160.0) else {
            return;
        };
        let f = &self.kept.lands[self.land];
        let foot = (v.stand)(s.at);
        let yaw = std::f32::consts::PI - s.heading as f32;
        let any = f.out.contains(&true);
        finds::model(Find::Shelf(any)).set(m, foot, yaw, 1.0);
        if v.away(s.at) > 45.0 {
            return;
        }
        let (sin, cos) = yaw.sin_cos();
        for (k, [x, y, z]) in SHELF.into_iter().enumerate().filter(|(k, _)| f.out[*k]) {
            let place = add(foot, [x * cos + z * sin, y, z * cos - x * sin]);
            let what = Find::Treasure(self.land, k);
            let (size, low) = finds::fits(what, 0.44, 0.4);
            finds::model(what).set(m, add(place, [0.0, -low * size, 0.0]), yaw - 0.3, size);
        }
    }
}
