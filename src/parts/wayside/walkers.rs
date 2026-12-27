//! Those who go from village to village along the lanes: one of them with
//! a pony. They stop for whoever stops for them, and tell of what they
//! have passed.

use crate::folk::{self, Own};
use crate::game::{Here, Way};
use crate::gfx::roam::character::{self as body, joints, Doing, Moves};
use crate::gfx::roam::character::{GRANDFATHER, GRANDMOTHER, WOMAN};
use crate::gfx::roam::horse::{self as gait, Stance};
use crate::gfx::roam::math::{add, cross, norm, scale};
use crate::gfx::roam::people::{self, Held};
use crate::gfx::roam::survey::{Place, Plan};
use crate::gfx::roam::wayside::{along, on, FIRST};
use crate::gfx::roam::{Horse, Mesh};
use crate::horse::HorseLook;
use crate::parts::quests::story::Dress;
use crate::parts::villagers::lines;
use crate::parts::Set;
use crate::world::TimeOfDay;
use std::f64::consts::{PI, TAU};

/// How many are on the lanes of a land.
const MOST: usize = 4;
/// Metres a second, and how far they turn back from a lane's ends.
const PACE: f64 = 1.2;
const ENDS: f64 = 44.0;
/// How far behind the pony comes.
const LEAD: f64 = 2.5;

pub struct Walker {
    pub name: &'static str,
    own: Own,
    dress: Dress,
    pub lane: usize,
    along: Vec<f64>,
    /// How far along it they are, and which way they go.
    d: f64,
    way: f64,
    pub at: Place,
    heading: f64,
    speed: f64,
    gait: f64,
    pony: Option<([f64; 3], f64)>,
    /// Seconds left of talking to the lamplighter, and of a wave.
    talk: f64,
    wave: f64,
    again: f64,
    pub said: usize,
}

fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

/// Who is on the way in this land: on its longest lanes, one to each.
pub fn set_out(land: usize, plan: &Plan) -> Vec<Walker> {
    let mut lanes: Vec<(f64, usize, Vec<f64>)> = (plan.lanes.iter().enumerate().skip(FIRST))
        .map(|(k, l)| (k, along(l)))
        .map(|(k, a)| (a[a.len() - 1], k, a))
        .filter(|l| l.0 > 360.0)
        .collect();
    lanes.sort_by(|a, b| b.0.total_cmp(&a.0));
    lanes.truncate(MOST);
    (lanes.into_iter().enumerate())
        .map(|(n, (long, lane, along))| {
            let own = folk::stranger((5000 + land * 100 + n) as u32);
            let she = [WOMAN, GRANDMOTHER].contains(&own.face);
            let old = [GRANDFATHER, GRANDMOTHER].contains(&own.face);
            let first = 30 + n;
            let share = ((land * 5 + n * 3) as f64 * 0.618).fract();
            Walker {
                name: lines::name(land, she, first),
                dress: lines::dress(land, she, old, first),
                own,
                lane,
                along,
                d: ENDS + (long - 2.0 * ENDS) * share,
                way: if n % 2 == 0 { 1.0 } else { -1.0 },
                at: plan.start,
                heading: 0.0,
                speed: PACE,
                gait: 0.0,
                pony: (n == 0).then_some(([0.0; 3], 0.0)),
                talk: 0.0,
                wave: 0.0,
                again: 0.0,
                said: n + land,
            }
        })
        .collect()
}

impl Walker {
    /// A little further on, or waiting for the lamplighter to have done.
    pub fn step(&mut self, here: &Here, plan: &Plan) {
        let dt = here.dt;
        for t in [&mut self.talk, &mut self.wave, &mut self.again] {
            *t = (*t - dt).max(0.0);
        }
        let lane = &plan.lanes[self.lane];
        let long = self.along[self.along.len() - 1];
        let you = here.at();
        let to = [you[0] - self.at[0], you[2] - self.at[2]];
        let away = to[0].hypot(to[1]);
        let slow = here.speed() < 5.0 && matches!(here.way(), Way::Foot | Way::Horse);
        let stop = self.talk > 0.0 || away < 4.2 && slow && (you[1] - self.at[1]).abs() < 3.0;
        let want = if stop { 0.0 } else { PACE };
        self.speed += (want - self.speed) * (1.0 - (-5.0 * dt).exp());
        self.d += self.way * self.speed * dt;
        self.gait += self.speed * dt / (1.25 + 0.27 * self.speed);
        if self.d > long - ENDS {
            self.way = -1.0;
        } else if self.d < ENDS {
            self.way = 1.0;
        }
        // (On the right of the lane, whichever way they go.)
        let (at, h) = on(lane, &self.along, self.d, 1.15 * self.way);
        let ahead = if self.way > 0.0 { h } else { h + PI };
        // Eased, so that they walk round as they turn back.
        let k = 1.0 - (-2.2 * dt).exp();
        if self.at == plan.start || (at[0] - self.at[0]).hypot(at[2] - self.at[2]) > 6.0 {
            self.at = at;
            self.heading = ahead;
        } else {
            self.at = std::array::from_fn(|i| self.at[i] + (at[i] - self.at[i]) * k);
        }
        let face = if stop { to[0].atan2(to[1]) } else { ahead };
        self.heading += wrap(face - self.heading) * (1.0 - (-3.5 * dt).exp());
        self.at = here.grounded(self.at);
        if let Some((p, h)) = &mut self.pony {
            let (sn, c) = ahead.sin_cos();
            let want = [self.at[0] - LEAD * sn, self.at[1], self.at[2] - LEAD * c];
            if (want[0] - p[0]).hypot(want[2] - p[2]) > 9.0 {
                (*p, *h) = (want, ahead);
            }
            *p = std::array::from_fn(|i| p[i] + (want[i] - p[i]) * k);
            *p = here.grounded(*p);
            *h += wrap(ahead - *h) * (1.0 - (-2.0 * dt).exp());
        }
        if away < 11.0 && self.again <= 0.0 && self.talk <= 0.0 {
            (self.again, self.wave) = (60.0, 1.7);
        }
    }

    pub fn speak(&mut self, text: &str) {
        self.talk = 2.4 + 0.045 * text.len() as f64;
        self.wave = 0.0;
        self.said += 1;
    }

    pub fn talks(&self) -> bool {
        self.talk > 1.2
    }

    pub fn draw(&self, here: &Here, set: &mut Set, n: usize) {
        let away = set.away(self.at);
        if away > 170.0 {
            return;
        }
        let time = set.t + n as f32 * 9.7;
        let dark = here.hour() != TimeOfDay::Day;
        let held = match n % 3 {
            _ if dark => Held::Lantern,
            1 => Held::Basket([0.42, 0.13, 0.05]),
            2 => Held::Crook,
            _ => Held::Nothing,
        };
        let doing = match held {
            Held::Lantern => Doing::Lantern,
            Held::Basket(_) => Doing::Basket,
            Held::Crook => Doing::Lantern,
            _ if self.wave > 0.0 => Doing::Wave,
            _ if self.talk > 0.0 => Doing::Talk,
            _ => Doing::Nothing,
        };
        let mut j = joints(&Moves {
            heading: wrap(self.heading) as f32,
            speed: self.speed as f32,
            stride: self.gait.rem_euclid(1.0) as f32,
            doing,
            much: 1.0,
            time,
            ..Moves::default()
        });
        let nod = if self.talk > 0.0 {
            0.07 * (time * 2.6).sin()
        } else {
            0.02 * (time * 0.7).sin()
        };
        let turn = 0.08 * (time * 0.31).sin();
        let [f, u, r] = j.head_axes;
        let f = norm(add(f, add(scale(u, -nod), scale(r, turn))));
        let r = norm(cross(f, u));
        j.head_axes = [f, cross(r, f), r];
        let mut worn = Mesh::default();
        let afar = away > 18.0;
        people::dress(&mut worn, &j, &self.dress, &self.own, held, time, afar);
        if dark && away > 9.0 {
            let grip = add(j.grip[0], [0.0, -0.45, 0.0]);
            people::glint(&mut worn, grip, away as f32 * 0.6, time);
        }
        set.model(&worn, self.at, 0.0, 1.0);
        set.someone(people::figure(self.at, j, &self.dress, &self.own));
        if let Some((at, heading)) = self.pony {
            self.draw_pony(here, set, at, heading, time);
        }
    }

    fn draw_pony(&self, here: &Here, set: &mut Set, at: Place, heading: f64, time: f32) {
        let mut moves = gait::Moves {
            speed: self.speed as f32,
            time,
            ..Default::default()
        };
        let gone = self.d.abs();
        moves.stride = (gone / f64::from(gait::stride(moves.speed))).rem_euclid(1.0) as f32;
        let stance = Stance::new(&moves);
        let (s, c) = heading.sin_cos();
        let high = |k: f64| {
            let g = here.ground(at[0] + k * s, at[2] + k * c);
            g.unwrap_or(at[1])
        };
        let pitch = ((high(1.2) - high(-1.2)) / 2.4).atan() as f32;
        let frame = body::pitched(&body::frame(heading as f32, 0.0), pitch);
        let look = HorseLook {
            coat: 2,
            cloth: [150, 96, 40],
            ..Default::default()
        };
        set.horses.push(Horse {
            at,
            bones: stance.set(&body::matrix(&frame)),
            slots: look.slots(),
        });
        set.shade(at, heading, 0.45, 0.9);
    }
}
