//! Where a land's beacons stand: worked out from the land itself, by the
//! worker that builds it, so each is somewhere worth going.

use super::terrain::RouteGeo;
use crate::route::Route;
use serde::{Deserialize, Serialize};

/// A place in the land: east, up, north.
pub type Place = [f64; 3];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Plan {
    /// Where you arrive (on the road), and which way it heads there.
    pub start: Place,
    pub heading: f64,
    /// The beacons, in the order of [`crate::game::Trial`].
    pub beacons: Vec<Place>,
    /// Whether the third stands on water.
    pub afloat: bool,
    /// The rings from the hill to the fourth.
    pub rings: Vec<Place>,
    /// Where the flame for the fifth is fetched from.
    pub ember: Place,
    /// The wisps round the sixth.
    pub wisps: Vec<Place>,
}

struct Land {
    geo: RouteGeo,
}

impl Land {
    fn h(&self, x: f64, z: f64) -> f64 {
        self.geo.sample(x, z).h
    }
    /// How far under water (x, z) is; below nought on dry land.
    fn depth(&self, x: f64, z: f64) -> f64 {
        self.geo.water_level.map_or(-1e3, |w| w - self.h(x, z))
    }
    fn dry(&self, x: f64, z: f64) -> bool {
        self.depth(x, z) < -0.7
    }
    /// The steepest the ground is round (x, z), metres per metre.
    fn steep(&self, x: f64, z: f64, r: f64) -> f64 {
        let h = self.h(x, z);
        (0..8)
            .map(|k| {
                let a = k as f64 * std::f64::consts::TAU / 8.0;
                ((self.h(x + r * a.sin(), z + r * a.cos()) - h) / r).abs()
            })
            .fold(0.0, f64::max)
    }
    fn on(&self, x: f64, z: f64) -> Place {
        [x, self.h(x, z), z]
    }
}

fn far(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// Plan a land for one who arrives `from` metres along `route`.
pub fn plan(route: &Route, from: f64) -> Plan {
    let land = Land {
        geo: RouteGeo::new(route),
    };
    let geo = &land.geo;
    let p = route.at(from);
    let start = [p.x, p.ele, p.z];
    let beside = |d: f64, off: f64| {
        let q = route.at(d);
        (q.x + off * q.heading.cos(), q.z - off * q.heading.sin())
    };
    // By the road at `d`, on whichever side is dry and flattest.
    let by_road = |d: f64| -> Place {
        let mut best = (f64::MAX, start);
        for k in 0..14 {
            for off in [-13.0, 13.0, -17.0, 17.0] {
                let (x, z) = beside(d + 12.0 * k as f64, off);
                let mut bad = land.steep(x, z, 4.0) + 0.012 * k as f64;
                if !land.dry(x, z) || geo.nearest(x, z).dist < 11.0 {
                    bad += 50.0;
                }
                bad += geo.sample(x, z).forest.max(0.0) * 0.3;
                if bad < best.0 {
                    best = (bad, land.on(x, z));
                }
            }
        }
        best.1
    };
    let hearth = by_road(from + 55.0);

    // Every place round about, on rings.
    let mut round = Vec::new();
    for r in (120..=900).step_by(30) {
        let r = r as f64;
        let n = (r / 12.0).ceil().min(56.0) as usize;
        for k in 0..n {
            let a = k as f64 / n as f64 * std::f64::consts::TAU + r;
            round.push((r, land.on(start[0] + r * a.sin(), start[2] + r * a.cos())));
        }
    }

    // The hill: the highest there is within reach that can be stood on.
    let hill = round
        .iter()
        .filter(|(r, q)| (240.0..720.0).contains(r) && land.dry(q[0], q[2]))
        .filter(|(_, q)| geo.nearest(q[0], q[2]).dist > 30.0)
        .filter(|(_, q)| land.steep(q[0], q[2], 7.0) < 0.75)
        .max_by(|a, b| {
            let worth = |(r, q): &(f64, Place)| q[1] - 0.05 * r;
            worth(a).total_cmp(&worth(b))
        })
        .map_or(hearth, |x| x.1);

    // From there through the air: the way that falls furthest, clear of the
    // ground all along, to somewhere dry to land.
    let mut sky: Option<(f64, Place, Vec<Place>)> = None;
    for k in 0..40 {
        let a = k as f64 / 40.0 * std::f64::consts::TAU;
        for reach in [330.0, 420.0, 520.0] {
            let (x, z) = (hill[0] + reach * a.sin(), hill[2] + reach * a.cos());
            let end = land.on(x, z);
            if !land.dry(x, z)
                || land.steep(x, z, 5.0) > 0.5
                || geo.nearest(x, z).dist < 14.0
                || far(end, hearth) < 120.0
            {
                continue;
            }
            let mut rings = Vec::new();
            let mut lifted = 0.0f64;
            for i in 0..7 {
                let u = (i as f64 + 0.75) / 7.4;
                // Swinging a little from side to side.
                let off = 26.0 * (u * 9.0 + a).sin() * (1.0 - u);
                let q = (
                    hill[0] + (x - hill[0]) * u + off * a.cos(),
                    hill[2] + (z - hill[2]) * u - off * a.sin(),
                );
                let line = hill[1] + 7.0 + (end[1] + 9.0 - hill[1] - 7.0) * u;
                let ground = land.h(q.0, q.1).max(geo.water_level.unwrap_or(f64::MIN));
                // Over the treetops, or lower where there are none.
                let wooded = [(0.0, 0.0), (9.0, 0.0), (-9.0, 0.0), (0.0, 9.0), (0.0, -9.0)]
                    .iter()
                    .any(|d| geo.sample(q.0 + d.0, q.1 + d.1).forest > 0.15);
                let over = ground + if wooded { 17.0 } else { 9.5 };
                lifted += (over - line).max(0.0);
                rings.push([q.0, line.max(over), q.1]);
            }
            let fall = hill[1] - end[1];
            let worth = fall.min(0.16 * reach) - 1.5 * lifted + 0.01 * reach;
            if sky.as_ref().is_none_or(|s| worth > s.0) {
                sky = Some((worth, end, rings));
            }
        }
    }
    let (sky, rings) = sky.map_or((by_road(from + 400.0), Vec::new()), |s| (s.1, s.2));

    // Out on the water, or where there is none, deep in the woods.
    let taken = [hearth, hill, sky];
    let apart = |q: &Place, all: &[Place], d: f64| all.iter().all(|t| far(*q, *t) > d);
    let water = round
        .iter()
        .filter(|(r, q)| *r < 640.0 && land.depth(q[0], q[2]) > 1.6)
        .filter(|(_, q)| {
            (0..8).all(|k| {
                let a = k as f64 * std::f64::consts::TAU / 8.0;
                land.depth(q[0] + 55.0 * a.sin(), q[2] + 55.0 * a.cos()) > 1.0
            }) && geo
                .wonders
                .iter()
                .all(|w| (w.at[0] - q[0]).hypot(w.at[2] - q[2]) > w.reach as f64 + 18.0)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, q)| [q[0], geo.water_level.unwrap_or(q[1]), q[2]]);
    let afloat = water.is_some();
    let third = water.unwrap_or_else(|| {
        round
            .iter()
            .filter(|(r, q)| (260.0..620.0).contains(r) && land.dry(q[0], q[2]))
            .filter(|(_, q)| land.steep(q[0], q[2], 5.0) < 0.5 && apart(q, &taken, 200.0))
            .max_by(|a, b| {
                let worth = |(r, q): &(f64, Place)| geo.sample(q[0], q[2]).forest - 0.0006 * r;
                worth(a).total_cmp(&worth(b))
            })
            .map_or(by_road(from + 700.0), |x| x.1)
    });

    // Down the road: a flame to carry from one end to the other.
    let ember = by_road(from + 190.0);
    let courier = by_road(from + 1450.0);

    // Wisps in a meadow.
    let taken = [hearth, hill, sky, third, ember];
    let sixth = round
        .iter()
        .filter(|(r, q)| (150.0..560.0).contains(r) && land.dry(q[0], q[2]))
        .filter(|(_, q)| geo.nearest(q[0], q[2]).dist > 45.0 && apart(q, &taken, 130.0))
        .min_by(|a, b| {
            let bad = |(r, q): &(f64, Place)| {
                land.steep(q[0], q[2], 20.0) * 2.0
                    + geo.sample(q[0], q[2]).forest.max(0.0)
                    + 0.0008 * r
            };
            bad(a).total_cmp(&bad(b))
        })
        .map_or(by_road(from + 900.0), |x| x.1);
    let mut wisps = Vec::new();
    let mut k = 0;
    while wisps.len() < 12 && k < 200 {
        let a = k as f64 * 2.399_963;
        let r = 13.0 + 4.6 * (k as f64).sqrt() * 2.1;
        let (x, z) = (sixth[0] + r * a.sin(), sixth[2] + r * a.cos());
        if land.dry(x, z) && land.steep(x, z, 3.0) < 1.0 {
            wisps.push([x, land.h(x, z), z]);
        }
        k += 1;
    }

    Plan {
        start,
        heading: p.heading,
        beacons: vec![hearth, hill, third, sky, courier, sixth],
        afloat,
        rings,
        ember,
        wisps,
    }
}

/// Across the map, and how many squares a side.
pub const MAP_SPAN: f64 = 4200.0;
pub const MAP_SIDE: usize = 150;

/// The land from above, round where you arrive: for each square, north to
/// south and west to east, its height (m) and how wooded it is; under water
/// the height is how deep, below nought, and the woods -1.
pub fn map(route: &Route, from: f64) -> Vec<f32> {
    let geo = RouteGeo::new(route);
    let p = route.at(from);
    let square = MAP_SPAN / MAP_SIDE as f64;
    let mut out = Vec::with_capacity(MAP_SIDE * MAP_SIDE * 2);
    for j in 0..MAP_SIDE {
        for i in 0..MAP_SIDE {
            let x = p.x - MAP_SPAN / 2.0 + (i as f64 + 0.5) * square;
            let z = p.z + MAP_SPAN / 2.0 - (j as f64 + 0.5) * square;
            let s = geo.sample(x, z);
            let deep = geo.water_level.map_or(-1.0, |w| w - s.h);
            if deep > 0.0 {
                out.extend([-deep as f32, -1.0]);
            } else {
                out.extend([s.h as f32, s.forest.max(0.0) as f32]);
            }
        }
    }
    out
}
