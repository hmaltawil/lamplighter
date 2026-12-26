//! Where materials lie: one at most to each square of land, always the same
//! ones for the same land, by the trees and stones and shores they belong to.

use crate::gfx::roam::finds::MATERIALS;
use crate::gfx::roam::survey::Place;
use crate::gfx::roam::terrain::{self as t, TerrainData, INSTANCE_STRIDE, TERRAIN_STRIDE};
use crate::gfx::roam::ways::Ways;
use std::collections::HashMap;
use std::f64::consts::TAU;

/// Across the squares of land that hold one material at most (m).
const SQUARE: f64 = 22.0;

/// Something to gather, in square `square` of the land.
pub struct Lying {
    pub square: (i32, i32),
    /// Which of the land's materials.
    pub which: usize,
    pub at: Place,
    /// When it is there again, in seconds spent in this land.
    pub back: f64,
}

/// Where a material is likely.
#[derive(Clone, Copy)]
enum Likes {
    /// By things of these kinds.
    By(&'static [usize]),
    Open,
    Woods,
    Shore,
    Shallows,
    /// Steep land, and tops.
    Crags,
    Anywhere,
}
use Likes::*;

/// For each land, each material's places and how often it is in them.
const PLACES: [[&[(Likes, f64)]; MATERIALS]; 6] = [
    [
        &[(Open, 0.24), (Anywhere, 0.05)],
        &[(By(&[t::OAK, t::BROADLEAF, t::MAPLE]), 0.30)],
        &[(Woods, 0.05), (Crags, 0.05), (Anywhere, 0.006)],
    ],
    [
        &[(Shore, 0.50), (Open, 0.26), (Anywhere, 0.14)],
        &[(
            By(&[
                t::LINDEN,
                t::WILLOW,
                t::LAKE_BROADLEAF,
                t::LAKE_MAPLE,
                t::LAKE_OAK,
                t::LAKE_BIRCH,
            ]),
            0.24,
        )],
        &[(Shallows, 0.14), (Anywhere, 0.004)],
    ],
    [
        &[(By(&[t::LARCH, t::PINE]), 0.30), (Anywhere, 0.12)],
        &[(By(&[t::ROCK]), 0.30), (Crags, 0.10)],
        &[(Crags, 0.10), (Anywhere, 0.006)],
    ],
    [
        &[(Shore, 0.40), (Open, 0.28), (Anywhere, 0.14)],
        &[(Shore, 0.25), (Shallows, 0.20), (Anywhere, 0.03)],
        &[
            (By(&[t::UMBRELLA, t::CYPRESS]), 0.05),
            (Crags, 0.03),
            (Anywhere, 0.004),
        ],
    ],
    [
        &[(By(&[t::SAKURA]), 0.50), (Open, 0.24), (Anywhere, 0.12)],
        &[
            (By(&[t::BAMBOO, t::SUGI]), 0.26),
            (Woods, 0.12),
            (Anywhere, 0.03),
        ],
        &[(Shore, 0.10), (Shallows, 0.08), (Anywhere, 0.004)],
    ],
    [
        &[(By(&[t::BIRCH]), 0.40), (Woods, 0.18), (Anywhere, 0.16)],
        &[(Open, 0.09), (Woods, 0.09), (Anywhere, 0.03)],
        &[(Crags, 0.05), (Open, 0.014), (Anywhere, 0.006)],
    ],
];

/// A number from 0 to 1 that is always the same for a square of land.
pub fn chance(i: i32, j: i32, salt: u32) -> f64 {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B1)
        ^ (j as u32).wrapping_mul(0x85EB_CA77)
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    f64::from(h ^ (h >> 15)) / f64::from(u32::MAX)
}

/// The materials of the piece of land drawn now, land number `which_land`.
pub fn lay_out(which_land: usize, land: &TerrainData, ways: &Ways) -> Vec<Lying> {
    let mut lying = Vec::new();
    let n = ((land.verts.len() / TERRAIN_STRIDE) as f64).sqrt().round() as usize;
    if n < 2 {
        return lying;
    }
    let square = |x: f64, z: f64| ((x / SQUARE).floor() as i32, (z / SQUARE).floor() as i32);
    // What stands in each square, for what is found by it.
    let places = &PLACES[which_land];
    let mut hosts: HashMap<(usize, (i32, i32)), [f64; 3]> = HashMap::new();
    for (m, all) in places.iter().enumerate() {
        for (likes, _) in *all {
            let By(kinds) = likes else { continue };
            for k in *kinds {
                for i in land.instances[*k].chunks_exact(INSTANCE_STRIDE) {
                    let (x, z) = (land.ox + f64::from(i[0]), land.oz - f64::from(i[2]));
                    let room = if *k == t::ROCK { 1.1 } else { 0.25 };
                    // (Always the same one, whichever way the land was built.)
                    let h = hosts.entry((m, square(x, z))).or_insert([x, z, 0.0]);
                    if x <= h[0] {
                        *h = [x, z, room * f64::from(i[4].max(i[5])).min(4.0)];
                    }
                }
            }
        }
    }
    let cell = land.size / (n - 1) as f64;
    let feel = |x: f64, z: f64| {
        let k = |v: f64, o: f64| {
            (((v - o + land.size / 2.0) / cell).round().max(0.0) as usize).min(n - 1)
        };
        let at = (k(z, land.oz) * n + k(x, land.ox)) * TERRAIN_STRIDE;
        let v = &land.verts[at..at + TERRAIN_STRIDE];
        (f64::from(v[4]), f64::from(v[6]), f64::from(v[7]))
    };
    let half = land.size / 2.0 - 2.0 * cell;
    let (lo, hi) = (
        square(land.ox - half, land.oz - half),
        square(land.ox + half, land.oz + half),
    );
    for j in lo.1 + 1..hi.1 {
        for i in lo.0 + 1..hi.0 {
            let c = |s| chance(i, j, s + 100 * which_land as u32);
            let (x, z) = (
                (f64::from(i) + 0.1 + 0.8 * c(1)) * SQUARE,
                (f64::from(j) + 0.1 + 0.8 * c(2)) * SQUARE,
            );
            let Some(h) = land.ground(x, z) else { continue };
            let (up, _, forest) = feel(x, z);
            let dry = land.water_level.map_or(1e3, |w| h - w);
            let mut left = c(3);
            let mut got = None;
            // The seldom ones first, so nothing crowds them out.
            'pick: for m in (0..MATERIALS).rev() {
                // (Its likeliest place of those it is in.)
                let mut best: f64 = 0.0;
                let mut by = None;
                for (likes, often) in places[m] {
                    let is = match likes {
                        By(_) => match hosts.get(&(m, (i, j))) {
                            Some(host) => {
                                by = Some(*host);
                                true
                            }
                            None => false,
                        },
                        Open => dry > 1.0 && forest < 0.12,
                        Woods => dry > 1.0 && forest > 0.4,
                        Shore => (0.05..2.4).contains(&dry),
                        Shallows => (-0.7..-0.1).contains(&dry),
                        Crags => dry > 1.0 && up < 0.9,
                        Anywhere => dry > 0.3,
                    };
                    if is {
                        best = best.max(*often);
                    }
                }
                if left < best {
                    got = Some((m, by));
                    break 'pick;
                }
                left -= best;
            }
            let Some((which, by)) = got else { continue };
            let (x, z) = by.map_or((x, z), |[hx, hz, room]| {
                let (s, k) = (c(4) * TAU).sin_cos();
                let r = room + 0.9 + 1.3 * c(5);
                (hx + r * s, hz + r * k)
            });
            let Some(h) = land.ground(x, z) else { continue };
            let (_, road, forest) = feel(x, z);
            // Not on a road or a lane, nor in a yard, nor out of reach.
            let deep = land.water_level.is_some_and(|w| w - h > 0.75);
            if road < 6.0 || forest < -0.01 || deep || ways.clears(x, z, 1.0) {
                continue;
            }
            lying.push(Lying {
                square: (i, j),
                which,
                at: [x, h, z],
                back: 0.0,
            });
        }
    }
    lying
}
