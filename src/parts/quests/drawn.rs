//! What is seen of the quests: people, what they have lost, the lamps along
//! the road and the First Lamp.

use super::story::{person, Beast, Hat, Task, Thing, Who};
use super::{wrap, Quests};
use crate::folk;
use crate::game::Here;
use crate::gfx::roam::character::{joints, Moves};
use crate::gfx::roam::guides;
use crate::gfx::roam::math::{add, cross, norm, scale};
use crate::gfx::roam::people::{self, Held};
use crate::gfx::roam::survey::Place;
use crate::gfx::roam::Mesh;
use crate::parts::Set;

/// How far off things are still drawn (m).
const SEEN: f64 = 250.0;

fn held(who: Who) -> Held {
    match who {
        Who::Hen | Who::Joss | Who::Greta | Who::Dina | Who::Sumi | Who::Tock => Held::Lantern,
        Who::Wren | Who::Sigrun | Who::Lio => Held::Lantern,
        Who::Kenji => Held::Broom,
        Who::Tobb | Who::Aslak => Held::Crook,
        Who::Brannoch | Who::Ansel => Held::Hammer,
        Who::Ida | Who::Paolo => Held::Brush,
        _ => Held::Nothing,
    }
}

fn up(p: Place, by: f64) -> Place {
    [p[0], p[1] + by, p[2]]
}

impl Quests {
    pub(super) fn paint(&self, here: &Here, set: &mut Set) {
        self.paint_people(here, set);
        self.paint_things(here, set);
        let t = set.t;
        for (at, lit) in &self.lamps {
            if set.away(*at) < SEEN {
                let p = set.rel(*at);
                people::lamp(&mut set.mesh, p, here.land(), *lit, t);
            }
        }
        // (The First Lamp is meant to be seen from afar.)
        if let Some(at) = self.lay.as_ref().and_then(|l| l.first) {
            if set.away(at) < 1500.0 {
                let [whole, lit] = self.first;
                let p = set.rel(at);
                people::first_lamp(&mut set.mesh, p, whole, lit, t);
            }
        }
    }

    fn paint_people(&self, here: &Here, set: &mut Set) {
        let speaker = self.talk.as_ref().and_then(|t| t.who);
        for (k, f) in self.folk.iter().enumerate() {
            let away = set.away(f.at);
            if away > 140.0 || !f.placed || !self.is_here(f.who) {
                continue;
            }
            let p = person(f.who);
            let own = set.t + k as f32 * 13.7;
            let speaks = speaker == Some(f.who);
            let wave = 0.32 + 0.28 * (own * 1.7).sin() * (own * 0.63).cos();
            let mut j = joints(&Moves {
                heading: wrap(f.heading) as f32,
                speed: f.speed as f32,
                stride: f.gait.rem_euclid(1.0) as f32,
                time: own,
                reach: f.talk * wave,
                lean: 0.012 * (own * 0.5).sin(),
                ..Moves::default()
            });
            // The head moves as they speak.
            let nod = f.talk * 0.07 * (own * 2.6).sin() + 0.02 * (own * 0.7).sin();
            let turn = f.talk * 0.10 * (own * 1.1).sin() + 0.05 * (own * 0.31).sin();
            let [hf, hu, hr] = j.head_axes;
            let hf = norm(add(hf, add(scale(hu, -nod), scale(hr, turn))));
            let hr = norm(cross(hf, hu));
            j.head_axes = [hf, cross(hr, hf), hr];
            let mut worn = Mesh::default();
            let looks = folk::someone(p.name);
            people::dress(
                &mut worn,
                &j,
                &p.dress,
                &looks,
                if f.coming.is_some() {
                    Held::Lantern
                } else {
                    held(f.who)
                },
                own,
                away > 28.0,
            );
            set.model(&worn, f.at, 0.0, 1.0);
            // (A string of lights, from far off.)
            if f.coming.is_some() && away > 9.0 {
                let j = joints(&Moves {
                    heading: wrap(f.heading) as f32,
                    ..Moves::default()
                });
                let at = add(set.rel(f.at), add(j.grip[0], [0.0, -0.45, 0.0]));
                people::glint(&mut set.mesh, at, away as f32 * 0.6, own);
            }
            if let (Some(main), false) = (self.news(here, f.who), speaks) {
                let hat = match p.dress.hat {
                    Hat::Brim(h) => 0.4 * h,
                    _ => 0.0,
                };
                let over = f64::from(2.12 * p.dress.tall + hat);
                let (at, t) = (set.rel(up(f.at, over)), set.t);
                people::beckon(&mut set.mesh, at, main, t);
            }
            set.someone(people::figure(f.at, j, &p.dress, &looks));
        }
    }

    fn paint_things(&self, here: &Here, set: &mut Set) {
        let t = set.t;
        let followed = self.followed().map(|o| &o.id);
        for s in &self.stages {
            let Some(on) = self.log.on(&s.id).filter(|o| o.step == s.step) else {
                continue;
            };
            let Some(now) = self.now(on) else { continue };
            // Things of what is followed are marked from further off.
            let mine = followed == Some(&s.id);
            let seen = if mine { 420.0 } else { SEEN };
            match now.task {
                Task::Find { what, up: high, .. } if s.going || s.left.is_none() => {
                    for (i, p) in s.puts.iter().enumerate() {
                        let away = set.away(p.at);
                        if on.got >> i & 1 == 1 || !p.firm || away > seen {
                            continue;
                        }
                        let bob = if p.afloat {
                            0.06 * (here.clock() * 1.2 + i as f64).sin()
                        } else {
                            0.0
                        };
                        if away < SEEN {
                            let at = set.rel(up(p.at, high + bob));
                            people::thing(&mut set.mesh, what, at, i as f32 * 1.9, t);
                        }
                        if mine && away > 14.0 {
                            let at = set.rel(up(p.at, high + 1.2));
                            people::glint(&mut set.mesh, at, away as f32, t + i as f32);
                        }
                    }
                }
                Task::Listen { what, .. } => {
                    for (i, p) in s.puts.iter().enumerate() {
                        // (Not to be found by looking.)
                        if on.got >> i & 1 == 0 && p.firm && set.away(p.at) < 13.0 {
                            let at = set.rel(p.at);
                            people::thing(&mut set.mesh, what, at, i as f32 * 1.9, t);
                        }
                    }
                    for (i, since) in &s.heard.rings {
                        let p = s.puts[*i].at;
                        if on.got >> i & 1 == 0 && set.away(p) < 34.0 {
                            let at = set.rel(p);
                            let age = (here.clock() - since) as f32;
                            guides::sounding(&mut set.mesh, at, age);
                        }
                    }
                }
                Task::Follow { beast, deed, .. } => {
                    let Some(g) = &s.guide else { continue };
                    let fly = if g.along < 1.0 { 1.0 } else { 0.0 };
                    let (at, turn) = (set.rel(g.at), g.heading as f32);
                    let last = s.puts[s.puts.len() - 1].at;
                    match beast {
                        Beast::Jackdaw => {
                            let home = g.perch + 1 >= s.puts.len() && g.along >= 1.0;
                            // (Beside its nest, and not in it.)
                            let at = if home { add(at, [0.8, 0.0, 0.3]) } else { at };
                            guides::jackdaw(&mut set.mesh, at, turn, fly, !home, t);
                            if !deed.is_empty() && set.away(last) < 90.0 {
                                let at = set.rel(last);
                                guides::nest(&mut set.mesh, at, true, t);
                            }
                        }
                        Beast::Moth => {
                            let glow = if g.out { 0.0 } else { 1.0 };
                            guides::moth(&mut set.mesh, at, turn, fly, glow, t);
                            if fly == 0.0 {
                                let at = add(at, [0.25, 0.0, 0.1]);
                                people::thing(&mut set.mesh, Thing::Cocoon, at, 0.0, t);
                            }
                        }
                    }
                    if mine && set.away(g.at) > 16.0 {
                        let (p, away) = (set.rel(up(g.at, 1.0)), set.away(g.at) as f32);
                        people::glint(&mut set.mesh, p, away * 0.7, t);
                    }
                }
                Task::Walk { .. } if s.puts[0].firm => self.ring(set, s.puts[0].at, s.reach),
                Task::Signal { boats, .. } if s.puts[0].firm => {
                    let p = s.puts[0].at;
                    if !s.signals.busy() {
                        self.ring(set, p, s.reach);
                    }
                    let n = on.got.count_ones() as usize;
                    let sea = s.signals.boats.get(n.min(boats.len() - 1));
                    let turn = sea.map_or(0.0, |b| (b[0] - p[0]).atan2(b[2] - p[2]));
                    // In hand it stands where they stand.
                    let at = if s.signals.busy() {
                        let (you, a) = (here.at(), turn);
                        let (s, c) = a.sin_cos();
                        [
                            you[0] + 0.7 * s + 0.8 * c,
                            you[1],
                            you[2] + 0.7 * c - 0.8 * s,
                        ]
                    } else {
                        p
                    };
                    let at = set.rel(at);
                    guides::shutter(&mut set.mesh, at, turn as f32, s.signals.lit());
                    for (k, b) in s.signals.boats.iter().enumerate() {
                        let at = set.rel(*b);
                        let lit = s.signals.shows == Some(k);
                        guides::boat(&mut set.mesh, at, k, turn as f32, lit, t);
                    }
                }
                Task::Do(..) if s.puts[0].firm => self.ring(set, s.puts[0].at, s.reach),
                Task::Carry { .. } if s.going => self.ring(set, s.puts[0].at, s.reach),
                Task::Herd { .. } => {
                    for (i, w) in s.strays.iter().enumerate() {
                        let away = set.away(w.at);
                        if on.got >> i & 1 == 1 || away > seen {
                            continue;
                        }
                        let at = set.rel(w.at);
                        let turn = w.heading as f32;
                        people::stray(&mut set.mesh, at, here.land(), turn, w.gait as f32);
                        if mine && !w.with_you {
                            let at = set.rel(up(w.at, 1.9));
                            people::glint(&mut set.mesh, at, away as f32, t);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn ring(&self, set: &mut Set, at: Place, reach: f64) {
        let (away, t) = (set.away(at) as f32, set.t);
        let p = set.rel(at);
        people::here(&mut set.mesh, p, reach as f32, away, t);
    }
}
