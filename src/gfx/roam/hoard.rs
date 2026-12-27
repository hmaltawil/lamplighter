//! Where a land keeps its chests and treasures: worked out from the land
//! itself, as its beacons are (`survey`), so that each is somewhere worth
//! the trouble. The land may be changed, and they find new places in it.

use super::survey::{Place, Plan};
use super::terrain::RouteGeo;
use super::ways::Ways;
use crate::route::Route;
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

/// How far from where you arrive anything is hidden (m).
const SPAN: f64 = 1500.0;
/// Between the points the land is felt out at.
const GRID: f64 = 36.0;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Chest {
    pub at: Place,
    /// 0 a plain one by the way, 1 one well hidden, 2 the land's great one.
    pub grand: usize,
    pub afloat: bool,
    /// Lights that lead to it from the road, for one with the eyes for them.
    pub trail: Vec<Place>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Hoard {
    pub chests: Vec<Chest>,
    /// The treasures but the last, which is in the great chest.
    pub treasures: Vec<Place>,
    /// Where the marks on the scraps of map are.
    pub buried: Vec<Place>,
}

impl Hoard {
    /// Where trees and rocks should be taken away.
    pub fn places(&self) -> impl Iterator<Item = Place> + '_ {
        let chests = self.chests.iter().map(|c| c.at);
        let trails = self.chests.iter().flat_map(|c| &c.trail);
        chests.chain(
            self.treasures
                .iter()
                .chain(&self.buried)
                .chain(trails)
                .copied(),
        )
    }
}

pub const CHESTS: usize = 10;
pub const LOOSE: usize = 5;
pub const BURIED: usize = 3;

/// A point of the land, and what it is like there.
#[derive(Clone, Copy)]
struct Spot {
    at: Place,
    /// From where you arrive, and from the nearest road or lane.
    r: f64,
    road: f64,
    forest: f64,
    /// Under water by this much (below nought: dry).
    deep: f64,
    /// Higher than the land about it by this much, near and wide.
    over: f64,
    crest: f64,
    /// Of what lies round it, how much is water.
    wet: f64,
}

fn far(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// Hide things in a land that is otherwise planned.
pub(super) fn hoard(geo: &RouteGeo, route: &Route, from: f64, plan: &Plan) -> Hoard {
    let level = geo.water_level;
    let deep = |h: f64| level.map_or(-1e3, |w| w - h);
    let start = plan.start;
    let ways = Ways::of(plan);
    let n = (2.0 * SPAN / GRID) as usize + 1;
    let place = |i: usize, j: usize| {
        // (Off the lattice a little, so nothing stands in rows.)
        let h = (i * 7919 + j * 104_729) as f64;
        let off = |k: f64| ((h * k).sin() * 0.5) * GRID * 0.7;
        (
            start[0] - SPAN + i as f64 * GRID + off(1.3),
            start[2] - SPAN + j as f64 * GRID + off(2.1),
        )
    };
    let felt: Vec<_> = (0..n * n)
        .map(|k| {
            let (x, z) = place(k % n, k / n);
            let s = geo.sample(x, z);
            ([x, s.h, z], s.forest)
        })
        .collect();
    let mut spots = Vec::new();
    for j in 5..n - 5 {
        for i in 5..n - 5 {
            let (at, forest) = felt[j * n + i];
            let r = far(at, start);
            // (Yards and villages have a forest below nought.)
            if !(70.0..SPAN).contains(&r) || forest < -0.01 {
                continue;
            }
            // Nor on a lane, nor at anyone's door.
            if ways.clears(at[0], at[2], 5.0) || ways.outside(at[0], at[2]) < 14.0 {
                continue;
            }
            let lane = ways.near(at[0], at[2]).map_or(f64::MAX, |n| n.dist);
            let round = |k: usize| {
                [
                    (0, k),
                    (k, 0),
                    (0, 2 * k),
                    (2 * k, 0),
                    (k, 2 * k),
                    (2 * k, k),
                    (0, 0),
                    (2 * k, 2 * k),
                ]
                .map(|(a, b)| felt[(j + b - k) * n + i + a - k].0)
            };
            let (near, wide) = (round(1), round(5));
            let over = |of: &[Place; 8]| at[1] - of.iter().map(|q| q[1]).sum::<f64>() / 8.0;
            spots.push(Spot {
                at,
                r,
                road: geo.nearest(at[0], at[2]).dist.min(lane),
                forest,
                deep: deep(at[1]),
                over: over(&near),
                crest: over(&wide),
                wet: near
                    .iter()
                    .chain(&wide)
                    .filter(|q| deep(q[1]) > 0.4)
                    .count() as f64
                    / 16.0,
            });
        }
    }
    let steep = |q: Place, r: f64| {
        (0..8)
            .map(|k| {
                let (s, c) = (k as f64 * TAU / 8.0).sin_cos();
                ((geo.sample(q[0] + r * s, q[2] + r * c).h - q[1]) / r).abs()
            })
            .fold(0.0, f64::max)
    };
    // Where other parts of the game have business.
    let p = &plan.places;
    let busy: Vec<Place> = p
        .kept_clear()
        .chain(p.heights.iter().chain(&p.shore).chain(&p.deep).copied())
        .chain(plan.dares.courses.iter().map(|c| c.start))
        .chain([plan.dares.arena])
        .collect();
    let mut taken: Vec<Place> = plan
        .beacons
        .iter()
        .chain([&plan.ember, &plan.start])
        .copied()
        .collect();
    // The best place by `worth` (none of its business if it gives none), at
    // least `apart` from all that is there already.
    let mut pick = |apart: f64, worth: &dyn Fn(&Spot) -> Option<f64>| -> Option<Place> {
        let mut all: Vec<_> = spots
            .iter()
            .filter_map(|s| Some((worth(s)?, s)))
            .filter(|(_, s)| taken.iter().all(|t| far(*t, s.at) > apart))
            .collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let clear = |q: Place| {
            busy.iter().all(|b| far(*b, q) > 16.0)
                && geo
                    .wonders
                    .iter()
                    .all(|w| (w.at[0] - q[0]).hypot(w.at[2] - q[2]) > f64::from(w.reach) + 3.0)
        };
        let s = all
            .iter()
            .take(60)
            .map(|(_, s)| s)
            .find(|s| clear(s.at) && (s.deep > 0.0 || steep(s.at, 2.5) < 0.62))
            .or(all.first().map(|(_, s)| s))?;
        taken.push(s.at);
        Some(s.at)
    };
    let dry = |s: &Spot| s.deep < -0.6;
    let on_land = |s: &Spot, road: f64| dry(s) && s.road > road;
    // Whatever else fails, somewhere in a field.
    let field = |s: &Spot| on_land(s, 25.0).then_some(-s.forest - 0.0004 * s.r);
    let floats = |s: &Spot, r: f64| (s.deep > 1.8 && s.wet > 0.85 && s.r < r).then_some(s.r);

    let mut out = Hoard::default();
    // The great chest first, for the best place: the furthest height.
    let great = pick(260.0, &|s| {
        (on_land(s, 60.0) && s.r > 500.0).then_some(s.crest * 1.4 + s.over + 0.012 * s.r)
    });
    // Two by the way, that anyone may come on.
    let by_way = |lo: f64, hi: f64| {
        move |s: &Spot| {
            (dry(s) && (13.0..38.0).contains(&s.road) && (lo..hi).contains(&s.r))
                .then_some(0.3 * s.over.abs().min(3.0) + s.forest.min(0.6) - 0.001 * s.r)
        }
    };
    let by_ways = [
        pick(60.0, &by_way(90.0, 330.0)),
        pick(120.0, &by_way(330.0, 800.0)),
        pick(160.0, &by_way(700.0, 1450.0)),
    ];
    // And six for those who leave it: the deepest woods, near and far; a
    // height; a shore with water all round, or a hollow; out on the water,
    // or the loneliest field; and wherever is furthest from any road.
    let woods = |lo: f64, hi: f64| {
        move |s: &Spot| (on_land(s, 45.0) && (lo..hi).contains(&s.r)).then_some(s.forest.min(1.0))
    };
    let hidden = [
        pick(130.0, &woods(180.0, 650.0)),
        pick(200.0, &woods(650.0, 1400.0)),
        pick(200.0, &|s| {
            (on_land(s, 40.0) && s.r < 1100.0).then_some(s.crest + 2.0 * s.over)
        }),
        pick(150.0, &|s| {
            (dry(s) && s.wet > 0.2 && s.deep > -9.0).then_some(s.wet + 0.002 * s.road.min(200.0))
        })
        .or_else(|| {
            pick(150.0, &|s| {
                (on_land(s, 40.0)).then_some(-s.crest - s.over - 0.004 * s.r)
            })
        }),
        pick(160.0, &|s| floats(s, 900.0)),
        pick(200.0, &|s| {
            on_land(s, 100.0).then_some(s.road.min(700.0) - 0.15 * s.r)
        }),
    ];
    // The treasures: one near enough to be the first, one on a crag, one in
    // the shallows or a dell, one in the air, one past the far woods.
    let first = pick(45.0, &|s| {
        (on_land(s, 24.0) && s.r < 260.0).then_some(-s.r * 0.01 + s.forest.min(0.5) + 0.2 * s.over)
    });
    let crag = pick(170.0, &|s| {
        (on_land(s, 40.0) && s.r > 250.0).then_some(3.0 * s.over + s.crest)
    });
    let shallows = pick(120.0, &|s| {
        ((0.15..0.75).contains(&s.deep) && s.r < 1300.0).then_some(s.wet - 0.0003 * s.r)
    })
    .or_else(|| {
        pick(120.0, &|s| {
            on_land(s, 50.0).then_some(-2.0 * s.over - s.crest)
        })
    });
    // Hung over the biggest drop there is, for a glider: no higher than one
    // with nothing made better can climb from below.
    let air = pick(140.0, &|s| {
        (s.r > 260.0 && s.r < 1000.0 && s.road > 40.0).then_some(-s.crest - 0.01 * s.r)
    })
    .map(|q| {
        let top = plan.beacons.get(1).map_or(q[1], |b| b[1]);
        let over = q[1].max(level.unwrap_or(f64::MIN)) + 24.0;
        [
            q[0],
            over.max((top - 0.16 * far(q, plan.beacons[1])).min(over + 2.0)),
            q[2],
        ]
    });
    let last = pick(200.0, &|s| {
        (on_land(s, 60.0) && (600.0..1350.0).contains(&s.r))
            .then_some(s.forest.min(1.0) + 0.0004 * s.r)
    });
    let mut or_field = |p: Option<Place>| p.or_else(|| pick(90.0, &field)).unwrap_or(start);
    out.treasures = [first, crag, shallows, air, last].map(&mut or_field).into();
    let mut chests: Vec<Chest> = Vec::new();
    for (k, p) in by_ways.into_iter().chain(hidden).chain([great]).enumerate() {
        chests.push(Chest {
            at: or_field(p),
            grand: match k {
                0..=2 => 0,
                9 => 2,
                _ => 1,
            },
            ..Default::default()
        });
    }
    // The marks on the maps: open ground, well apart.
    for (lo, hi) in [(140.0, 420.0), (400.0, 800.0), (750.0, 1300.0)] {
        let p = pick(110.0, &|s| {
            (on_land(s, 30.0) && (lo..hi).contains(&s.r) && s.forest < 0.4)
                .then_some(s.over.min(1.5) + 0.02 * s.crest.abs().min(30.0) - 0.3 * s.forest)
        });
        out.buried
            .push(p.or_else(|| pick(80.0, &field)).unwrap_or(start));
    }
    for c in &mut chests {
        if deep(c.at[1]) > 0.8 {
            c.afloat = true;
            c.at[1] = level.unwrap_or(c.at[1]);
        }
        if c.grand > 0 {
            c.trail = trail(geo, route, from, &ways, c.at);
        }
    }
    out.chests = chests;
    out
}

/// Lights from the nearest road or lane towards `to`, petering out short of
/// it.
fn trail(geo: &RouteGeo, route: &Route, from: f64, ways: &Ways, to: Place) -> Vec<Place> {
    let near = geo.nearest(to[0], to[2]);
    let p = if near.dist < 1e6 {
        route.at(near.d)
    } else {
        route.at(from)
    };
    let points = ways.lanes.iter().flat_map(|l| &l.points).copied();
    let p = points.fold(
        [p.x, 0.0, p.z],
        |a, b| {
            if far(b, to) < far(a, to) {
                b
            } else {
                a
            }
        },
    );
    let (dx, dz) = (to[0] - p[0], to[2] - p[2]);
    let away = dx.hypot(dz);
    if away < 40.0 {
        return Vec::new();
    }
    let count = ((away / 24.0) as usize).clamp(4, 9);
    // (Close enough together that from one you see the next.)
    let step = ((away - 22.0) / count as f64).min(34.0);
    (0..count)
        .map(|k| {
            let u = (12.0 + step * k as f64) / away;
            let bend = 0.10 * away.min(120.0) * (u * 7.0).sin() * (1.0 - u);
            let (x, z) = (
                p[0] + dx * u + bend * dz / away,
                p[2] + dz * u - bend * dx / away,
            );
            let h = geo.sample(x, z).h;
            [x, h.max(geo.water_level.unwrap_or(f64::MIN)), z]
        })
        .collect()
}
