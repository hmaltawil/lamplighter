//! The great things that stand along a route, placed once for the whole of
//! it (they are seen from kilometres away, beyond the land window), from the
//! route's seed, so they stay where they are however it is ridden. Here are
//! every scenery's models by number, and where Midwinter's stand: ice on its
//! fjord, falls frozen on its hillsides, fishing huts along the shore. The
//! others' are placed in `landmarks.rs`, `lakeside.rs` and `coast.rs`.

use super::riviera;
use super::terrain::RouteGeo;
use super::{lake_houses, lakeside, landmarks, northern, winter};
use crate::route::Route;
use std::f64::consts::TAU;

/// How many shapes things that come in several shapes have.
pub const SHAPES: usize = 3;
/// Midwinter's, all solid.
pub const FLOE: usize = 0;
pub const BERG: usize = FLOE + SHAPES;
pub const FROZEN_FALL: usize = BERG + 2;
pub const FISHING_HUT: usize = FROZEN_FALL + 1;
pub const FAERING: usize = FISHING_HUT + 1;
/// How many of the models are Midwinter's; then come Japan's
/// (`landmarks.rs`) and the lake's (`lakeside.rs`, `lake_houses.rs`), all
/// solid, and the Coast's (`coast.rs`).
pub const OTHERS: usize = FAERING + 1;
pub const GREAT_TORII: usize = OTHERS;
pub const ROAD_GATE: usize = OTHERS + 1;
pub const LANE_GATE: usize = OTHERS + 2;
pub const FESTOON: usize = OTHERS + 3;
pub const PINE_ISLE: usize = OTHERS + 4;
pub const BOAT: usize = OTHERS + 5;
pub const LANTERNS: usize = OTHERS + 6;
pub const CASTLE: usize = OTHERS + 7;
pub const LANE_GATE_FAR: usize = OTHERS + 8;
pub const LANE_HEAD: usize = OTHERS + 9;
pub const LANE_LAMPS: usize = OTHERS + 10;
pub const PINE_ISLE_FAR: usize = OTHERS + 11;
/// Where Japan's end and the Lakeside scenery's (`lakeside.rs`) begin.
pub const LAKES: usize = OTHERS + 12;
pub const CASTLE_ISLE: usize = LAKES;
pub const CASTLE_ISLE_FAR: usize = LAKES + 1;
pub const WOOD_ISLE: usize = LAKES + 2;
pub const WOOD_ISLE_FAR: usize = LAKES + 3;
pub const BOATHOUSE: usize = LAKES + 4;
pub const LAKE_JETTY: usize = LAKES + 5;
pub const ROWBOAT: usize = LAKES + 6;
pub const SAILBOAT: usize = LAKES + 7;
pub const SWANS: usize = LAKES + 8;
pub const LILIES: usize = LAKES + 9;
pub const TIMBER_GATE: usize = LAKES + 10;
pub const STREET_LAMPS: usize = LAKES + 11;
pub const SAILBOAT_FAR: usize = LAKES + 12;
/// Where the Coast's begin: solid but for the last.
pub const COASTAL: usize = LAKES + 13;
pub const LIGHTHOUSE: usize = COASTAL;
pub const STACK: usize = LIGHTHOUSE + 1;
pub const SEA_ARCH: usize = STACK + SHAPES;
pub const STACK_FAR: usize = SEA_ARCH + 1;
pub const SEA_ARCH_FAR: usize = STACK_FAR + SHAPES;
pub const JETTY: usize = SEA_ARCH_FAR + 1;
/// Fishing boats and sailing boats, two of each.
pub const FISHER: usize = JETTY + 1;
pub const SAIL: usize = FISHER + 2;
/// The lighthouses' beams, drawn on their own as light (`BEAM_FS`).
pub const BEAMS: usize = SAIL + 2;
pub const MODELS: usize = BEAMS + 1;

/// What the dice that place a `model` start from. The other lands' models
/// count from the same number however many Midwinter has, so their islets,
/// boats and lilies (and the beacons and chests put clear of them) stay
/// where they are.
pub fn roll(model: usize) -> u64 {
    let from = if model < OTHERS { 0 } else { 28 - OTHERS };
    (model + from) as u64
}

/// The model of number `k`.
pub fn model(k: usize) -> super::mesh::Mesh {
    match k {
        _ if k < BERG => winter::floe((k - FLOE) as u32),
        _ if k < FROZEN_FALL => winter::berg((k - BERG) as u32 + 1),
        FROZEN_FALL => winter::frozen_fall(),
        FISHING_HUT => northern::fishing_hut(),
        FAERING => northern::faering(),
        GREAT_TORII => landmarks::great_torii(),
        ROAD_GATE => landmarks::road_gate(),
        LANE_GATE => landmarks::lane_gate(),
        FESTOON => landmarks::festoon(),
        PINE_ISLE => landmarks::pine_isle(true),
        PINE_ISLE_FAR => landmarks::pine_isle(false),
        BOAT => landmarks::boat(),
        LANTERNS => landmarks::floating_lanterns(),
        LANE_GATE_FAR => landmarks::lane_gate_far(),
        LANE_HEAD => landmarks::lane_head(),
        LANE_LAMPS => landmarks::lane_lamps(),
        CASTLE => landmarks::castle(),
        CASTLE_ISLE => lake_houses::castle_isle(true),
        CASTLE_ISLE_FAR => lake_houses::castle_isle(false),
        WOOD_ISLE => lakeside::wood_isle(true),
        WOOD_ISLE_FAR => lakeside::wood_isle(false),
        BOATHOUSE => lakeside::boathouse(),
        LAKE_JETTY => lakeside::jetty(),
        ROWBOAT => lakeside::rowboat(),
        SAILBOAT => lakeside::sailboat(true),
        SAILBOAT_FAR => lakeside::sailboat(false),
        SWANS => lakeside::swans(),
        LILIES => lakeside::lilies(),
        TIMBER_GATE => lakeside::timber_gate(),
        STREET_LAMPS => lakeside::lamps(),
        LIGHTHOUSE => riviera::lighthouse(),
        _ if k < SEA_ARCH => riviera::stack((k - STACK) as u32, true),
        SEA_ARCH => riviera::arch(true),
        _ if k < SEA_ARCH_FAR => riviera::stack((k - STACK_FAR) as u32, false),
        SEA_ARCH_FAR => riviera::arch(false),
        JETTY => riviera::jetty(),
        _ if k < SAIL => riviera::fishing_boat(k > FISHER),
        _ if k < BEAMS => riviera::sailing_boat(k > SAIL),
        _ => riviera::beams(),
    }
}

/// One of them: where its foot is in the world (x east, height, z north).
#[derive(Debug, Clone)]
pub struct Wonder {
    /// Its model: the near one, where it has a far one too.
    pub model: usize,
    pub at: [f64; 3],
    pub rot: f32,
    /// Its scale, across and up.
    pub scale: [f32; 2],
    /// How far any of it reaches from `at` (m).
    pub reach: f32,
    /// How far the land's own trees keep from it (m).
    pub keep: f32,
}

impl Wonder {
    /// The far model, and from how far off it does.
    pub fn far(&self) -> Option<(usize, f32)> {
        if self.model == LANE_GATE {
            Some((LANE_GATE_FAR, 55.0))
        } else if self.model == PINE_ISLE {
            Some((PINE_ISLE_FAR, 300.0))
        } else if self.model == CASTLE_ISLE {
            Some((CASTLE_ISLE_FAR, 1000.0))
        } else if self.model == SAILBOAT {
            Some((SAILBOAT_FAR, 260.0))
        } else if self.model == WOOD_ISLE {
            Some((WOOD_ISLE_FAR, 330.0))
        } else if (STACK..=SEA_ARCH).contains(&self.model) {
            Some((self.model + STACK_FAR - STACK, 330.0 + 4.0 * self.reach))
        } else {
            None
        }
    }

    /// How far off it is still drawn (m).
    pub fn seen_to(&self) -> f32 {
        match self.model {
            _ if self.model < BERG => 1500.0,
            _ if self.model < FROZEN_FALL => 3200.0,
            FROZEN_FALL => 3500.0,
            FISHING_HUT => 1800.0,
            FAERING => 700.0,
            FESTOON => 650.0,
            LANE_GATE | LANE_HEAD => 1400.0,
            LANE_LAMPS => 260.0,
            LANTERNS => 1100.0,
            BOAT | SAILBOAT => 2200.0,
            BOATHOUSE => 1600.0,
            LAKE_JETTY | ROWBOAT => 700.0,
            STREET_LAMPS => 500.0,
            SWANS | LILIES => 220.0,
            PINE_ISLE | WOOD_ISLE => 4500.0,
            JETTY => 1800.0,
            _ if (FISHER..SAIL).contains(&self.model) => 700.0,
            _ if self.model >= SAIL => 2600.0,
            _ => 7000.0,
        }
    }

    /// How far round it no tree may stand (m; 0: as near as you like).
    pub fn clearing(&self) -> f64 {
        match self.model {
            CASTLE => 0.9 * self.reach as f64,
            FROZEN_FALL => 0.75 * self.reach as f64,
            _ => 0.0,
        }
    }
}

pub(super) struct Rng(u64);

impl Rng {
    pub(super) fn new(a: i64, b: i64, seed: u64) -> Rng {
        let mut h = seed ^ 0x9E37_79B9_7F4A_7C15;
        for v in [a as u64, b as u64] {
            h = (h ^ v).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            h ^= h >> 29;
            h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
            h ^= h >> 32;
        }
        Rng(h | 1)
    }
    pub(super) fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Midwinter's, along the route `geo` is, the fjord on side `side` of the
/// road.
pub fn place(geo: &RouteGeo, side: f64) -> Vec<Wonder> {
    let route = &geo.route;
    let seed = route.seed;
    let mut out: Vec<Wonder> = Vec::new();
    let clear = |out: &[Wonder], x: f64, z: f64, r: f64| {
        out.iter()
            .all(|w| (x - w.at[0]).hypot(z - w.at[2]) > r + w.reach as f64)
    };

    // Falls, on hillsides steep and high enough to hang one on: a cell of
    // the land each, the best spot in it.
    let cell = 420.0;
    let mut seen = std::collections::HashSet::new();
    let mut d = 0.0;
    while d < route.length {
        for off in [-420.0, -210.0, 210.0, 420.0] {
            let (x, z) = beside(route, d, 1.0, off);
            let c = ((x / cell).floor() as i64, (z / cell).floor() as i64);
            if !seen.insert(c) {
                continue;
            }
            let mut rng = Rng::new(c.0, c.1, seed + 23);
            if rng.next() > 0.6 {
                continue;
            }
            let mut best: Option<(f64, Wonder)> = None;
            for _ in 0..70 {
                let x = (c.0 as f64 + rng.next()) * cell;
                let z = (c.1 as f64 + rng.next()) * cell;
                let foot = geo.sample(x, z);
                if foot.water || geo.nearest(x, z).dist < 42.0 || geo.ways.clears(x, z, 20.0) {
                    continue;
                }
                let h = |x: f64, z: f64| geo.sample(x, z).h;
                let e = 9.0;
                let (gx, gz) = (h(x + e, z) - h(x - e, z), h(x, z + e) - h(x, z - e));
                let steep = gx.hypot(gz);
                if steep < 3.0 {
                    continue;
                }
                // Facing down the hill, its foot where the bank begins and
                // its lip where that levels off.
                let (dx, dz) = (-gx / steep, -gz / steep);
                let up = |far: f64| h(x - far * dx, z - far * dz) - foot.h;
                let rise = up(11.0).min(up(17.0));
                if rise < 8.0 || up(-7.0) < -3.0 || best.as_ref().is_some_and(|b| b.0 >= rise) {
                    continue;
                }
                let size = (1.06 * rise / winter::FALL_HIGH as f64).min(1.25);
                best = Some((
                    rise,
                    Wonder {
                        model: FROZEN_FALL,
                        at: [x - 4.0 * size * dx, foot.h - 0.6, z - 4.0 * size * dz],
                        // (North is drawn as -z.)
                        rot: std::f32::consts::FRAC_PI_2 + dz.atan2(dx) as f32,
                        scale: [size as f32; 2],
                        reach: winter::FALL_REACH * size as f32,
                        keep: 0.0,
                    },
                ));
            }
            out.extend(best.map(|b| b.1));
        }
        d += 60.0;
    }

    let Some(level) = geo.water_level else {
        return out;
    };
    let wet = |d: f64, off: f64| {
        let (x, z) = beside(route, d, side, off);
        geo.sample(x, z).water
    };
    // The water's edge beside the road at `d`: how far off it is.
    let shore = |d: f64| {
        (18..130)
            .map(|k| k as f64 * 0.5)
            .find(|&o| wet(d, o) && wet(d, o + 5.0) && wet(d, o + 14.0))
    };
    let step = 520.0;
    for k in 0..(route.length / step) as i64 {
        let mut rng = Rng::new(k, 7, seed + 53);
        // One soon after where you come in.
        if rng.next() > 0.7 && k > 1 {
            continue;
        }
        let from = rng.next();
        // The first place along this stretch with room for one.
        let spot = (0..12).find_map(|n| {
            let d = (k as f64 + (from + n as f64 / 12.0).fract()) * step;
            let edge = shore(d)?;
            let (x, z) = beside(route, d, side, edge);
            let roomy = edge > 11.0
                && geo.nearest(x, z).dist > 0.85 * edge
                && !geo.ways.clears(x, z, 14.0)
                && clear(&out, x, z, 60.0);
            roomy.then_some((d, edge, x, z))
        });
        let Some((d, edge, x, z)) = spot else {
            continue;
        };
        let turn = if side < 0.0 { TAU / 2.0 } else { 0.0 };
        let rot = (turn - route.at(d).heading) as f32;
        out.push(Wonder {
            model: FISHING_HUT,
            at: [x, level, z],
            rot,
            scale: [1.0; 2],
            reach: northern::HUT_REACH,
            keep: 0.0,
        });
        // Its boat, tied up at the end of the jetty.
        let along = if side < 0.0 { -5.6 } else { 5.6 };
        let (x, z) = beside(route, d + along, side, edge + 7.0);
        if geo.sample(x, z).water {
            out.push(Wonder {
                model: FAERING,
                at: [x, level, z],
                rot: rot + 0.12,
                scale: [1.0; 2],
                reach: 3.4,
                keep: 0.0,
            });
        }
    }

    // Out on the fjord: small icebergs, and floes in companies.
    for (model, size, share, near, far, reach, scale, apart) in [
        (
            BERG,
            520.0,
            0.34,
            110.0,
            1500.0,
            winter::BERG_REACH,
            (0.9, 1.3),
            40.0,
        ),
        (
            BERG + 1,
            610.0,
            0.34,
            130.0,
            1500.0,
            winter::BERG_REACH,
            (0.9, 1.5),
            40.0,
        ),
        (
            FLOE,
            74.0,
            0.36,
            26.0,
            620.0,
            winter::FLOE_REACH,
            (0.55, 0.9),
            2.0,
        ),
        (
            FLOE + 1,
            58.0,
            0.34,
            24.0,
            520.0,
            winter::FLOE_REACH,
            (0.4, 0.8),
            2.0,
        ),
        (
            FLOE + 2,
            96.0,
            0.4,
            30.0,
            760.0,
            winter::FLOE_REACH,
            (0.6, 1.1),
            2.0,
        ),
    ] {
        let adrift = Adrift {
            model,
            size,
            share,
            near,
            far,
            reach,
            scale,
            seed: seed + 70,
        };
        adrift.set(geo, (side, level), &mut out, |out, x, z| {
            // (Deep enough for what there is of it under the water.)
            geo.sample(x, z).h < level - 1.6 && clear(out, x, z, apart)
        });
    }
    out
}

/// An angle as the turn it is, from -pi to pi.
pub(super) fn wrap(a: f64) -> f64 {
    (a + std::f64::consts::PI).rem_euclid(TAU) - std::f64::consts::PI
}

/// The spot `off` metres to the side `side` of the road at `d`.
pub(super) fn beside(route: &Route, d: f64, side: f64, off: f64) -> (f64, f64) {
    let p = route.at(d);
    (
        p.x + side * off * p.heading.cos(),
        p.z - side * off * p.heading.sin(),
    )
}

/// Whether `d` is within a few metres of a kilometre's gate.
pub(super) fn at_a_km(d: f64) -> bool {
    (d / 1000.0 - (d / 1000.0).round()).abs() < 0.012
}

/// `model` over the road at `d`, square to it.
pub(super) fn across(route: &Route, model: usize, d: f64, reach: f32) -> Wonder {
    let p = route.at(d);
    Wonder {
        model,
        at: [p.x, p.ele, p.z],
        rot: -p.heading as f32,
        scale: [1.0; 2],
        reach,
        keep: 0.0,
    }
}

/// Things out on the water, at most one to each square of it.
pub(super) struct Adrift {
    pub model: usize,
    /// How wide the squares are, and the share of them with one.
    pub size: f64,
    pub share: f64,
    /// How far from the road they are, least and most.
    pub near: f64,
    pub far: f64,
    pub reach: f32,
    /// How big they are: at least, and by how much more at most.
    pub scale: (f32, f32),
    /// Where the numbers they are placed by start.
    pub seed: u64,
}

impl Adrift {
    /// Set them on the lake by `side` of the road, its level `level`,
    /// wherever `clear` (given what stands already, and the spot) allows.
    pub fn set(
        &self,
        geo: &RouteGeo,
        (side, level): (f64, f64),
        out: &mut Vec<Wonder>,
        clear: impl Fn(&[Wonder], f64, f64) -> bool,
    ) {
        let (route, size) = (&geo.route, self.size);
        let mut seen = std::collections::HashSet::new();
        let mut d = 0.0;
        while d < route.length {
            let mut off = self.near;
            while off < self.far {
                let (x, z) = beside(route, d, side, off);
                let cell = ((x / size).floor() as i64, (z / size).floor() as i64);
                off += size * 0.5;
                if !seen.insert(cell) {
                    continue;
                }
                let mut rng = Rng::new(cell.0, cell.1, self.seed + roll(self.model));
                if rng.next() > self.share {
                    continue;
                }
                let x = (cell.0 as f64 + 0.15 + 0.7 * rng.next()) * size;
                let z = (cell.1 as f64 + 0.15 + 0.7 * rng.next()) * size;
                let dist = geo.nearest(x, z).dist;
                if dist < self.near
                    || dist > self.far + size
                    || !geo.sample(x, z).water
                    || !clear(out, x, z)
                {
                    continue;
                }
                let (least, more) = self.scale;
                let s = if more > 0.0 {
                    least + more * rng.next() as f32
                } else {
                    least
                };
                out.push(Wonder {
                    model: self.model,
                    at: [x, level, z],
                    rot: (rng.next() * TAU) as f32,
                    scale: [s; 2],
                    reach: self.reach * s,
                    keep: 0.0,
                });
            }
            d += 60.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::route::Scenery;

    fn wonders() -> (RouteGeo, Vec<Wonder>) {
        let r = crate::route::builtin()
            .into_iter()
            .find(|r| r.scenery == Scenery::Midwinter)
            .unwrap();
        let geo = RouteGeo::new(&r);
        let w = geo.wonders.as_ref().clone();
        (geo, w)
    }

    /// The signature route has them all, and no more than can be drawn.
    #[test]
    fn the_route_has_its_wonders() {
        let (_, w) = wonders();
        let count = |a: usize, b: usize| w.iter().filter(|w| (a..b).contains(&w.model)).count();
        assert!((100..4000).contains(&count(FLOE, BERG)));
        assert!(count(BERG, FROZEN_FALL) >= 3);
        assert!(count(FROZEN_FALL, FISHING_HUT) >= 3);
        assert!(count(FISHING_HUT, FAERING) >= 5);
    }

    /// Nothing stands on any stretch of road.
    #[test]
    fn the_road_is_clear() {
        let (geo, w) = wonders();
        for w in &w {
            for p in geo.route.points() {
                let off = (p.x - w.at[0]).hypot(p.z - w.at[2]);
                let room = match w.model {
                    FROZEN_FALL => 14.0,
                    _ => 8.0,
                };
                assert!(off > room, "{w:?}, {off:.0} m from the road");
            }
        }
    }
}
