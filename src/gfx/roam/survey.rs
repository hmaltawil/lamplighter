//! Where a land's beacons stand: worked out from the land itself, by the
//! worker that builds it, so each is somewhere worth going.

use super::hoard::{self, Hoard};
use super::terrain::RouteGeo;
use super::ways::{Lane, Sign, Village};
use crate::route::Route;
use crate::scenery::Planting;
use serde::{Deserialize, Serialize};

/// A place in the land: east, up, north.
pub type Place = [f64; 3];

/// Somewhere beside a road, facing it.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Spot {
    pub at: Place,
    pub facing: f64,
}

/// Room for the other parts of the game, well apart from the beacons and
/// each other. Each kind is one part's to use: see DESIGN.md.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Places {
    /// For traders: the first a little way from where you arrive.
    pub market: Vec<Spot>,
    /// For the people of the land.
    pub folk: Vec<Spot>,
    /// Flat open ground away from roads.
    pub camps: Vec<Place>,
    /// All over the land, nearest first.
    pub wild: Vec<Place>,
    /// High ground.
    pub heights: Vec<Place>,
    /// At the water's edge, and out on it (at the water's level).
    pub shore: Vec<Place>,
    pub deep: Vec<Place>,
    /// The First Lamp's ring, in the last land only: open, level ground
    /// some 24 m across, not far from where you arrive.
    pub ring: Option<Place>,
}

impl Places {
    /// Where trees are taken away. (The villages, where the traders and the
    /// people are, are clear already.)
    pub fn kept_clear(&self) -> impl Iterator<Item = Place> + '_ {
        self.camps.iter().copied().chain(self.ring)
    }
}

/// How far from its middle a current runs (m).
pub const CURRENT_RUNS: f64 = 54.0;

impl Plan {
    /// Whether a place is `r` away from the beacons, the traders and the
    /// rest that every land has.
    pub fn clear_of_all(&self, q: Place, r: f64) -> bool {
        (self.beacons.iter().chain(&self.rings))
            .chain([&self.start, &self.ember])
            .chain(self.places.market.iter().map(|s| &s.at))
            .all(|t| (t[0] - q[0]).hypot(t[2] - q[2]) > r)
    }

    /// The middle of the water where a current runs, too strong for the
    /// first boat, if this land has one.
    pub fn current(&self) -> Option<Place> {
        let far = |q: &Place| (q[0] - self.start[0]).hypot(q[2] - self.start[2]);
        (self.places.deep.iter().copied())
            .filter(|q| self.clear_of_all(*q, 95.0))
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// `at`, or the nearest place to it out of the current: for what must be
    /// reached in any boat.
    pub fn out_of_current(&self, at: Place) -> Place {
        let still = CURRENT_RUNS + 8.0;
        let Some(mid) = self.current() else { return at };
        let (x, z) = (at[0] - mid[0], at[2] - mid[2]);
        if x.hypot(z) >= still {
            return at;
        }
        let a = x.atan2(z);
        [mid[0] + still * a.sin(), at[1], mid[2] + still * a.cos()]
    }
}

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
    #[serde(default)]
    pub places: Places,
    #[serde(default)]
    pub dares: super::courses::Dares,
    #[serde(default)]
    pub hoard: Hoard,
    #[serde(default)]
    pub wayside: super::wayside::Wayside,
    /// The branch roads (the first three are the villages' streets), the
    /// villages, the signposts, and where lamps stand (east and north).
    #[serde(default)]
    pub lanes: Vec<Lane>,
    #[serde(default)]
    pub villages: Vec<Village>,
    #[serde(default)]
    pub signs: Vec<Sign>,
    #[serde(default)]
    pub lamps: Vec<[f64; 2]>,
}

pub(super) struct Land {
    pub(super) geo: RouteGeo,
}

impl Land {
    pub(super) fn h(&self, x: f64, z: f64) -> f64 {
        self.geo.sample(x, z).h
    }
    /// How far under water (x, z) is; below nought on dry land.
    pub(super) fn depth(&self, x: f64, z: f64) -> f64 {
        self.geo.water_level.map_or(-1e3, |w| w - self.h(x, z))
    }
    pub(super) fn dry(&self, x: f64, z: f64) -> bool {
        self.depth(x, z) < -0.7
    }
    /// The steepest the ground is round (x, z), metres per metre.
    pub(super) fn steep(&self, x: f64, z: f64, r: f64) -> f64 {
        let h = self.h(x, z);
        (0..8)
            .map(|k| {
                let a = k as f64 * std::f64::consts::TAU / 8.0;
                ((self.h(x + r * a.sin(), z + r * a.cos()) - h) / r).abs()
            })
            .fold(0.0, f64::max)
    }
    pub(super) fn on(&self, x: f64, z: f64) -> Place {
        [x, self.h(x, z), z]
    }
    /// The top of the land, or of the water over it.
    pub(super) fn over(&self, x: f64, z: f64) -> f64 {
        self.h(x, z).max(self.geo.water_level.unwrap_or(f64::MIN))
    }
    pub(super) fn wooded(&self, x: f64, z: f64) -> bool {
        [(0.0, 0.0), (9.0, 0.0), (-9.0, 0.0), (0.0, 9.0), (0.0, -9.0)]
            .iter()
            .any(|d| self.geo.sample(x + d.0, z + d.1).forest > 0.15)
    }
}

fn far(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// Plan a land for one who arrives `from` metres along `route`.
pub fn plan(route: &Route, from: f64) -> Plan {
    let mut land = Land {
        geo: RouteGeo::bare(route),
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

    // The beacons are where they always were; now the roads and villages
    // are laid round them, and everything stands on the ground as it is then.
    let mut laid = land.geo.settle();
    let geo = &land.geo;
    let ground = |p: &mut Place| p[1] = land.h(p[0], p[2]);
    let mut beacons = vec![hearth, hill, third, sky, courier, sixth];
    for (k, b) in beacons.iter_mut().enumerate() {
        if k != 2 || !afloat {
            ground(b);
        }
    }
    let mut ember = ember;
    ground(&mut ember);
    wisps.iter_mut().for_each(ground);
    for v in &mut laid.villages {
        ground(&mut v.at);
        ground(&mut v.shop.at);
        for s in v.stands.iter_mut().chain(&mut v.doors) {
            ground(&mut s.at);
        }
    }
    for s in &mut laid.signs {
        ground(&mut s.at);
    }
    let off_ways = |q: &Place, r: f64| {
        !geo.ways
            .near(q[0], q[2])
            .is_some_and(|n| n.dist < n.half + r)
            && geo.ways.outside(q[0], q[2]) > r + 4.0
    };

    // Room for the rest of the game, taken in turn so that no two are close.
    let mut taken = vec![hearth, hill, third, sky, ember, courier, sixth, start];
    let mut places = Places::default();
    // Traders and people are in the villages: the first village's first.
    let spot = |s: &super::ways::Stand| Spot {
        at: s.at,
        facing: s.heading,
    };
    places.market = laid.villages.iter().map(|v| spot(&v.shop)).collect();
    for (v, n) in [
        (0, 0),
        (1, 0),
        (0, 1),
        (2, 0),
        (0, 2),
        (1, 1),
        (2, 1),
        (1, 2),
        (2, 2),
        (0, 3),
    ] {
        places
            .folk
            .extend(laid.villages.get(v).map(|v| spot(&v.stands[n])));
    }
    taken.extend(laid.villages.iter().map(|v| v.at));
    let hollow = |q: &Place, r: f64| {
        let round = (0..8).map(|k| {
            let a = k as f64 * std::f64::consts::TAU / 8.0;
            land.h(q[0] + r * a.sin(), q[2] + r * a.cos())
        });
        q[1] - round.sum::<f64>() / 8.0
    };
    if route.scenery.spec().planting == Planting::Winter {
        // Level, open, and in sight of the water.
        let shore = |q: &Place| {
            (1..13)
                .map(|k| k as f64 * 20.0)
                .find(|r| {
                    (0..12).any(|k| {
                        let a = k as f64 * std::f64::consts::TAU / 12.0;
                        land.depth(q[0] + r * a.sin(), q[2] + r * a.cos()) > 0.0
                    })
                })
                .unwrap_or(400.0)
        };
        places.ring = round
            .iter()
            .filter(|(r, q)| (150.0..600.0).contains(r) && land.dry(q[0], q[2]))
            .filter(|(_, q)| geo.nearest(q[0], q[2]).dist > 24.0)
            .filter(|(_, q)| off_ways(q, 16.0) && apart(q, &taken, 60.0))
            .map(|(r, q)| {
                let wood = geo.sample(q[0], q[2]).forest.max(0.0);
                let steep = land
                    .steep(q[0], q[2], 12.0)
                    .max(land.steep(q[0], q[2], 6.0));
                (4.0 * steep + wood + 0.003 * shore(q) + 0.0006 * r, *q)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1);
        taken.extend(places.ring);
    }
    let mut open: Vec<(f64, Place)> = round
        .iter()
        .filter(|(r, q)| (170.0..900.0).contains(r) && land.dry(q[0], q[2]))
        .filter(|(_, q)| geo.nearest(q[0], q[2]).dist > 32.0)
        .map(|(r, q)| {
            let wood = geo.sample(q[0], q[2]).forest.max(0.0);
            (land.steep(q[0], q[2], 13.0) + 0.35 * wood + 0.0002 * r, *q)
        })
        .filter(|b| b.0 < 0.75)
        .collect();
    open.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, q) in open {
        if places.camps.len() < 8 && off_ways(&q, 14.0) && apart(&q, &taken, 95.0) {
            taken.push(q);
            places.camps.push(q);
        }
    }
    let mut high: Vec<(f64, Place)> = round
        .iter()
        .filter(|(r, q)| *r > 150.0 && land.dry(q[0], q[2]))
        .filter(|(_, q)| land.steep(q[0], q[2], 4.0) < 0.7)
        .map(|(_, q)| (hollow(q, 60.0), *q))
        .filter(|h| h.0 > 1.5)
        .collect();
    high.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, q) in high {
        if places.heights.len() < 10 && off_ways(&q, 3.0) && apart(&q, &taken, 90.0) {
            taken.push(q);
            places.heights.push(q);
        }
    }
    if let Some(level) = geo.water_level {
        for (_, q) in &round {
            let deep = land.depth(q[0], q[2]);
            let afloat = [q[0], level, q[2]];
            if deep > 1.4 && places.deep.len() < 16 && apart(&afloat, &taken, 70.0) {
                taken.push(afloat);
                places.deep.push(afloat);
            } else if (-1.6..0.1).contains(&deep)
                && places.shore.len() < 20
                && apart(q, &taken, 35.0)
            {
                taken.push(*q);
                places.shore.push(*q);
            }
        }
    }
    // (By the golden angle: evenly spread, thinner further out.)
    let mut k = 0;
    while places.wild.len() < 150 && k < 420 {
        let (r, a) = (38.0 * (k as f64 + 0.8).sqrt(), k as f64 * 2.399_963);
        let q = land.on(start[0] + r * a.sin(), start[2] + r * a.cos());
        k += 1;
        if land.dry(q[0], q[2])
            && land.steep(q[0], q[2], 2.5) < 0.9
            && geo.nearest(q[0], q[2]).dist > 7.0
            && off_ways(&q, 3.0)
            && apart(&q, &taken, 12.0)
        {
            places.wild.push(q);
        }
    }

    let dares = super::courses::lay(&land, route, from, &beacons, afloat, &places);
    let mut plan = Plan {
        start,
        heading: p.heading,
        beacons,
        dares,
        afloat,
        rings,
        ember,
        wisps,
        places,
        lanes: geo.ways.lanes.clone(),
        villages: laid.villages,
        signs: laid.signs,
        lamps: geo.ways.lamps.clone(),
        hoard: Hoard::default(),
        wayside: Default::default(),
    };
    // (Last, so what is hidden keeps clear of all the rest.)
    plan.hoard = hoard::hoard(geo, route, from, &plan);
    plan.wayside = super::wayside::lay(&land, &plan);
    plan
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
