//! The ground underfoot: roads, land, water, and what stands in the way.

use super::*;

/// How deep the hooves go of a horse that gallops over water.
pub(super) const UNDER_HOOF: f64 = 0.12;

impl Game {
    pub(super) fn find_road(&self, x: f64, z: f64) -> Road {
        let pts = self.route.points();
        let mut best = (f64::MAX, 0usize);
        for (i, p) in pts.iter().enumerate() {
            let d = (p.x - x).powi(2) + (p.z - z).powi(2);
            if d < best.0 {
                best = (d, i);
            }
        }
        let mut d = best.1 as f64 * crate::route::STEP;
        for _ in 0..4 {
            let p = self.route.at(d);
            d += (x - p.x) * p.heading.sin() + (z - p.z) * p.heading.cos();
        }
        let p = self.route.at(d);
        let main = Road {
            d,
            off: (x - p.x) * p.heading.cos() - (z - p.z) * p.heading.sin(),
            half: 4.6,
            heading: p.heading,
            lane: None,
        };
        // A lane, if its edge is nearer than the main road's.
        match self.ways.near(x, z) {
            Some(n) if n.dist - n.half < (main.off.abs() - main.half).max(0.0) => Road {
                d,
                off: n.dist.copysign(n.off),
                half: n.half,
                heading: n.heading,
                lane: Some((n.lane, n.point)),
            },
            _ => main,
        }
    }

    pub(super) fn on_road(&self) -> bool {
        self.road.off.abs() < self.road.half + 0.3
    }

    /// Which way the road heads `along` metres on (back, if below nought).
    pub(super) fn road_ahead(&self, along: f64) -> f64 {
        match self.road.lane {
            Some((lane, point)) => self.ways.heading_on(lane, point, along),
            None => self.route.at(self.road.d + along).heading,
        }
    }

    /// What is underfoot, for steps and hooves: "stone", "earth", "sand",
    /// "snow" or "grass", "wood" on things built, and "water".
    #[allow(dead_code)]
    pub fn surface(&self) -> &'static str {
        self.surface_at(self.you.at, &self.road)
    }

    /// The same at `p`, whose nearest road is `road`.
    pub(super) fn surface_at(&self, p: [f64; 3], road: &Road) -> &'static str {
        let ground = self.ground(p[0], p[2]).unwrap_or(p[1]);
        if self.water().is_some_and(|w| w - p[1] > 0.04) {
            "water"
        } else if p[1] - ground > 0.25 {
            "wood"
        } else if road.off.abs() < road.half + 0.3 || self.ways.on(p[0], p[2]) {
            crate::lands::LANDS[self.land].surface
        } else {
            "grass"
        }
    }

    /// The land's own height at (x, z): the road's surface where it runs.
    pub(super) fn ground(&self, x: f64, z: f64) -> Option<f64> {
        let land = self.world.land()?.ground(x, z)?;
        let r = &self.road;
        // (Near enough to the road found last for it still to be the one.)
        let p = self.route.at(r.d);
        let along = (x - p.x) * p.heading.sin() + (z - p.z) * p.heading.cos();
        if along.abs() < 40.0 {
            let mut d = r.d + along;
            for _ in 0..2 {
                let q = self.route.at(d);
                d += (x - q.x) * q.heading.sin() + (z - q.z) * q.heading.cos();
            }
            let q = self.route.at(d);
            let off = ((x - q.x) * q.heading.cos() - (z - q.z) * q.heading.sin()).abs();
            if off < 5.8 {
                let top = q.ele + 0.03 - 0.28 * ((off - 4.6) / 1.2).max(0.0);
                return Some(land.max(top));
            }
        }
        Some(land)
    }

    pub(super) fn water(&self) -> Option<f64> {
        self.world.land()?.water_level
    }

    /// What there is to stand on at `p`: the ground, or something on it.
    pub(super) fn floor(&self, p: [f64; 3]) -> f64 {
        let ground = self.ground(p[0], p[2]).unwrap_or(p[1]);
        let floor = self.solids.floor(p).map_or(ground, |s| s.max(ground));
        match self.water() {
            Some(w) if self.steed.splashes && self.riding() => floor.max(w - UNDER_HOOF),
            _ => floor,
        }
    }

    /// Move level by `by`, sliding along what is in the way: whether
    /// something was.
    pub(super) fn shift(&mut self, by: [f64; 2], girth: f64, tall: f64) -> bool {
        let (to, hit) = self.slide(self.you.at, by, girth, tall);
        self.you.at = to;
        hit
    }

    /// The same for anyone, from `at`: where they come to.
    pub(super) fn slide(
        &mut self,
        mut at: [f64; 3],
        by: [f64; 2],
        girth: f64,
        tall: f64,
    ) -> ([f64; 3], bool) {
        let far = by[0].hypot(by[1]);
        let n = (far / 0.2).ceil().clamp(1.0, 24.0) as usize;
        let step = [by[0] / n as f64, by[1] / n as f64];
        let mut hit = false;
        for _ in 0..n {
            let p = at;
            // Someone already caught in something may leave it, but not go on
            // through it: as much of them as is clear of it now stays clear.
            let clear = [girth, 0.5 * girth, 0.0]
                .into_iter()
                .find(|g| !self.solids.stop(p, *g, tall));
            // (Right inside it, there is only the shortest way out.)
            let out = clear.map_or_else(|| self.solids.out(p, girth, tall), |_| None);
            let free = |q: [f64; 3]| match (clear, out) {
                (Some(g), _) => !self.solids.stop(q, g, tall),
                (None, Some(o)) => (q[0] - p[0]) * o[0] + (q[2] - p[2]) * o[1] > 0.0,
                (None, None) => true,
            };
            let to = [p[0] + step[0], p[1], p[2] + step[1]];
            if free(to) {
                at = to;
                continue;
            }
            hit = true;
            // Round it by whichever side it was gone round last.
            'round: for turn in [0.4f64, 0.8, 1.2, 1.5] {
                for side in [self.side, -self.side] {
                    let (s, c) = (turn * side).sin_cos();
                    let q = [
                        p[0] + (step[0] * c + step[1] * s) * c.max(0.2),
                        p[1],
                        p[2] + (step[1] * c - step[0] * s) * c.max(0.2),
                    ];
                    if free(q) {
                        at = q;
                        self.side = side;
                        break 'round;
                    }
                }
            }
        }
        (at, hit)
    }

    /// Whether what is in the way, going `heading`, is a fence or a wall low
    /// enough to go over.
    pub(super) fn low_ahead(&self, heading: f64) -> bool {
        let p = self.you.at;
        let q = [p[0] + 0.7 * heading.sin(), p[1], p[2] + 0.7 * heading.cos()];
        self.low_from(q, heading)
    }

    /// The same of what is at `p`, and that there is room beyond it.
    pub(super) fn low_from(&self, p: [f64; 3], heading: f64) -> bool {
        let (x, z) = (p[0], p[2]);
        let beyond = [x + 1.6 * heading.sin(), p[1] + 1.0, z + 1.6 * heading.cos()];
        !self.solids.stop(beyond, 0.35, 1.2)
            && self.solids.stop([x, p[1], z], 0.35, 1.2)
            && !self.solids.stop([x, p[1] + 1.0, z], 0.35, 1.2)
    }
}
