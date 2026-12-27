//! The trials of a land: where their gates stand, laid out from the land
//! itself by the worker that builds it; and the ground its great dark is
//! met on.

use super::survey::{Land, Place, Places};
use crate::parts::dares::night::RING;
use crate::parts::dares::trials::{By, Course, Gate};
use crate::route::Route;
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

/// Everything here that a land's plan carries.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Dares {
    pub courses: Vec<Course>,
    /// Where the great one is met.
    pub arena: Place,
}

impl Dares {
    /// Where trees are taken away.
    pub fn kept_clear(&self) -> Vec<Place> {
        let a = self.arena;
        let mut all = vec![a];
        for (r, n) in [(6.0, 6), (12.0, 10), (18.0, 16)] {
            for k in 0..n {
                let t = k as f64 / n as f64 * TAU;
                all.push([a[0] + r * t.sin(), a[1], a[2] + r * t.cos()]);
            }
        }
        for c in &self.courses {
            all.push(c.start);
            if c.by == By::Foot {
                all.extend(c.gates.iter().map(|g| g.at));
            }
        }
        all
    }
}

fn far(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

/// Gates at `places`, each facing the way from the last to the next.
fn gates(start: Place, places: &[Place], r: f64) -> Vec<Gate> {
    let n = places.len();
    (0..n)
        .map(|k| {
            let before = if k > 0 { places[k - 1] } else { start };
            let next = places[(k + 1).min(n - 1)];
            let (dx, dz) = (next[0] - before[0], next[2] - before[2]);
            Gate {
                at: places[k],
                heading: dx.atan2(dz),
                climb: ((next[1] - before[1]) / dx.hypot(dz).max(1.0)).atan(),
                r,
            }
        })
        .collect()
}

fn length(start: Place, gates: &[Gate]) -> f64 {
    let mut last = start;
    let mut all = 0.0;
    for g in gates {
        all += far(last, g.at).hypot(g.at[1] - last[1]);
        last = g.at;
    }
    all
}

/// Lay out a land's trials. `beacons` are as in [`super::survey::Plan`].
pub(super) fn lay(
    land: &Land,
    route: &Route,
    from: f64,
    beacons: &[Place],
    afloat: bool,
    places: &Places,
) -> Dares {
    let mut courses = Vec::new();
    courses.extend(flight(land, beacons));
    courses.extend(race(land, beacons[0]).or_else(|| stage(route, from)));
    let water = if afloat {
        regatta(land, beacons[2])
    } else {
        None
    };
    courses.extend(water.or_else(|| climb(land, beacons[0], beacons[1])));
    Dares {
        courses,
        arena: arena(land, beacons[5], places),
    }
}

/// Down the wind from another height than the beacon's own.
fn flight(land: &Land, beacons: &[Place]) -> Option<Course> {
    let hill = beacons[1];
    let mut tops: Vec<(f64, Place)> = Vec::new();
    for r in (0..=600).step_by(40) {
        let r = r as f64;
        let n = (r / 14.0).ceil().clamp(1.0, 40.0) as usize;
        for k in 0..n {
            let a = k as f64 / n as f64 * TAU + r;
            let q = land.on(hill[0] + r * a.sin(), hill[2] + r * a.cos());
            let apart = beacons.iter().all(|b| far(*b, q) > 26.0);
            let open = apart && land.geo.ways.outside(q[0], q[2]) > 40.0;
            if open && land.dry(q[0], q[2]) && land.steep(q[0], q[2], 5.0) < 0.8 {
                tops.push((q[1] - 0.025 * r, q));
            }
        }
    }
    tops.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut best: Option<(f64, Place, Vec<Place>)> = None;
    for (_, top) in tops.iter().take(6) {
        for k in 0..36 {
            let a = k as f64 / 36.0 * TAU;
            for reach in [420.0, 540.0, 660.0] {
                let (s, c) = a.sin_cos();
                let bend = 60.0 * if k % 2 == 0 { 1.0 } else { -1.0 };
                let place = |u: f64| {
                    // A long curve, with a swing from side to side in it.
                    let off = bend * (u * PI).sin() + 24.0 * (u * 13.0).sin() * (u * 4.0).min(1.0);
                    (
                        top[0] + reach * u * s + off * c,
                        top[2] + reach * u * c - off * s,
                    )
                };
                let (x, z) = place(1.0);
                if !land.dry(x, z) || land.steep(x, z, 5.0) > 0.5 {
                    continue;
                }
                let end = land.on(x, z);
                let mut rings = Vec::new();
                let mut lifted = 0.0f64;
                const N: usize = 11;
                for i in 0..N {
                    let u = (i as f64 + 0.8) / (N as f64 - 0.2);
                    let (x, z) = place(u);
                    let line = top[1] + 7.0 + (end[1] - top[1]) * u;
                    let clear = land.over(x, z) + if land.wooded(x, z) { 17.0 } else { 9.0 };
                    lifted += (clear - line).max(0.0);
                    // High and low by turns: a dive, then a gust.
                    let wave = if i % 3 == 1 { -2.5 } else { 1.5 };
                    rings.push([x, (line + wave).max(clear), z]);
                }
                let fall = top[1] - end[1];
                let worth = fall.min(0.13 * reach) - 1.2 * lifted + 0.02 * reach;
                if best.as_ref().is_none_or(|b| worth > b.0) {
                    best = Some((worth, *top, rings));
                }
            }
        }
    }
    let (_, start, rings) = best?;
    let gates = gates(start, &rings, 5.0);
    Some(Course {
        by: By::Glider,
        start,
        heading: heading(start, rings[0]),
        par: 2.0 + length(start, &gates) / 17.0,
        gates,
    })
}

fn heading(a: Place, b: Place) -> f64 {
    (b[0] - a[0]).atan2(b[2] - a[2])
}

/// A mail rider's stage along the lanes between the villages.
fn race(land: &Land, near: Place) -> Option<Course> {
    let ways = &land.geo.ways;
    let mut best: Option<(f64, Vec<Place>, f64)> = None;
    // (The first three are the villages' own streets.)
    for lane in ways.lanes.iter().skip(3) {
        for back in [false, true] {
            let mut points = lane.points.clone();
            if back {
                points.reverse();
            }
            let open = |p: &Place| ways.outside(p[0], p[2]) > 45.0;
            let Some(first) = points.iter().position(open) else {
                continue;
            };
            // Gates 72 m apart, till the lane or the stage ends.
            let mut places = vec![points[first]];
            let mut gone = 0.0;
            let mut turned = 0.0;
            for w in points[first..].windows(3) {
                let ahead = heading(w[0], w[1]);
                turned += wrap(heading(w[1], w[2]) - ahead).abs();
                gone += far(w[0], w[1]);
                if gone >= 72.0 * places.len() as f64 && places.len() < 15 {
                    let k = places.len();
                    let off = [0.5, -0.5, 0.0, 0.5, -0.4, 0.0][k % 6] * (lane.half - 0.6);
                    let (s, c) = ahead.sin_cos();
                    places.push([w[1][0] + off * c, w[1][1], w[1][2] - off * s]);
                }
            }
            if places.len() < 9 {
                continue;
            }
            let worth = places.len() as f64 + turned.min(8.0) - far(places[0], near) / 250.0;
            if best.as_ref().is_none_or(|b| worth > b.0) {
                best = Some((worth, places, lane.half));
            }
        }
    }
    let (_, mut places, half) = best?;
    let start = places.remove(0);
    let gates = gates(start, &places, half.max(2.4));
    Some(Course {
        by: By::Horse,
        start,
        heading: heading(start, places[0]),
        // (A gallop lasts 14 seconds, and lanes bend: the rest is cantered.)
        par: 3.0 + length(start, &gates) / 12.2,
        gates,
    })
}

/// The same along the main road, where there are no lanes: back along the road from where you arrive, its
/// gates now to one side and now to the other.
fn stage(route: &Route, from: f64) -> Option<Course> {
    let begin = from - 70.0;
    let on = |d: f64, off: f64| -> Place {
        let q = route.at(d);
        [
            q.x + off * q.heading.cos(),
            q.ele,
            q.z - off * q.heading.sin(),
        ]
    };
    let mut places = Vec::new();
    for k in 1..=13 {
        let d = begin - 76.0 * k as f64;
        let off = [2.6, -2.2, 0.4, 2.8, -2.8, -0.6, 2.0][k % 7];
        places.push(on(d, off));
    }
    let start = on(begin, 0.0);
    let gates = gates(start, &places, 2.5);
    Some(Course {
        by: By::Horse,
        start,
        heading: wrap(route.at(begin).heading + PI),
        // (A gallop lasts 14 seconds; the rest is cantered.)
        par: 2.0 + length(start, &gates) / 12.6,
        gates,
    })
}

/// Round the beacon on the water, now near and now far out.
fn regatta(land: &Land, raft: Place) -> Option<Course> {
    const N: usize = 13;
    let clear = |x: f64, z: f64| {
        land.depth(x, z) > 1.3
            && land
                .geo
                .wonders
                .iter()
                .all(|w| (w.at[0] - x).hypot(w.at[2] - z) > w.reach as f64 + 9.0)
    };
    let level = raft[1];
    let at = |k: usize, r: f64| -> Place {
        let a = k as f64 / N as f64 * TAU;
        [raft[0] + r * a.sin(), level, raft[2] + r * a.cos()]
    };
    let mut out: Vec<f64> = (0..N)
        .map(|k| {
            let mut far = 0.0;
            let mut r = 22.0;
            while r <= 165.0 {
                let [x, _, z] = at(k, r);
                if !clear(x, z) {
                    break;
                }
                far = r;
                r += 6.0;
            }
            // In and out by turns.
            (far * if k % 2 == 0 { 0.92 } else { 0.6 }).clamp(18.0, 150.0)
        })
        .collect();
    // Water all the way from each to the next, with room to turn: drawn in
    // until there is.
    for _ in 0..60 {
        let mut dry = false;
        for k in 0..N {
            let next = (k + 1) % N;
            let (a, b) = (at(k, out[k]), at(next, out[next]));
            let ok = (0..=20).all(|i| {
                let u = -0.12 + 1.24 * i as f64 / 20.0;
                let (x, z) = (a[0] + (b[0] - a[0]) * u, a[2] + (b[2] - a[2]) * u);
                let turn = [(0.0, 0.0), (9.0, 0.0), (-9.0, 0.0), (0.0, 9.0), (0.0, -9.0)];
                turn.iter().all(|t| clear(x + t.0, z + t.1))
            });
            if !ok {
                dry = true;
                let far = if out[k] > out[next] { k } else { next };
                out[far] = (out[far] * 0.93).max(16.0);
            }
        }
        if !dry {
            break;
        }
    }
    let mut places: Vec<Place> = (0..N).map(|k| at(k, out[k])).collect();
    let start = places.remove(0);
    places.push(start);
    let far_enough = (0..places.len()).all(|k| {
        let a = if k == 0 { start } else { places[k - 1] };
        far(a, places[k]) > 9.0
    });
    if !far_enough {
        return None;
    }
    let gates = gates(start, &places, 4.6);
    Some(Course {
        by: By::Boat,
        start,
        heading: heading(start, places[0]),
        par: 4.0 + length(start, &gates) / 12.5,
        gates,
    })
}

/// How much of the ground about (x, z), `r` round, is built on: in a village,
/// or in the yard of a house by the road. None at all is 0.
fn built(land: &Land, x: f64, z: f64, r: f64) -> f64 {
    let at = [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)];
    let yards = at
        .iter()
        .filter(|a| land.geo.sample(x + a.0, z + a.1).forest < -0.01)
        .count();
    yards as f64 / 5.0 + ((r - land.geo.ways.outside(x, z)) / r).clamp(0.0, 1.0)
}

/// Open ground to set off from, near `foot` and on the side towards `hill`.
fn clear_of_houses(land: &Land, foot: Place, hill: Place) -> Place {
    let mut best = (f64::MAX, foot);
    for r in (16..=120).step_by(8) {
        let r = r as f64;
        for k in 0..24 {
            let a = k as f64 / 24.0 * TAU;
            let q = land.on(foot[0] + r * a.sin(), foot[2] + r * a.cos());
            if !land.dry(q[0], q[2]) {
                continue;
            }
            // (Nor straight into a village from there.)
            let (s, c) = heading(q, hill).sin_cos();
            let ahead: f64 = (1..=6)
                .map(|i| {
                    built(
                        land,
                        q[0] + 11.0 * i as f64 * s,
                        q[2] + 11.0 * i as f64 * c,
                        6.0,
                    )
                })
                .sum();
            let bad = 400.0 * built(land, q[0], q[2], 9.0)
                + 60.0 * ahead
                + 30.0 * land.steep(q[0], q[2], 5.0)
                + 1.5 * r
                + far(q, hill);
            if bad < best.0 {
                best = (bad, q);
            }
        }
    }
    best.1
}

/// Up to the hilltop on foot, by the way that is easiest gone.
fn climb(land: &Land, foot: Place, hill: Place) -> Option<Course> {
    let foot = clear_of_houses(land, foot, hill);
    let whole = far(foot, hill);
    let a = heading(foot, hill);
    let (s, c) = a.sin_cos();
    // An end short of the beacon at the top.
    let end = whole - 11.0;
    let rows = (end / 34.0).round().clamp(4.0, 16.0) as usize;
    const WIDE: i32 = 8;
    let at = |row: usize, j: i32| -> Place {
        let u = row as f64 / rows as f64;
        let along = end * u;
        let off = j as f64 * 11.0 * (u * PI).sin();
        land.on(foot[0] + along * s + off * c, foot[2] + along * c - off * s)
    };
    let cost = |a: Place, b: Place| {
        let d = far(a, b).max(1.0);
        let mut most = 0.0f64;
        let mut wet = 0.0;
        let mut last = a[1];
        for i in 1..=5 {
            let u = i as f64 / 5.0;
            let (x, z) = (a[0] + (b[0] - a[0]) * u, a[2] + (b[2] - a[2]) * u);
            let h = land.h(x, z);
            most = most.max((h - last).abs() / (d / 5.0));
            last = h;
            if !land.dry(x, z) {
                wet += 60.0;
            }
            // (Round the houses, not into them.)
            wet += 60.0 * built(land, x, z, 6.0);
        }
        d * (1.0 + 2.5 * most * most) + wet
    };
    let wide = (2 * WIDE + 1) as usize;
    let mut best = vec![vec![(f64::MAX, 0usize); wide]; rows + 1];
    best[0].iter_mut().for_each(|b| b.0 = 0.0);
    for row in 1..=rows {
        for j in 0..wide {
            for i in 0..wide {
                if i.abs_diff(j) > 2 {
                    continue;
                }
                let way = cost(at(row - 1, i as i32 - WIDE), at(row, j as i32 - WIDE));
                let all = best[row - 1][i].0 + way;
                if all < best[row][j].0 {
                    best[row][j] = (all, i);
                }
            }
        }
    }
    let mut j = WIDE as usize;
    let mut places = Vec::new();
    for row in (1..=rows).rev() {
        places.push(at(row, j as i32 - WIDE));
        j = best[row][j].1;
    }
    places.reverse();
    let start = at(0, 0);
    let gates = gates(start, &places, 2.6);
    // Uphill is slower: see `Game::walk`.
    let mut par = 6.0;
    let mut last = start;
    for g in &gates {
        let d = far(last, g.at).max(1.0);
        let up = (g.at[1] - last[1]) / d;
        par += d / (9.8 * (1.0 - 0.45 * (up - 0.25).max(0.0)).clamp(0.18, 1.0));
        last = g.at;
    }
    Some(Course {
        by: By::Foot,
        start,
        heading: heading(start, places[0]),
        gates,
        par,
    })
}

/// The most level of the open places; failing that, by the wisps' beacon.
fn arena(land: &Land, by: Place, places: &Places) -> Place {
    let bad = |q: &Place| {
        let mut bad = land.steep(q[0], q[2], 9.0) + land.steep(q[0], q[2], RING);
        // (Villages are left in peace.)
        bad += (90.0 - land.geo.ways.outside(q[0], q[2])).max(0.0);
        bad += 0.4 * land.geo.sample(q[0], q[2]).forest.max(0.0);
        for i in 0..10 {
            let a = i as f64 / 10.0 * TAU;
            let (x, z) = (q[0] + 21.0 * a.sin(), q[2] + 21.0 * a.cos());
            if !land.dry(x, z) {
                bad += 5.0;
            }
            let lane = land.geo.ways.near(x, z);
            if land.geo.nearest(x, z).dist < 9.0 || lane.is_some_and(|n| n.dist < 5.0) {
                bad += 2.0;
            }
        }
        bad
    };
    let beside = [30.0, 45.0, 60.0].into_iter().flat_map(|r| {
        (0..16).map(move |k| {
            let a = k as f64 / 16.0 * TAU;
            (by[0] + r * a.sin(), by[2] + r * a.cos())
        })
    });
    let beside = beside.map(|(x, z)| (bad(&land.on(x, z)) + 0.6, land.on(x, z)));
    let open = places.camps.iter().map(|q| (bad(q), *q));
    open.chain(beside)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(by, |b| b.1)
}
