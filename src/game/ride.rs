//! The horse: riding it, what it does left to itself, and those who pass by
//! on theirs.

use super::*;
use crate::gfx::roam::horse::{self as gait, Stance};
use crate::gfx::roam::Horse;
use crate::parts::Person;

/// How near the horse is got on from (m).
const BESIDE: f64 = 3.4;
/// How far ahead of its rider the horse's chest is: what is in the way stops
/// that.
const CHEST: f64 = 0.75;
/// How tall a rider is on its back: it stops at a roof lower than this.
const ASTRIDE: f64 = 2.45;
/// Water it stands in, and water too deep for it.
const WADES: f64 = 0.3;
const DEEP: f64 = 0.8;
/// How fast it must go to stay on top of water, if it can at all (m/s).
const SPLASHES: f64 = 8.0;
/// Left farther behind than this, it comes to a whistle from close by.
const CALL: f64 = 60.0;
/// The share of its breath it wants back before it gallops again.
const RESTED: f64 = 0.35;

fn along(a: f64) -> [f64; 2] {
    [a.sin(), a.cos()]
}

impl Game {
    /// Its stride goes on, and is heard.
    fn tread(&mut self, dt: f64) {
        let feet = self.steed.tread(dt);
        if feet == 0 {
            return;
        }
        let at = self.steed.at;
        let road = if self.riding() {
            self.road
        } else {
            self.find_road(at[0], at[2])
        };
        let on = self.surface_at(at, &road);
        let away = far(self.you.at, self.steed.at);
        let loud = (0.4 + 0.6 * (self.steed.speed.abs() / 12.0).min(1.0)) / (1.0 + away / 9.0);
        let loud = (loud * 9.0).round() as u32;
        if loud > 0 {
            for _ in 0..feet {
                self.say(format!("sound:hoof-{on}-{loud}"));
            }
        }
    }

    pub(super) fn riding(&self) -> bool {
        self.you.way == Way::Horse
    }

    /// Something at `from` frightens the horse: under a rider it shies away
    /// and runs a few lengths, unless it is turned.
    pub(super) fn spook(&mut self, from: [f64; 3]) {
        if self.riding() && self.steed.fright <= 0.0 {
            self.steed.fright = 1.6;
            self.steed.from = [from[0], from[2]];
            self.say("sound:whinny");
        }
    }

    pub(super) fn ride(&mut self, wish: &Wish, jump: bool, off: bool, dt: f64) {
        let [gx, gy] = wish.go;
        let on_road = self.on_road();
        let p = self.you.at;
        let h = self.you.heading;
        let [s, c] = along(h);
        let rise = {
            let at = |k: f64| self.floor([p[0] + s * k, p[1], p[2] + c * k]);
            ((at(0.8) - at(-0.8)) / 1.6).clamp(-1.2, 1.2)
        };
        let deep = self.water().map_or(-9.0, |w| w - p[1]);

        let on_water = self.steed.splashes && deep > 0.0 && self.you.grounded;

        // Its breath: spent at the gallop, back at anything slower.
        let gallop = self
            .stats
            .get(if on_road { Stat::Road } else { Stat::Rough });
        let canter = 0.62 * gallop;
        let holds = self.stats.get(Stat::Wind).max(1.0);
        let splash = self.stats.get(Stat::Splash) > 0.0;
        let k = &mut self.steed;
        let fast = wish.fast && !k.blown && gy > 0.05;
        if fast && (on_water || self.you.speed > canter + 0.3) {
            // (Twice as fast over water.)
            k.wind -= dt / holds * if on_water { 2.0 } else { 1.0 };
            if k.wind <= 0.0 {
                k.wind = 0.0;
                k.blown = true;
                self.events.push("sound:snort".into());
            }
        } else {
            let rest = if self.you.speed < 3.0 { 6.0 } else { 11.0 };
            k.wind = (k.wind + dt / rest).min(1.0);
            k.blown &= k.wind < RESTED;
        }
        // Shod for it, it goes over water at a gallop, and in when it slows.
        k.splashes = splash && fast && !k.blown && self.you.speed > SPLASHES;
        let afraid = k.fright > 0.0;
        k.fright = (k.fright - dt).max(0.0);
        let from = k.from;

        // Uphill is slower, and it picks its way down anything steep.
        let slope = (1.0 - 0.75 * (rise - 0.08).max(0.0) - 0.45 * (-rise - 0.30).max(0.0))
            .clamp(0.22, 1.0)
            * if deep > WADES { 0.45 } else { 1.0 };
        let ahead = [1.0, -1.0].map(|way| self.road_ahead(way * self.you.speed * 0.5));
        let y = &mut self.you;
        if y.grounded {
            if afraid {
                y.speed += (9.5 * slope - y.speed).max(0.0) * 3.0 * dt;
            } else if gy > 0.05 {
                let top = if fast { gallop } else { canter } * slope * gy;
                let pull = (top - y.speed) * if y.speed < top { 1.15 } else { 1.6 };
                y.speed += pull.clamp(-7.0, 6.0) * dt;
            } else if gy < -0.05 {
                // Reined in; and standing, it steps back.
                y.speed = (y.speed - 10.0 * dt).max(if y.speed > 0.2 { 0.0 } else { -0.9 });
            } else {
                y.speed -= y.speed.signum() * (1.1 + 0.28 * y.speed.abs()) * dt;
                if y.speed.abs() < 0.1 {
                    y.speed = 0.0;
                }
            }
        }

        // Round on its haunches when it stands, wider the faster it goes.
        let most = (2.5 - 0.105 * y.speed.abs()).max(0.72);
        let mut turn = gx * most;
        if afraid {
            let away = (p[0] - from[0]).atan2(p[2] - from[1]);
            turn += (wrap(away - y.heading) * 2.0).clamp(-1.6, 1.6);
        } else if on_road && gx.abs() < 0.08 && y.speed > 1.2 {
            // Along the road by itself, on the side it is on.
            let with = wrap(self.road.heading - y.heading);
            let (with, way) = if with.abs() > PI / 2.0 {
                (wrap(with + PI), -1.0)
            } else {
                (with, 1.0)
            };
            let bend = wrap(ahead[(way < 0.0) as usize] - self.road.heading);
            if with.abs() < 0.6 {
                let in_lane = (self.road.off * way - 0.3 * self.road.half).clamp(-1.5, 1.5);
                turn = (with + bend) * 2.4 - in_lane * 0.10;
            }
        }
        y.turning = ease(y.turning, turn, 6.0, dt);
        y.heading += y.turning * dt;

        // Its chest meets things first, and slides along them.
        let [s, c] = along(y.heading);
        let by = [s * y.speed * dt, c * y.speed * dt];
        let ahead = CHEST * if y.speed < 0.0 { -1.0 } else { 1.0 };
        let was = y.at;
        let front = [was[0] + s * ahead, was[1], was[2] + c * ahead];
        // (Turned into something as it stands, it is let out again.)
        let room = !self.solids.stop(front, 0.42, ASTRIDE);
        let start = if room { front } else { was };
        let (to, hit) = self.slide(start, by, 0.42, ASTRIDE);
        self.you.at[0] += to[0] - start[0];
        self.you.at[2] += to[2] - start[2];
        // It takes what is low enough in its stride.
        let going = self.you.speed;
        let reach = CHEST + 0.45 + 0.13 * going;
        let over = gy > 0.3
            && (hit || going > 3.5)
            && self.low_from(
                [was[0] + s * reach, was[1], was[2] + c * reach],
                self.you.heading,
            );
        if hit && !over && self.you.grounded {
            self.you.speed *= (-6.0 * dt).exp();
        }
        if self.you.grounded && (jump || over) {
            let y = &mut self.you;
            y.v[1] = self.stats.get(Stat::Leap);
            y.grounded = false;
            y.aloft = 0.0;
            y.speed = y.speed.max(if over { 4.0 } else { 2.0 });
            self.say("sound:leap");
        } else if !self.you.grounded && jump && self.you.aloft > 0.12 {
            // Off its back, into the air.
            let y = &mut self.you;
            (y.v[0], y.v[2]) = (s * y.speed, c * y.speed);
            self.lead();
            self.steed.grounded = false;
            self.steed.rise = 0.0;
            self.open_glider();
            return;
        }
        self.fall(dt);
        self.you.pitch = ease32(self.you.pitch, rise as f32, 8.0, dt);
        self.lead();
        self.tread(dt);
        if self.steed.wind < 0.6 || self.you.speed < 0.5 {
            self.steed.snort -= dt;
            if self.steed.snort < 0.0 {
                self.steed.snort = 7.0 + 9.0 * (self.clock * 7.3).sin().abs();
                self.say("sound:snort");
            }
        }
        if off && self.you.grounded && deep < 0.6 {
            self.get_off();
        } else if self.water().is_some_and(|w| w - self.you.at[1] > DEEP) {
            // Too deep for it: it turns back for the shore, and from far
            // out it is there already.
            self.steed.left = 0.0;
            if far(self.steed.at, self.steed.dry) > 25.0 {
                self.steed.at = self.steed.dry;
                self.steed.speed = 0.0;
            }
            self.board();
        }
    }

    /// The horse is wherever its rider is.
    fn lead(&mut self) {
        let shallow = !self.steed.splashes
            && self
                .water()
                .is_none_or(|w| w - self.you.at[1] < 0.2 && self.you.grounded);
        let (y, k) = (&self.you, &mut self.steed);
        k.at = y.at;
        k.heading = y.heading;
        k.speed = y.speed;
        k.turning = y.turning;
        k.rise = y.v[1];
        k.grounded = y.grounded;
        k.aloft = y.aloft;
        k.pitch = y.pitch;
        k.called = false;
        k.left = 0.0;
        if shallow {
            k.dry = y.at;
        }
    }

    /// Whether the horse is near enough to get on.
    pub(super) fn beside(&self) -> bool {
        let k = &self.steed;
        self.you.way == Way::Foot
            && self.you.grounded
            && far(self.you.at, k.at) < BESIDE
            && (self.you.at[1] - k.at[1]).abs() < 2.0
    }

    /// Up on to the horse if it is here, or a whistle for it.
    pub(super) fn mount(&mut self) {
        if !self.beside() {
            self.whistle();
            return;
        }
        let y = &mut self.you;
        let k = &self.steed;
        y.hop = [y.at[0] - k.at[0], y.at[1] - k.at[1], y.at[2] - k.at[2]];
        y.way = Way::Horse;
        y.at = k.at;
        y.heading = k.heading;
        y.speed = k.speed;
        y.pitch = k.pitch;
        y.v = [0.0; 3];
        self.say("sound:mount");
        self.say("ride");
    }

    fn get_off(&mut self) {
        let p = self.you.at;
        let h = self.you.heading;
        self.lead();
        // To its left, if there is room.
        let to = [-PI / 2.0, PI / 2.0, PI]
            .into_iter()
            .map(|a| {
                let [s, c] = along(h + a);
                let r = if a == PI { 1.7 } else { 0.95 };
                [p[0] + s * r, p[1], p[2] + c * r]
            })
            .find(|q| !self.solids.stop(*q, 0.32, 1.7) && (self.floor(*q) - p[1]).abs() < 0.6)
            .unwrap_or(p);
        let to = [to[0], self.floor(to), to[2]];
        let y = &mut self.you;
        y.hop = [p[0] - to[0], p[1] - to[1], p[2] - to[2]];
        y.way = Way::Foot;
        y.at = to;
        let [s, c] = along(h);
        y.v = [s * y.speed * 0.35, 0.0, c * y.speed * 0.35];
        y.speed *= 0.35;
        self.say("sound:mount");
        self.say("down");
    }

    pub(super) fn whistle(&mut self) {
        self.say("sound:whistle");
        self.steed.called = true;
        self.steed.stuck = 0.0;
        let k = &self.steed;
        if far(self.you.at, k.at) > CALL || (k.at[1] - self.you.at[1]).abs() > 25.0 {
            self.fetch();
        }
    }

    /// Bring the horse from wherever it was to somewhere near, out of sight
    /// if there is such a place.
    fn fetch(&mut self) {
        let p = self.you.at;
        let behind = self.view[0] + PI;
        let mut found = None;
        'look: for r in [30.0, 20.0, 12.0, 6.0, 3.0] {
            for k in 0..9 {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let a = behind + side * 0.33 * f64::from((k + 1) / 2);
                let [s, c] = along(a);
                let q = [p[0] + s * r, p[1], p[2] + c * r];
                let Some(g) = self.ground(q[0], q[2]) else {
                    continue;
                };
                let q = [q[0], g, q[2]];
                let dry = self.water().is_none_or(|w| g > w + 0.1);
                if dry && (g - p[1]).abs() < 0.5 * r + 1.0 && !self.solids.stop(q, 0.7, 2.0) {
                    found = Some((q, a + PI));
                    break 'look;
                }
            }
        }
        if let Some((q, heading)) = found {
            let k = &mut self.steed;
            *k = Steed {
                wind: k.wind,
                called: k.called,
                ..Steed::new(q, heading)
            };
        } else {
            self.steed.called = false;
            self.say("nohorse");
        }
    }

    /// The horse without a rider: it comes when called, leaves deep water,
    /// and otherwise eats.
    pub(super) fn alone(&mut self, dt: f64) {
        self.steed.splashes = false;
        let you = self.you.at;
        let away = far(you, self.steed.at);
        if away > 300.0 {
            self.steed.called = false;
            return;
        }
        let at = self.steed.at;
        let on_foot = self.you.way == Way::Foot;
        let deep = self.water().map_or(-9.0, |w| w - at[1]);
        let k = &mut self.steed;
        k.wind = (k.wind + dt / 6.0).min(1.0);
        k.blown &= k.wind < RESTED;
        k.left += dt;
        let mut to = None;
        if k.called && on_foot {
            if away < 2.3 {
                k.called = false;
                k.left = 0.0;
                self.events.push("sound:snort".into());
            } else {
                to = Some((you, (1.1 * (away - 1.6)).clamp(1.2, 13.0)));
            }
        } else if deep > 0.2 {
            to = Some((self.steed.dry, 2.2));
        }
        let k = &mut self.steed;
        let (want, turn) = match to {
            Some((q, v)) => {
                let off = wrap((q[0] - at[0]).atan2(q[2] - at[2]) - k.heading);
                // Round first, then off.
                (v * (1.0 - 0.8 * (off.abs() / 1.4).min(1.0)), off * 3.0)
            }
            None => (0.0, 0.0),
        };
        k.speed = ease(k.speed, want, if want > k.speed { 2.2 } else { 1.5 }, dt);
        if want == 0.0 && k.speed < 0.15 {
            k.speed = 0.0;
        }
        k.turning = ease(k.turning, turn.clamp(-2.6, 2.6), 6.0, dt);
        k.heading += k.turning * dt;
        if k.speed != 0.0 {
            let ([s, c], v) = (along(k.heading), k.speed);
            let (next, hit) = self.slide(at, [s * v * dt, c * v * dt], 0.45, 1.7);
            let ahead = [next[0] + s * 1.2, next[1], next[2] + c * 1.2];
            let over = hit && self.low_from(ahead, self.steed.heading);
            let k = &mut self.steed;
            k.at = next;
            if over && k.grounded {
                k.rise = 6.0;
                k.grounded = false;
                k.aloft = 0.0;
            }
            // Held up by something for a while, it goes round out of sight.
            let made = (next[0] - at[0]).hypot(next[2] - at[2]);
            if k.called && made < 0.4 * v * dt {
                k.stuck += dt;
            } else {
                k.stuck = (k.stuck - dt).max(0.0);
            }
            if k.stuck > 1.6 {
                k.stuck = 0.0;
                self.fetch();
            }
        }
        // Its weight, and the slope it stands on.
        let at = self.steed.at;
        let floor = self.floor(at);
        let [s, c] = along(self.steed.heading);
        let up = |g: &Game, r: f64| g.floor([at[0] + s * r, at[1], at[2] + c * r]);
        let rise = ((up(self, 0.8) - up(self, -0.8)) / 1.6).clamp(-1.0, 1.0);
        let k = &mut self.steed;
        if k.grounded && at[1] - floor < 0.8 {
            k.at[1] = ease(at[1], floor, 18.0, dt);
        } else {
            k.aloft += dt;
            k.rise = (k.rise - 19.0 * dt).max(-30.0);
            k.at[1] += k.rise * dt;
            k.grounded = false;
            if k.rise <= 0.0 && k.at[1] <= floor {
                k.crouch = (-k.rise / 14.0).min(1.0) as f32;
                k.at[1] = floor;
                k.rise = 0.0;
                k.grounded = true;
            }
        }
        k.pitch = ease32(k.pitch, rise as f32, 8.0, dt);
        self.tread(dt);
        // No one walks through it.
        if on_foot && self.you.hop == [0.0; 3] {
            let k = &self.steed;
            let [s, c] = along(k.heading);
            let d = [self.you.at[0] - k.at[0], self.you.at[2] - k.at[2]];
            let t = (d[0] * s + d[1] * c).clamp(-0.65, 0.65);
            let off = [d[0] - s * t, d[1] - c * t];
            let gap = off[0].hypot(off[1]);
            let level = (self.you.at[1] - k.at[1]).abs() < 1.5;
            if level && gap < 0.62 && gap > 1e-3 {
                let out = (0.62 - gap) / gap;
                self.shift([off[0] * out, off[1] * out], 0.32, 1.7);
            }
        }
    }

    /// How it carries itself, eased from moment to moment.
    pub(super) fn carry(&mut self, dt: f64) {
        let you = self.you.at;
        let mounted = self.riding();
        let lean = self.you.lean;
        let at = self.steed.at;
        let grass = !mounted
            && self.steed.left > 5.0
            && self.surface_at(at, &self.find_road(at[0], at[2])) == "grass";
        let k = &mut self.steed;
        let on = |b: bool| if b { 1.0 } else { 0.0 };
        let up = !k.grounded && k.aloft > 0.03;
        if k.air > 0.5 && !up {
            k.crouch = k.crouch.max(0.35);
        }
        k.air = ease32(k.air, on(up), 13.0, dt);
        let climb = (k.rise / k.speed.abs().max(5.0)).clamp(-0.8, 0.8) as f32;
        k.climb = ease32(k.climb, climb, 10.0, dt);
        k.crouch = ease32(k.crouch, 0.0, 6.0, dt);
        let idle = !mounted && k.speed == 0.0 && k.grounded;
        // Down to the grass for a while, and up to look about.
        let eats = idle && grass && (0.23 * (k.left - 5.0)).sin() > -0.55;
        k.graze = ease32(k.graze, on(eats), 1.6, dt);
        let heeds = k.fright > 0.0 || k.called || (idle && far(you, k.at) < 6.0 && k.left < 5.0);
        k.alarm = ease32(k.alarm, on(heeds), 4.0, dt);
        k.lean = if mounted {
            lean
        } else {
            let a = ((k.speed * k.turning / 9.81).atan() * 0.6).clamp(-0.3, 0.3);
            ease32(k.lean, a as f32, 6.0, dt)
        };
    }

    /// How it stands, in its own terms and about its place, and the saddle.
    pub(super) fn stance(&self, time: f32) -> (roam::Frame, Stance, Seat) {
        let k = &self.steed;
        let moves = k.moves(time);
        let stance = Stance::new(&moves);
        let pitch = k.pitch.atan() * (1.0 - k.air);
        let frame = body::pitched(&body::frame(wrap(k.heading) as f32, k.lean), pitch);
        let seat = Seat::on(&stance, &moves, pitch);
        (frame, stance, seat)
    }

    // --- those who pass by ---

    pub(super) fn travellers(land: usize, from: f64) -> Vec<Traveller> {
        (0..5)
            .map(|k| Traveller {
                d: from + 160.0 + 230.0 * k as f64,
                pace: [1.7, 3.9, 4.3, 1.8, 4.0][k] + 0.1 * k as f64,
                stride: 0.2 * k as f64,
                coat: (land * 2 + k * 5 + 1) % COATS.len(),
                clothes: (land * 5 + k) % TRAVELLING.len(),
            })
            .collect()
    }

    /// The travellers on the road go by.
    pub(super) fn pass_by(&mut self, dt: f64) {
        let here = self.road.d;
        let n = self.route.length;
        for (k, r) in self.others.iter_mut().enumerate() {
            r.d += r.pace * dt;
            r.stride += r.pace * dt / f64::from(gait::stride(r.pace as f32));
            // One left far behind turns up ahead (or the other way about).
            let off = (r.d - here + n / 2.0).rem_euclid(n) - n / 2.0;
            r.d = here + off;
            if off > 1000.0 {
                r.d = here - 450.0 - 40.0 * k as f64;
            } else if off < -520.0 {
                r.d = here + 850.0 + 30.0 * k as f64;
            }
        }
    }

    /// Those of them in sight, on their horses, each with a lantern.
    pub(super) fn set_travellers(&self, set: &mut Set) -> Vec<Horse> {
        let time = (self.clock % 3600.0) as f32;
        let mut horses = Vec::new();
        for (n, r) in self.others.iter().enumerate() {
            let p = self.route.at(r.d);
            let lane = 1.6;
            let at = [
                p.x + lane * p.heading.cos(),
                p.ele + 0.03,
                p.z - lane * p.heading.sin(),
            ];
            let away = far(self.you.at, at);
            if away > 260.0 {
                continue;
            }
            let time = time + 37.7 * n as f32;
            let moves = gait::Moves {
                speed: r.pace as f32,
                stride: r.stride.rem_euclid(1.0) as f32,
                time,
                ..Default::default()
            };
            let stance = Stance::new(&moves);
            let heading = wrap(p.heading) as f32;
            let pitch = (self.route.grade(r.d) / 100.0).atan() as f32;
            let frame = body::pitched(&body::frame(heading, 0.0), pitch);
            let (dress, cloth) = TRAVELLING[r.clothes].dress();
            let on = body::Moves {
                heading,
                ride: 1.0,
                seat: Seat::on(&stance, &moves, pitch),
                time,
                ..Default::default()
            };
            let look = HorseLook {
                coat: r.coat,
                cloth,
                ..Default::default()
            };
            horses.push(Horse {
                at,
                bones: stance.set(&body::matrix(&frame)),
                slots: look.slots(),
            });
            if away < 60.0 {
                let mut m = Mesh::default();
                let j = body::joints(&on);
                body::reins(
                    &mut m,
                    &frame,
                    &stance,
                    Some(j.grip),
                    roam::colour(look.tack),
                );
                set.model(&m, at, 0.0, 1.0);
            }
            if away < 160.0 {
                let mut m = Mesh::default();
                let hook = body::crook(&frame, &stance);
                body::lantern(&mut m, hook, [0.0; 3], 0.7, &dress);
                set.model(&m, at, 0.0, 1.0);
            }
            set.person(&Person {
                at,
                moves: on,
                dress: &dress,
                hat: n % 3 != 2,
            });
        }
        horses
    }
}

/// Someone on the road, riding along it.
pub(super) struct Traveller {
    d: f64,
    pace: f64,
    stride: f64,
    coat: usize,
    clothes: usize,
}

/// What travellers wear: tunic, shirt, trousers, trim, neckerchief, hat,
/// their hair, and their horse's cloth.
struct Wears([[u8; 3]; 8]);

const TRAVELLING: [Wears; 7] = [
    Wears([
        [58, 70, 52],
        [150, 138, 112],
        [74, 62, 48],
        [122, 92, 48],
        [142, 118, 74],
        [92, 72, 44],
        [62, 42, 28],
        [84, 42, 34],
    ]),
    Wears([
        [96, 52, 36],
        [172, 158, 130],
        [58, 50, 44],
        [58, 44, 34],
        [64, 78, 88],
        [120, 92, 52],
        [140, 132, 122],
        [40, 58, 66],
    ]),
    Wears([
        [46, 56, 80],
        [140, 142, 146],
        [66, 62, 60],
        [150, 126, 82],
        [150, 126, 82],
        [70, 62, 54],
        [34, 26, 24],
        [96, 74, 40],
    ]),
    Wears([
        [112, 84, 44],
        [160, 150, 126],
        [62, 66, 58],
        [70, 50, 32],
        [118, 52, 38],
        [132, 106, 62],
        [128, 78, 40],
        [52, 66, 50],
    ]),
    Wears([
        [70, 44, 62],
        [168, 152, 138],
        [70, 58, 54],
        [138, 112, 72],
        [168, 152, 138],
        [86, 66, 46],
        [46, 32, 26],
        [60, 52, 80],
    ]),
    Wears([
        [74, 74, 70],
        [150, 146, 132],
        [54, 48, 44],
        [110, 70, 40],
        [110, 70, 40],
        [104, 82, 50],
        [170, 164, 156],
        [112, 60, 38],
    ]),
    Wears([
        [44, 72, 70],
        [158, 146, 118],
        [80, 66, 48],
        [160, 118, 60],
        [98, 42, 40],
        [116, 90, 52],
        [30, 22, 20],
        [74, 40, 46],
    ]),
];

impl Wears {
    fn dress(&self) -> (Dress, [u8; 3]) {
        let [tunic, shirt, trousers, trim, scarf, hat, hair, cloth] = self.0;
        let c = roam::colour;
        let dress = Dress {
            tunic: c(tunic),
            shirt: c(shirt),
            trousers: c(trousers),
            trim: c(trim),
            scarf: Some(c(scarf)),
            hat: c(hat),
            band: c(trim),
            hair: c(hair),
            gloves: (hair[0] < 100).then_some(c([92, 64, 42])),
            ..Default::default()
        };
        (dress, cloth)
    }
}
