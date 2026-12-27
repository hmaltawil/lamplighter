//! Getting about on foot, by glider and by boat.

use super::*;

/// How long the sail is held right back before it hangs, if it can (s).
const HANGS: f64 = 1.4;

impl Game {
    pub(super) fn walk(&mut self, wish: &Wish, jump: bool, ride: bool, dt: f64) {
        let stop = jump || ride;
        let go = wish.go[0].abs() + wish.go[1].abs() > 0.3;
        if self.approaches(stop, dt) || self.fusses(stop || go, dt) {
            return;
        }
        let [gx, gy] = wish.go;
        let push = gx.hypot(gy).min(1.0);
        let top = self
            .stats
            .get(if wish.fast { Stat::Run } else { Stat::Walk });
        let climb = 1.0 - self.stats.get(Stat::Climb).min(0.9);
        let a = self.view[0] + gx.atan2(gy);
        let mut want = [a.sin() * push * top, a.cos() * push * top];
        let p = self.you.at;
        // Uphill is slower, and too steep is not to be climbed.
        if push > 0.05 && self.you.grounded {
            let there = [p[0] + a.sin() * 0.9, p[1], p[2] + a.cos() * 0.9];
            let up = (self.floor(there) - p[1]) / 0.9;
            let k = (1.0 - 0.45 * climb * (up - 0.25).max(0.0)).clamp(0.18, 1.0);
            want = [want[0] * k, want[1] * k];
        }
        let deep = self.water().map_or(-9.0, |w| w - p[1]);
        if deep > 0.3 {
            want = [want[0] * 0.6, want[1] * 0.6];
        }
        let grip = if self.you.grounded { 11.0 } else { 2.2 };
        self.you.v[0] = ease(self.you.v[0], want[0], grip, dt);
        self.you.v[2] = ease(self.you.v[2], want[1], grip, dt);
        if push > 0.05 {
            let turn = wrap(a - self.you.heading);
            let was = self.you.heading;
            self.you.heading += turn * (1.0 - (-11.0 * dt).exp());
            self.you.turning = wrap(self.you.heading - was) / dt.max(1e-3);
        } else {
            self.you.turning = 0.0;
        }
        let hit = self.shift([self.you.v[0] * dt, self.you.v[2] * dt], 0.32, 1.7);
        let over = hit && push > 0.5 && self.low_ahead(a);

        // A jump asked for just too late, off an edge, still counts; and one
        // just too soon, on the way down, waits for the ground.
        self.you.soon -= dt;
        let late = !self.you.grounded && !self.you.leapt && self.you.aloft < 0.16;
        if (self.you.grounded && (jump || over || self.you.soon > 0.0)) || (late && jump) {
            self.you.v[1] = self.stats.get(Stat::Jump);
            self.you.grounded = false;
            self.you.aloft = 0.0;
            self.you.leapt = true;
            self.you.soon = 0.0;
            self.say("sound:jump");
        } else if !self.you.grounded && jump && self.you.aloft > 0.12 {
            let below = self.you.at[1] - self.floor(self.you.at);
            let wet = self.water().is_some_and(|w| w > self.floor(self.you.at));
            if self.you.v[1] < -2.0 && below < -0.14 * self.you.v[1] && !wet {
                self.you.soon = 0.2;
            } else {
                self.open_glider();
                return;
            }
        }
        self.fall(dt);
        self.stride(p, dt);
        if ride && self.you.grounded && deep < 0.6 {
            self.mount();
            if self.riding() {
                return;
            }
        }
        if self.water().is_some_and(|w| w - self.you.at[1] > 0.95) {
            self.board();
        }
    }

    /// Their feet go on, and are heard, they having come from `p`.
    pub(super) fn stride(&mut self, p: [f64; 3], dt: f64) {
        let y = &mut self.you;
        let moved = (y.at[0] - p[0]).hypot(y.at[2] - p[2]) / dt.max(1e-3);
        y.speed = ease(y.speed, moved, 12.0, dt);
        // A stride of both steps: longer the faster they go.
        let length = 1.25 + 0.27 * y.speed;
        let old = y.stride;
        if y.grounded {
            y.stride += y.speed * dt / length;
        }
        let steps = (y.stride * 2.0).floor() != (old * 2.0).floor();
        if steps && y.grounded && y.speed > 1.0 {
            let wet = self.water().is_some_and(|w| w - p[1] > 0.05);
            let on = if wet { "water" } else { self.surface() };
            let loud = (2.0 + self.you.speed * 0.9).min(9.0).round();
            self.say(format!("sound:step-{on}-{loud}"));
        }
    }

    pub(super) fn open_glider(&mut self) {
        let y = &mut self.you;
        y.way = Way::Glide;
        y.reined = 0.0;
        y.speed = y.v[0].hypot(y.v[2]).max(10.0);
        y.lift = 0.0;
        let above = {
            let p = self.you.at;
            p[1] - self.floor(p)
        };
        // From near the ground a gust takes them up.
        if above < 9.0 && self.you.gusts >= 1.0 {
            self.you.gusts -= 1.0;
            self.you.v[1] = self.stats.get(Stat::Lift) + 2.0;
            self.say("sound:gust");
        } else {
            self.say("sound:sail");
        }
        self.say("glide");
    }

    pub(super) fn board(&mut self) {
        let y = &mut self.you;
        y.way = Way::Boat;
        y.speed = y.v[0].hypot(y.v[2]).max(y.speed * 0.5).min(8.0);
        y.v = [0.0; 3];
        y.grounded = true;
        self.say("sound:splash");
        self.say("boat");
    }

    /// Up and down under their own weight, on foot or on the horse.
    pub(super) fn fall(&mut self, dt: f64) {
        let p = self.you.at;
        let floor = self.floor(p);
        let y = &mut self.you;
        if y.grounded {
            // Down small steps with the ground; off anything higher.
            if p[1] - floor > 0.7 {
                y.grounded = false;
                y.aloft = 0.0;
                y.v[1] = 0.0;
            } else {
                let rate = if floor > p[1] { 22.0 } else { 28.0 };
                y.at[1] = ease(p[1], floor, rate, dt).max(floor - 0.12);
                return;
            }
        }
        y.aloft += dt;
        y.v[1] = (y.v[1] - 19.0 * dt).max(-38.0);
        y.at[1] += y.v[1] * dt;
        if y.v[1] <= 0.0 && y.at[1] <= floor {
            let hard = (-y.v[1] / 14.0).min(1.0) as f32;
            y.at[1] = floor;
            y.v[1] = 0.0;
            y.grounded = true;
            y.leapt = false;
            y.crouch = y.crouch.max(hard);
            self.say("sound:land");
        }
    }

    pub(super) fn glide(&mut self, wish: &Wish, jump: bool, gust: bool, dt: f64) {
        let p = self.you.at;
        let [gx, gy] = wish.go;
        let floor = self.floor(p);
        let above = p[1] - floor.max(self.water().unwrap_or(-1e9));
        // Forward dives for speed, back holds it up and slow.
        let (dive, flare) = (gy.max(0.0), (-gy).max(0.0));
        let to = self.stats.get(Stat::Glide) + 11.0 * dive - 5.0 * flare;
        // The best sail, held back for a while, hangs on the wind all but
        // still. (Not at once, for that is how anyone takes a bend.)
        self.you.reined = if !self.hurried && flare > 0.8 {
            self.you.reined + dt
        } else {
            0.0
        };
        let hang = if self.you.reined > HANGS {
            self.stats.get(Stat::Hang)
        } else {
            0.0
        };
        let to = to * (1.0 - hang) + 1.5 * hang;
        let y = &mut self.you;
        y.speed = ease(y.speed, to, 0.8 + 0.7 * hang, dt);
        // Speed won in a dive is given back as height when it is held up.
        let spare = (y.speed - self.stats.get(Stat::Glide)).max(0.0);
        let swoop = flare * spare * 1.1;
        y.speed -= flare * spare * 0.9 * dt;
        y.dive = ease32(y.dive, (dive - 0.7 * flare) as f32, 3.5, dt);
        y.turning = ease(y.turning, gx * 1.15, 3.2, dt);
        y.heading += y.turning * dt;
        let sink = self.stats.get(Stat::Sink).max(0.6) + 6.0 * dive * dive - 0.55 * flare;
        // Warm air over a burning beacon.
        let mut lift = std::mem::take(&mut self.rising);
        if let Some(plan) = &self.plan {
            for (b, on) in plan.beacons.iter().zip(self.saved.lit) {
                let up = p[1] - b[1];
                if on && (0.0..110.0).contains(&up) {
                    let away = far(p, *b);
                    lift = lift.max(13.0 * (1.0 - away / 26.0).max(0.0).sqrt());
                }
            }
        }
        // And where the land rises to meet you.
        let ahead = [
            p[0] + self.you.heading.sin() * 22.0,
            p[2] + self.you.heading.cos() * 22.0,
        ];
        if let Some(h) = self.ground(ahead[0], ahead[1]) {
            let rise = (h - floor) / 22.0;
            if above < 45.0 && rise > 0.12 {
                lift = lift.max((rise * self.you.speed * 0.75).min(7.0));
            }
        }
        if gust && self.you.gusts >= 1.0 {
            self.you.gusts -= 1.0;
            self.you.v[1] = self.you.v[1].max(0.0) + self.stats.get(Stat::Lift);
            self.say("sound:gust");
        }
        // A ring close ahead draws the glider to its middle a little.
        let to_ring = self.ring_ahead().and_then(|k| {
            let ring = self.plan.as_ref()?.rings[k];
            let away = far(p, ring);
            let off = wrap((ring[0] - p[0]).atan2(ring[2] - p[2]) - self.you.heading);
            let climb = (ring[1] - 1.4 - p[1]) / (away / self.you.speed).max(0.5);
            (away < 60.0).then_some((climb.clamp(-9.0, 6.0), off, away))
        });
        let y = &mut self.you;
        y.lift = ease(y.lift, lift, 2.0, dt);
        y.v[1] = ease(y.v[1], y.lift - sink, 1.25, dt);
        if swoop > 0.3 {
            y.v[1] = ease(y.v[1], y.lift + swoop - sink, 3.2, dt);
        }
        if let Some((climb, off, away)) = to_ring {
            y.v[1] = ease(y.v[1], climb, 1.8, dt);
            if off.abs() < 0.45 && away > 6.0 && gx.abs() < 0.6 {
                y.heading += off * (1.0 - (-0.9 * dt).exp());
            }
        }
        y.at[1] += y.v[1] * dt;
        let by = [
            y.heading.sin() * y.speed * dt,
            y.heading.cos() * y.speed * dt,
        ];
        y.v[0] = by[0] / dt.max(1e-3);
        y.v[2] = by[1] / dt.max(1e-3);
        y.grounded = false;
        y.aloft += dt;
        let hit = self.shift(by, 0.5, 2.2);
        let floor = self.floor(self.you.at);
        let on_water = self.water().is_some_and(|w| self.you.at[1] <= w + 0.1);
        if on_water && self.water().is_some_and(|w| w - floor > 0.95) {
            self.you.at[1] = self.water().unwrap_or(0.0);
            self.board();
        } else if self.you.at[1] <= floor + 0.02 {
            let y = &mut self.you;
            y.at[1] = floor;
            y.way = Way::Foot;
            y.grounded = true;
            y.crouch = 0.7;
            y.v[1] = 0.0;
            self.say("sound:land");
        } else if jump || (hit && self.you.speed < 6.0 && hang == 0.0) {
            let y = &mut self.you;
            y.way = Way::Foot;
            y.aloft = 0.0;
            if hit {
                y.v = [0.0; 3];
                self.say("sound:land");
            }
        } else if hit {
            // Brushing past slows them.
            self.you.speed *= (-3.0 * dt).exp();
        }
    }

    /// The ring the glider is making for: the nearest in front of it still
    /// dark, or else one lit, to fly the line again.
    pub(super) fn ring_ahead(&self) -> Option<usize> {
        let p = self.you.at;
        let plan = self.plan.as_ref()?;
        if self.saved.lit[3] {
            return None;
        }
        (0..plan.rings.len())
            .filter(|&k| {
                let r = plan.rings[k];
                let off = wrap((r[0] - p[0]).atan2(r[2] - p[2]) - self.you.heading);
                off.abs() < 0.8 && far(p, r) < 260.0
            })
            .min_by(|&a, &b| far(p, plan.rings[a]).total_cmp(&far(p, plan.rings[b])))
    }

    pub(super) fn sail(&mut self, wish: &Wish, jump: bool, dt: f64) {
        let Some(level) = self.water() else {
            self.you.way = Way::Foot;
            return;
        };
        let [gx, gy] = wish.go;
        let top = self.stats.get(Stat::Sail) * if wish.fast { 1.0 } else { 0.6 };
        let y = &mut self.you;
        let to = if gy >= 0.0 { top * gy } else { 3.0 * gy };
        y.speed = ease(y.speed, to, if gy == 0.0 { 0.45 } else { 0.9 }, dt);
        y.turning = ease(
            y.turning,
            gx * (0.35 + 0.9 * (y.speed.abs() / 6.0).min(1.0)),
            3.0,
            dt,
        );
        y.heading += y.turning * dt;
        let bob = 0.05 * (self.clock * 1.4).sin() + 0.03 * (self.clock * 2.3).cos();
        y.at[1] = ease(y.at[1], level + bob, 6.0, dt);
        let by = [
            y.heading.sin() * y.speed * dt,
            y.heading.cos() * y.speed * dt,
        ];
        y.v = [by[0] / dt.max(1e-3), 0.0, by[1] / dt.max(1e-3)];
        if self.shift(by, 1.1, 1.4) {
            self.you.speed *= (-7.0 * dt).exp();
        }
        let p = self.you.at;
        if self.ground(p[0], p[2]).is_some_and(|g| level - g < 0.55) {
            // Aground: out on to the shore.
            let y = &mut self.you;
            y.way = Way::Foot;
            y.grounded = true;
            self.say("sound:splash");
        } else if jump && self.stats.get(Stat::Kite) > 0.0 {
            // The kite's rig: straight up, and flying.
            let y = &mut self.you;
            y.way = Way::Glide;
            y.reined = 0.0;
            y.speed = y.speed.max(12.0);
            y.lift = 0.0;
            y.v[1] = 17.0;
            y.grounded = false;
            y.aloft = 0.0;
            self.say("sound:gust");
            self.say("glide");
        } else if jump {
            let y = &mut self.you;
            y.way = Way::Foot;
            y.v[1] = 8.0;
            y.grounded = false;
            y.aloft = 0.0;
            self.say("sound:jump");
        }
    }
}
