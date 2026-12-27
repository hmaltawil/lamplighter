//! Where things are in a land: the spots the story speaks of, brought to
//! ground that can be stood on.

use super::story::{Spot, Who, PEOPLE};
use crate::game::Here;
use crate::gfx::roam::survey::{Place, Plan};
use crate::lands::LANDS;
use std::cell::RefCell;
use std::f64::consts::TAU;
use std::rc::Rc;

pub fn far(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// How near someone is spoken to from (m).
pub const NEAR: f64 = 3.4;

/// A note, whose one of its things, and where that is.
type Meant = (usize, Who, (Place, f64));

/// A land as the quests know it, from when it is first there to look at.
pub struct Lay {
    plan: Rc<Plan>,
    /// The things of each note, nearest to where you arrive first: where,
    /// and how near they are looked at from.
    sights: Vec<Vec<(Place, f64)>>,
    /// Where each of the people is, and which way they face.
    people: Vec<(Who, Place, f64)>,
    pub first: Option<Place>,
    /// The one of a note's things that someone means, once it was settled:
    /// others may come nearer as the land is drawn further on.
    meant: RefCell<Vec<Meant>>,
}

impl Lay {
    pub fn new(here: &Here) -> Lay {
        let plan = here.plan();
        let land = here.land();
        let sights = (0..LANDS[land].notes.len())
            .map(|n| {
                let mut all = here.things_of(n);
                all.sort_by(|a, b| far(a.0, plan.start).total_cmp(&far(b.0, plan.start)));
                all.truncate(24);
                all
            })
            .collect();
        let first = (land == 5).then(|| match plan.places.ring {
            Some([x, y, z]) => [x, here.ground(x, z).unwrap_or(y), z],
            None => first_at(here, &plan),
        });
        let mut lay = Lay {
            plan,
            sights,
            people: Vec::new(),
            first,
            meant: RefCell::default(),
        };
        for p in PEOPLE.iter().filter(|p| p.land == land) {
            let (at, faces) = match p.stands {
                Spot::Stand(v, n) => lay.standing(v, n),
                s => {
                    let f = lay.spot(s).map_or(lay.plan.start, |s| s.0);
                    let at = [f[0] + 7.5, f[1], f[2]];
                    (at, -TAU / 4.0)
                }
            };
            lay.people.push((p.who, at, faces));
        }
        lay
    }

    pub fn people(&self) -> &[(Who, Place, f64)] {
        &self.people
    }

    pub fn stand(&self, who: Who) -> Option<Place> {
        self.people.iter().find(|p| p.0 == who).map(|p| p.1)
    }

    /// Someone turned out to stand a little to one side.
    pub fn moved(&mut self, who: Who, to: Place) {
        if let Some(p) = self.people.iter_mut().find(|p| p.0 == who) {
            p.1 = to;
        }
    }

    /// The `n`th place to stand in village `v`, and which way to face.
    fn standing(&self, v: usize, n: usize) -> (Place, f64) {
        let stand = self.plan.villages.get(v).and_then(|v| v.stands.get(n));
        stand.map_or((self.plan.start, 0.0), |s| (s.at, s.heading))
    }

    fn door(&self, v: usize, n: usize) -> Place {
        let doors = self.plan.villages.get(v).map_or(&[][..], |v| &v.doors);
        match doors.len() {
            0 => self.plan.start,
            all => doors[n % all].at,
        }
    }

    /// Where a spot is, and how near something there is done from.
    pub fn spot(&self, s: Spot) -> Option<(Place, f64)> {
        Some(match s {
            Spot::Beacon(k) => (*self.plan.beacons.get(k)?, 7.0),
            Spot::By(who) => (self.stand(who)?, NEAR),
            Spot::Road(..) | Spot::Near(..) => (self.plan.start, 6.0),
            Spot::First => (self.first?, 9.0),
            Spot::Stand(v, n) => (self.standing(v, n).0, NEAR),
            Spot::Door(v, n) => (self.door(v, n), 4.0),
            Spot::Sight(note, nth) => {
                let all = &self.sights[note];
                match all.get(nth.min(all.len().saturating_sub(1))) {
                    Some(&(p, within)) => (p, within + 3.0),
                    // None of them in sight: a high place will do.
                    None => (*self.plan.places.heights.first()?, 7.0),
                }
            }
        })
    }

    /// The same, with places along the road worked out too.
    pub fn find(&self, here: &Here, s: Spot) -> Option<(Place, f64)> {
        match s {
            Spot::Road(along, right) => Some((here.road_at(along, right), 6.0)),
            Spot::Near(note, who) => {
                let mut meant = self.meant.borrow_mut();
                if let Some(m) = meant.iter().find(|m| (m.0, m.1) == (note, who)) {
                    return Some(m.2);
                }
                let home = self.stand(who)?;
                let mut all = here.things_of(note);
                all.retain(|t| (60.0..420.0).contains(&far(t.0, home)));
                all.sort_by(|a, b| far(a.0, home).total_cmp(&far(b.0, home)));
                let &(p, within) = all.first()?;
                meant.push((note, who, (p, within + 3.0)));
                Some((p, within + 3.0))
            }
            _ => self.spot(s),
        }
    }
}

/// The level, open ground for the First Lamp: well away from the beacons and
/// the road.
fn first_at(here: &Here, plan: &Plan) -> Place {
    let mut best = (f64::MIN, plan.start);
    for k in 0..16 {
        for r in [170.0, 230.0, 300.0, 370.0] {
            let a = f64::from(k) * TAU / 16.0;
            let (x, z) = (plan.start[0] + r * a.sin(), plan.start[2] + r * a.cos());
            let Some(h) = here.ground(x, z) else {
                continue;
            };
            let round = |r: f64| {
                (0..8).map(move |i| {
                    let b = f64::from(i) * TAU / 8.0;
                    (x + r * b.sin(), z + r * b.cos())
                })
            };
            let steep = round(11.0)
                .filter_map(|(x, z)| Some((here.ground(x, z)? - h).abs()))
                .fold(0.0, f64::max);
            let clear = plan
                .beacons
                .iter()
                .chain([&plan.ember])
                .chain(plan.places.folk.iter().map(|s| &s.at))
                .map(|b| far([x, h, z], *b))
                .fold(f64::MAX, f64::min);
            let wet = here.water().is_some_and(|w| h < w + 1.0);
            let mut worth = -3.0 * steep + clear.min(80.0) * 0.1 - 0.01 * r;
            if wet || here.road_from(x, z) < 24.0 || clear < 35.0 {
                worth -= 100.0;
            }
            worth -= [4.0, 8.0, 12.0]
                .into_iter()
                .flat_map(round)
                .filter(|&(x, z)| here.blocked([x, h, z]))
                .count() as f64;
            if worth > best.0 {
                best = (worth, [x, h, z]);
            }
        }
    }
    best.1
}

/// The nearest place to (x, z) that can be stood on: dry, level, out of
/// everything's way and so far off the road. None while the land there is
/// not drawn.
pub fn clear_spot(here: &Here, x: f64, z: f64, off_road: f64) -> Option<Place> {
    here.ground(x, z)?;
    let mut fallback = None;
    for k in 0..90 {
        let r = 2.1 * f64::from(k).sqrt();
        let a = f64::from(k) * 2.399_963;
        let (px, pz) = (x + r * a.sin(), z + r * a.cos());
        let Some(h) = here.ground(px, pz) else {
            continue;
        };
        if here.water().is_some_and(|w| h < w + 0.25) {
            continue;
        }
        fallback = fallback.or(Some([px, h, pz]));
        let good = [(0.8, 0.0), (-0.8, 0.0), (0.0, 0.8), (0.0, -0.8)]
            .iter()
            .all(|(dx, dz)| {
                let (qx, qz) = (px + dx, pz + dz);
                here.ground(qx, qz).is_none_or(|g| (g - h).abs() < 0.5)
                    && !here.blocked([qx, h, qz])
            });
        if good && (off_road <= 0.0 || here.road_from(px, pz) > off_road) {
            return Some([px, h, pz]);
        }
    }
    fallback
}
