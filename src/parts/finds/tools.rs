//! What is kept at hand, on [Q]: what is used up, and the treasure in each
//! land that can be used again and again.

use super::{Finds, Hidden, CAKE_LASTS, HANDY, NEEDLE_LASTS};
use crate::game::{Here, Way};
use crate::gfx::roam::finds::TREASURES;
use crate::gfx::roam::hoard::CHESTS;
use crate::gfx::roam::survey::Place;
use crate::rules::goods::item;
use crate::rules::making::{CAKE, GUST, NEEDLE, TOOLS};
use crate::rules::Stat;

/// Something looked at through the spyglass.
pub struct Glass {
    pub on: Place,
    eye: Place,
    left: f64,
}

/// How far the spyglass reaches (m), how far to either side, and for how
/// long one looks.
const REACHES: f64 = 480.0;
const EITHER_SIDE: f64 = 0.45;
const LOOKS: f64 = 3.2;
/// How long the bell is answered, and the horse runs on (s).
const ANSWERED: f64 = 40.0;
const RUNS_ON: f64 = 7.0;
/// How much of the lantern the mirror fills, and how fast the fan lifts.
const KEPT_BACK: f64 = 30.0;
const WAVE: f64 = 15.0;

impl Finds {
    pub fn use_hand(&mut self, here: &mut Here) {
        self.kept.needle = (self.kept.needle - here.dt).max(0.0);
        self.ringing = (self.ringing - here.dt).max(0.0);
        for r in &mut self.kept.rest {
            *r = (*r - here.dt).max(0.0);
        }
        self.running = (self.running - here.dt).max(0.0);
        // (As fast as its gallop on a road, whatever it runs on, and none of
        // its breath spent.)
        let (v, gallop) = (here.speed(), here.stat(Stat::Road));
        if self.running > 0.0 && here.way() == Way::Horse && v > 2.0 && v < gallop {
            here.spur(12.0 * here.dt);
        }
        if here.pack().has(&self.kept.hand) == 0 {
            self.next_hand(here);
        }
        let id = self.kept.hand.clone();
        let n = here.pack().has(&id);
        if n == 0 {
            return;
        }
        let more = HANDY.iter().filter(|h| here.pack().has(h) > 0).count() > 1;
        let more = if more { "  [R] next" } else { "" };
        if let Some(k) = TOOLS.iter().position(|t| t.0 == id) {
            self.use_tool(here, k, more);
            return;
        }
        let of = |name: &str| format!("{name} ({n}){more}");
        #[allow(clippy::collapsible_match)]
        match id.as_str() {
            GUST if here.way() != Way::Boat => {
                if here.tool(of("Bottled gust")) && here.take(GUST, 1) {
                    here.lift(30.0);
                    here.gust(1.0);
                    here.sound("gust");
                    here.save();
                }
            }
            NEEDLE if self.kept.needle <= 0.0 => {
                if here.tool(of("Straw needle")) {
                    if self.nearest(here).is_none() {
                        here.say(
                            None,
                            "The needle lies still. This land has no more to show it.",
                        );
                    } else if here.take(NEEDLE, 1) {
                        self.kept.needle = NEEDLE_LASTS;
                        here.sound("note");
                        here.save();
                    }
                }
            }
            CAKE if self.kept.cake <= 0.0 => {
                if here.tool(of("Linden cake")) && here.take(CAKE, 1) {
                    self.kept.cake = CAKE_LASTS;
                    here.say(
                        None,
                        "Honey, and something of the tree. For a while, two of all you gather.",
                    );
                    here.sound("note");
                    here.save();
                }
            }
            _ => {}
        }
    }

    /// The `k`th of the treasures that do something.
    fn use_tool(&mut self, here: &mut Here, k: usize, more: &str) {
        let (id, rests) = TOOLS[k];
        let name = item(id).map_or(id, |i| i.name);
        let rest = self.kept.rest[k];
        let pressed = here.tool(if rest > 0.0 {
            format!("{name}, in {:.0} s{more}", rest.ceil())
        } else {
            format!("{name}{more}")
        });
        if !pressed {
            return;
        }
        if rest > 0.0 {
            here.sound("dull");
            return;
        }
        match self.did(here, id) {
            Ok(()) => {
                self.kept.rest[k] = rests;
                here.sound(&format!("touch-{id}"));
                here.event(format!("finds:used:{id}"));
                here.save();
            }
            Err(why) => {
                here.sound("dull");
                here.say(None, why);
            }
        }
    }

    /// Do what the treasure `id` does, or say why not now.
    fn did(&mut self, here: &mut Here, id: &str) -> Result<(), &'static str> {
        match id {
            "handbell" => {
                self.ringing = ANSWERED;
                self.look = 0.0;
            }
            "mirror" => {
                if here.light() >= here.stat(Stat::Light) - 1.0 {
                    return Err("The lantern is full. The mirror keeps what it has.");
                }
                here.dim(-KEPT_BACK);
            }
            "alphorn" => {
                if self.spark.is_some() {
                    return Err(
                        "One is about already. Blow it now and you would only frighten it.",
                    );
                }
                if !matches!(here.way(), Way::Foot | Way::Horse) || here.carrying() {
                    return Err("It wants both hands, and firm ground.");
                }
                if here.havens().iter().any(|v| here.away(*v) < 70.0) {
                    return Err(
                        "Not among the houses. Sparks keep away from other people's lamps.",
                    );
                }
                self.stray = 2.5;
            }
            "spyglass" => return self.look_for(here),
            "fan" => {
                if here.way() == Way::Boat {
                    here.spur(5.0);
                } else {
                    here.lift(WAVE);
                }
            }
            "sledgebell" => {
                if here.way() != Way::Horse {
                    return Err("It is the horse that remembers it. Ring it in the saddle.");
                }
                self.running = RUNS_ON;
                here.spur(4.0);
            }
            _ => {}
        }
        Ok(())
    }

    /// Find something hidden the way they look: it is on the map from then.
    fn look_for(&mut self, here: &mut Here) -> Result<(), &'static str> {
        let plan = here.plan();
        let (you, looking) = (here.at(), here.looking());
        let aside = |p: Place| {
            let by = (p[0] - you[0]).atan2(p[2] - you[2]) - looking;
            by.sin().atan2(by.cos()).abs()
        };
        let found = &self.kept.lands[self.land];
        let number = |what: Hidden| match what {
            Hidden::Chest(k) => Some(k),
            Hidden::Treasure(k) => Some(CHESTS + k),
            Hidden::Mark(_) => None,
        };
        let new = super::hidden(found, &plan.hoard)
            .filter_map(|(what, at)| Some((number(what)?, at)))
            .filter(|(k, at)| {
                !found.seen.contains(k) && here.away(*at) < REACHES && aside(*at) < EITHER_SIDE
            })
            .min_by(|a, b| here.away(a.1).total_cmp(&here.away(b.1)));
        let Some((k, at)) = new else {
            return Err("Hills, and more hills. Nothing new to see that way.");
        };
        debug_assert!(k < CHESTS + TREASURES);
        self.found().seen.push(k);
        // From this side of it, a little above, and clear of the trees.
        let on = if at[1] > here.grounded(at)[1] + 4.0 {
            at
        } else {
            let g = here.grounded(at);
            [g[0], g[1].max(at[1]) + 0.6, g[2]]
        };
        let towards = (you[0] - at[0]).atan2(you[2] - at[2]);
        let from = |by: f64, off: f64| {
            let (s, c) = (towards + by).sin_cos();
            let q = here.grounded([at[0] + off * s, at[1], at[2] + off * c]);
            [q[0], (q[1] + 2.4).max(on[1] + 1.4), q[2]]
        };
        let clear = |eye: &Place| {
            (1..12).all(|i| {
                let k = f64::from(i) / 12.0;
                let p = [0, 1, 2].map(|j| eye[j] + (on[j] - eye[j]) * k);
                // (And a little to either side, not to peer round a corner.)
                let (s, c) = (eye[0] - on[0]).atan2(eye[2] - on[2]).sin_cos();
                let wide = [-0.9, 0.0, 0.9].map(|by| [p[0] + by * c, p[1], p[2] - by * s]);
                !wide.into_iter().any(|q| here.wall(q)) && here.grounded(p)[1] < p[1]
            }) && !here.blocked(*eye)
        };
        let tries = [0.0, 0.5, -0.5, 1.0, -1.0, 1.7, -1.7, 2.6];
        let eye = tries.map(|by| from(by, 8.0)).into_iter().find(clear);
        self.glass = Some(Glass {
            on,
            eye: eye.unwrap_or_else(|| from(0.0, 7.0)),
            left: LOOKS,
        });
        Ok(())
    }

    /// While the spyglass is up, that is what is seen.
    pub fn look_through(&mut self, here: &mut Here) {
        let Some(g) = &mut self.glass else { return };
        g.left -= here.dt;
        if g.left <= 0.0 {
            self.glass = None;
            return;
        }
        here.hold();
        // (Nobody holds one quite still.)
        let t = here.clock();
        let sway = [0.10 * (t * 1.3).sin(), 0.07 * (t * 1.9).sin()];
        let on = [g.on[0] + sway[0], g.on[1] + sway[1], g.on[2]];
        here.watch(g.eye, on);
    }
}
