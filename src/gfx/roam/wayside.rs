//! What there is along the branch roads between the villages: lamps to
//! light, and places to stop at. Where they stand is worked out from the
//! land itself, last of all, so that they keep clear of everything else.
//! How they look is in `rests.rs`, what comes of them in `parts/wayside`.

use super::survey::{Land, Place, Plan};
use super::ways::Lane;
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

/// A lamp by a lane, out until somebody comes by with a light.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Lamp {
    pub at: Place,
    /// Facing the lane.
    pub facing: f64,
    pub lane: usize,
    /// Its number along the lane: with the lane's, what saves know it by.
    pub n: usize,
}

/// What a place to stop at is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// A long view, and something to sit on.
    View,
    /// Five that sing.
    Song,
    /// A roof and a fire.
    Rest,
    /// A bell that something answers.
    Bell,
}

impl Kind {
    /// How far to each side the ground is trodden (m).
    pub fn floor(self) -> f64 {
        match self {
            Kind::View => 2.7,
            Kind::Song => 4.0,
            Kind::Rest => 4.2,
            Kind::Bell => 2.3,
        }
    }
}

/// In the order they are placed: the hardest to find room for first.
pub const KINDS: [Kind; 4] = [Kind::View, Kind::Song, Kind::Rest, Kind::Bell];

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Stop {
    pub kind: Kind,
    pub at: Place,
    /// Its front: towards the lane, or for a view, out over the land.
    pub facing: f64,
    pub lane: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Wayside {
    pub lamps: Vec<Lamp>,
    pub stops: Vec<Stop>,
}

impl Wayside {
    /// Where trees and rocks are taken away.
    pub fn kept_clear(&self) -> impl Iterator<Item = Place> + '_ {
        let round = |s: &Stop| {
            let at = s.at;
            (0..7).map(move |k| {
                let (s, c) = (k as f64 * TAU / 6.0).sin_cos();
                let r = if k == 6 { 0.0 } else { 4.6 };
                [at[0] + r * s, at[1], at[2] + r * c]
            })
        };
        let lamps = self.lamps.iter().map(|l| l.at);
        lamps.chain(self.stops.iter().flat_map(round))
    }
}

/// The first of a land's lanes that is not a village's street.
pub const FIRST: usize = 3;
/// About how far apart lamps stand (m), and how far from the lane's edge.
const APART: f64 = 92.0;
const OFF: f64 = 1.55;
/// The shortest lane that has them.
const SHORT: f64 = 200.0;

fn far(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// How far along a lane each of its points is.
pub fn along(lane: &Lane) -> Vec<f64> {
    let mut gone = 0.0;
    let mut all = vec![0.0];
    for w in lane.points.windows(2) {
        gone += far(w[0], w[1]);
        all.push(gone);
    }
    all
}

/// The place `d` metres along a lane, `right` of its middle, and which way
/// the lane goes there.
pub fn on(lane: &Lane, along: &[f64], d: f64, right: f64) -> (Place, f64) {
    let k = along.partition_point(|a| *a <= d).clamp(1, along.len() - 1);
    let (a, b) = (lane.points[k - 1], lane.points[k]);
    let u = ((d - along[k - 1]) / (along[k] - along[k - 1]).max(1e-6)).clamp(0.0, 1.0);
    let h = (b[0] - a[0]).atan2(b[2] - a[2]);
    let p: Place = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u);
    ([p[0] + right * h.cos(), p[1], p[2] - right * h.sin()], h)
}

pub(super) fn lay(land: &Land, plan: &Plan) -> Wayside {
    let mut out = Wayside::default();
    out.stops = stops(land, plan);
    out.lamps = lamps(land, plan, &out.stops);
    out
}

fn lamps(land: &Land, plan: &Plan, stops: &[Stop]) -> Vec<Lamp> {
    let ways = &land.geo.ways;
    let mut out: Vec<Lamp> = Vec::new();
    for (k, lane) in plan.lanes.iter().enumerate().skip(FIRST) {
        let gone = along(lane);
        let long = gone[gone.len() - 1];
        if long < SHORT {
            continue;
        }
        let count = (long / APART).round() as usize;
        for n in 0..count {
            let d = long * (n as f64 + 0.5) / count as f64;
            let side = if (n + k) % 2 == 0 { 1.0 } else { -1.0 };
            // On its own side if there is room, or across from it, or a
            // little further on.
            let spot = [0.0, 7.0, -7.0, 14.0, -14.0]
                .into_iter()
                .flat_map(|by| [(by, side), (by, -side)])
                .map(|(by, side)| {
                    let (at, h) = on(lane, &gone, d + by, side * (lane.half + OFF));
                    (land.on(at[0], at[2]), h - side * PI / 2.0)
                })
                .find(|(at, _)| {
                    let [x, _, z] = *at;
                    land.dry(x, z)
                        && land.geo.nearest(x, z).dist > 11.0
                        && ways.outside(x, z) > 8.0
                        && ways.near(x, z).is_none_or(|w| w.dist > w.half + 1.0)
                        && plan.signs.iter().all(|s| far(s.at, *at) > 12.0)
                        && plan.clear_of_all(*at, 7.0)
                        && plan.hoard.places().all(|p| far(p, *at) > 4.0)
                        && stops.iter().all(|s| far(s.at, *at) > 13.0)
                        && out.iter().all(|l| far(l.at, *at) > 34.0)
                });
            if let Some((at, facing)) = spot {
                out.push(Lamp {
                    at,
                    facing,
                    lane: k,
                    n,
                });
            }
        }
    }
    out
}

/// One of each kind, on the emptiest stretches that suit it.
fn stops(land: &Land, plan: &Plan) -> Vec<Stop> {
    let geo = &land.geo;
    let p = &plan.places;
    let busy: Vec<(Place, f64)> = (p.camps.iter().map(|q| (*q, 34.0)))
        .chain(p.ring.map(|q| (q, 40.0)))
        .chain(p.heights.iter().map(|q| (*q, 16.0)))
        .chain(p.shore.iter().map(|q| (*q, 12.0)))
        .chain([(plan.dares.arena, 48.0), (plan.ember, 30.0)])
        .chain(plan.dares.courses.iter().map(|c| (c.start, 24.0)))
        .chain(plan.hoard.places().map(|q| (q, 13.0)))
        .chain(plan.signs.iter().map(|s| (s.at, 16.0)))
        .chain(plan.villages.iter().map(|v| (v.at, 110.0)))
        .chain(plan.beacons.iter().map(|b| (*b, 42.0)))
        .collect();
    // Everywhere beside a lane with room for one.
    struct Room {
        stop: Stop,
        steep: f64,
        /// How far the nearest village or beacon is.
        lonely: f64,
        off: f64,
        /// Which stretch of its lane it is on, `STRETCH` metres each.
        stretch: usize,
    }
    const STRETCH: f64 = 36.0;
    let mut rooms = Vec::new();
    for (k, lane) in plan.lanes.iter().enumerate().skip(FIRST) {
        let gone = along(lane);
        let long = gone[gone.len() - 1];
        let mut d = 34.0;
        while d < long - 34.0 {
            for off in [9.0, 12.0, 16.0, 21.0] {
                for side in [1.0, -1.0] {
                    let (q, h) = on(lane, &gone, d, side * (lane.half + off));
                    // (What is quick to find out first: the height of the
                    // land takes far longer to work out.)
                    let own = geo.ways.near(q[0], q[2]);
                    if !busy.iter().all(|(b, r)| far(*b, q) > *r)
                        || own.is_some_and(|n| n.dist < n.half + 7.6)
                        || geo.nearest(q[0], q[2]).dist < 24.0
                    {
                        continue;
                    }
                    let at = land.on(q[0], q[2]);
                    let dry = |i: usize| {
                        let (s, c) = (i as f64 * TAU / 8.0).sin_cos();
                        land.dry(at[0] + 8.0 * s, at[2] + 8.0 * c)
                    };
                    if (at[1] - q[1]).abs() > 3.0 || !(0..8).all(dry) {
                        continue;
                    }
                    let steep = land.steep(at[0], at[2], 5.0);
                    if steep > 0.3 {
                        continue;
                    }
                    let near = plan.villages.iter().map(|v| v.at);
                    let lonely = near
                        .chain(plan.beacons.iter().copied())
                        .map(|b| far(b, at))
                        .fold(f64::MAX, f64::min);
                    rooms.push(Room {
                        stop: Stop {
                            kind: Kind::Rest,
                            at,
                            facing: h - side * PI / 2.0,
                            lane: k,
                        },
                        steep,
                        lonely,
                        off,
                        stretch: (d / STRETCH) as usize,
                    });
                }
            }
            d += 9.0;
        }
    }
    // Which way the land falls away furthest, and how much of it is seen.
    let view = |at: Place| -> (f64, f64) {
        let all: Vec<(f64, f64)> = (0..16)
            .map(|k| {
                let a = k as f64 * TAU / 16.0;
                let (s, c) = a.sin_cos();
                let drop: f64 = [(45.0, 0.5), (110.0, 1.0), (230.0, 1.0), (420.0, 0.7)]
                    .iter()
                    .map(|(r, w)| {
                        let (x, z) = (at[0] + r * s, at[2] + r * c);
                        let tall = if land.wooded(x, z) && *r < 120.0 {
                            9.0
                        } else {
                            0.0
                        };
                        w * (at[1] - land.over(x, z) - tall).clamp(-24.0, 40.0)
                    })
                    .sum();
                (a, drop)
            })
            .collect();
        // (Three ways side by side: a wide view, not a gap.)
        (0..16)
            .map(|k| {
                let sum = all[k].1 + 0.6 * (all[(k + 1) % 16].1 + all[(k + 15) % 16].1);
                (all[k].0, sum)
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or_default()
    };
    let mut out: Vec<Stop> = Vec::new();
    for kind in KINDS {
        let worth = |r: &Room, view_too: bool| {
            let at = r.stop.at;
            let mut w = r.lonely.min(420.0) / 420.0 - 5.0 * r.steep;
            w -= if land.wooded(at[0], at[2]) { 0.25 } else { 0.0 };
            // (What is only to be come across stands close by.)
            w -= 0.03 * (r.off - 9.0);
            if view_too {
                w += view(at).1 / 55.0;
            }
            w - if out.iter().any(|s| s.lane == r.stop.lane) {
                0.35
            } else {
                0.0
            }
        };
        let best = [270.0, 190.0, 120.0, 60.0].into_iter().find_map(|apart| {
            let mut fit: Vec<&Room> = (rooms.iter())
                .filter(|r| out.iter().all(|s| far(s.at, r.stop.at) > apart))
                .collect();
            if kind == Kind::View {
                // (A view is long to weigh up, and much the same from one
                // step to the next: one from each stretch, then all there
                // are on the best few.)
                let place = |r: &Room| (r.stop.lane, r.stretch);
                let mut one = fit.clone();
                one.dedup_by_key(|r| place(r));
                let mut one: Vec<_> = one.iter().map(|r| (worth(r, true), place(r))).collect();
                one.sort_by(|a, b| b.0.total_cmp(&a.0));
                one.truncate(4);
                fit.retain(|r| one.iter().any(|o| o.1 == place(r)));
            }
            fit.into_iter()
                .map(|r| (worth(r, kind == Kind::View), r))
                .max_by(|a, b| a.0.total_cmp(&b.0))
        });
        if let Some((_, r)) = best {
            let facing = if kind == Kind::View {
                view(r.stop.at).0
            } else {
                r.stop.facing
            };
            out.push(Stop {
                kind,
                facing,
                ..r.stop
            });
        }
    }
    out
}
