//! On the road and off it: riding, and those who pass by.

use super::*;

impl Game {
    pub(super) fn pedal(&mut self, wish: &Wish, jump: bool, ride: bool, dt: f64) {
        let [gx, gy] = wish.go;
        let on_road = self.on_road();
        let p = self.you.at;
        let h = self.you.heading;
        let (s, c) = h.sin_cos();
        let rise = {
            let at = |k: f64| self.floor([p[0] + s * k, p[1], p[2] + c * k]);
            ((at(0.6) - at(-0.6)) / 1.2).clamp(-1.2, 1.2)
        };
        let gallop = self
            .stats
            .get(if on_road { Stat::Road } else { Stat::Rough });
        let top = gallop * if wish.fast { 1.0 } else { 0.72 };
        let ahead = [1.0, -1.0].map(|way| self.road_ahead(way * self.you.speed * 0.5));
        let y = &mut self.you;
        if y.grounded {
            if gy > 0.05 {
                let pull = ((top - y.speed) * 0.75).clamp(-2.0, 6.0);
                y.speed += pull * gy * dt;
            } else if gy < -0.05 {
                y.speed -= 14.0 * dt;
            } else {
                y.speed -= (0.35 + if on_road { 0.05 } else { 0.2 } * y.speed) * dt;
            }
            y.speed -= 9.8 * 0.42 * rise * dt;
            y.speed = y.speed.clamp(0.0, 27.0);
        }
        // Tighter the slower they go.
        let most = (2.6 - 0.095 * y.speed).max(0.75) * (y.speed / 2.2).min(1.0);
        let mut turn = gx * most;
        if on_road && gx.abs() < 0.08 && y.speed > 3.0 {
            // Along the road by itself, in the lane they are in.
            let along = wrap(self.road.heading - y.heading);
            let (along, way) = if along.abs() > PI / 2.0 {
                (wrap(along + PI), -1.0)
            } else {
                (along, 1.0)
            };
            let bend = wrap(ahead[(way < 0.0) as usize] - self.road.heading);
            if along.abs() < 0.6 {
                let in_lane = (self.road.off * way - 0.3 * self.road.half).clamp(-1.5, 1.5);
                turn = (along + bend) * 2.4 - in_lane * 0.10;
            }
        }
        y.turning = ease(y.turning, turn, 7.0, dt);
        y.heading += y.turning * dt;
        let by = [
            y.heading.sin() * y.speed * dt,
            y.heading.cos() * y.speed * dt,
        ];
        y.wheel += y.speed * dt / 0.34;
        let turning_pedals = gy > 0.05 && y.grounded;
        if turning_pedals {
            y.crank += (6.0 + 0.32 * y.speed.min(16.0)) * dt;
        }
        let hit = self.shift(by, 0.45, 1.6);
        let over = hit && gy > 0.3 && self.low_ahead(self.you.heading);
        if hit && !over && self.you.grounded {
            self.you.speed *= (-5.0 * dt).exp();
        }
        if self.you.grounded && (jump || over) {
            self.you.v[1] = 6.6;
            self.you.grounded = false;
            self.you.aloft = 0.0;
            self.say("sound:jump");
        } else if !self.you.grounded && jump && self.you.aloft > 0.12 {
            let y = &mut self.you;
            (y.v[0], y.v[2]) = (y.heading.sin() * y.speed, y.heading.cos() * y.speed);
            self.open_glider();
            return;
        }
        // Off a crest at speed, into the air.
        let before = self.you.at[1];
        if self.you.grounded && self.you.speed > 9.0 {
            let y = &self.you;
            let (s, c) = y.heading.sin_cos();
            let drop = before - self.floor([y.at[0], before, y.at[2]]);
            let next = self.floor([y.at[0] + s * 1.5, before, y.at[2] + c * 1.5]);
            let bend = rise - (next - before) / 1.5;
            if bend * y.speed * y.speed > 55.0 && rise > 0.08 && drop > -0.1 {
                self.you.v[1] = (rise * self.you.speed).min(7.0);
                self.you.grounded = false;
                self.you.aloft = 0.0;
            }
        }
        self.fall(dt);
        self.you.pitch = ease32(self.you.pitch, rise as f32, 9.0, dt);
        if ride {
            let y = &mut self.you;
            y.way = Way::Foot;
            (y.v[0], y.v[2]) = (
                y.heading.sin() * y.speed * 0.6,
                y.heading.cos() * y.speed * 0.6,
            );
            self.say("sound:bike");
        }
        if self.water().is_some_and(|w| w - self.you.at[1] > 0.8) {
            self.board();
        }
    }

    /// The riders of the road go by.
    pub(super) fn pass_by(&mut self, dt: f64) {
        let here = self.road.d;
        let n = self.route.length;
        for (k, r) in self.others.iter_mut().enumerate() {
            r.d += r.speed * dt;
            r.crank = (r.crank + 8.6 * dt as f32) % std::f32::consts::TAU;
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
}
