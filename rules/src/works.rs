//! What can be made better, and what that changes. Everything the player can
//! do that gets better reads its number from [`Stats`], worked out from the
//! works they own.

use std::collections::BTreeMap;

/// A number about the player that works can change.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Stat {
    /// Metres a second on foot, and running.
    Walk,
    Run,
    /// The jump's first push upwards (m/s).
    Jump,
    /// How little a slope slows them: 0 as anyone, 1 not at all.
    Climb,
    /// Gusts of wind the glider holds, and seconds for one to come back.
    Gusts,
    GustEvery,
    /// How hard a gust pushes upwards (m/s).
    Lift,
    /// The glider's speed level, and how fast it sinks (m/s).
    Glide,
    Sink,
    /// Whether it hangs all but still when held back (1 if so).
    Hang,
    /// The horse's gallop on the road and off it (m/s), and how many
    /// seconds of galloping it has in it.
    Road,
    Rough,
    Wind,
    /// Its leap's first push upwards (m/s).
    Leap,
    /// Whether it gallops on over water while its breath lasts (1 if so).
    Splash,
    /// The boat's, with all sail up.
    Sail,
    /// Whether leaping from the boat opens the glider, high up (1 if so).
    Kite,
    /// How much light the lantern holds.
    Light,
    /// How much comes back by itself in a second, up to half of that.
    Kindle,
    /// How far the lantern shines, 1 as it comes.
    Shine,
    /// Seconds a carried flame lasts.
    Ember,
    /// Metres off things are gathered from without stopping.
    Reach,
    /// Metres off hidden things are felt.
    Sense,
    /// Of anything gathered, the share that comes twice.
    Luck,
    /// The share a trader takes off.
    Haggle,
}

/// Each with what it is to begin with.
pub const BASE: &[(Stat, f64)] = &[
    (Stat::Walk, 5.6),
    (Stat::Run, 10.5),
    (Stat::Jump, 7.4),
    (Stat::Climb, 0.0),
    (Stat::Gusts, 3.0),
    (Stat::GustEvery, 5.0),
    (Stat::Lift, 9.5),
    (Stat::Glide, 14.5),
    (Stat::Sink, 1.7),
    (Stat::Hang, 0.0),
    (Stat::Road, 19.0),
    (Stat::Rough, 12.0),
    (Stat::Wind, 14.0),
    (Stat::Leap, 6.6),
    (Stat::Splash, 0.0),
    (Stat::Sail, 15.0),
    (Stat::Kite, 0.0),
    (Stat::Light, 100.0),
    (Stat::Kindle, 0.0),
    (Stat::Shine, 1.0),
    (Stat::Ember, 125.0),
    (Stat::Reach, 1.5),
    (Stat::Sense, 55.0),
    (Stat::Luck, 0.0),
    (Stat::Haggle, 0.0),
];

/// What the shops call a number, beside a bar of it.
pub fn measure(stat: Stat) -> Option<&'static str> {
    Some(match stat {
        // (Said by the running.)
        Stat::Walk | Stat::Glide => return None,
        // (There or not there: the step says it.)
        Stat::Kite | Stat::Splash | Stat::Hang | Stat::Kindle => return None,
        Stat::Run => "Pace on foot",
        Stat::Jump => "Jump",
        Stat::Climb => "Pace uphill",
        Stat::Gusts => "Gusts held",
        Stat::GustEvery => "Gusts come back",
        Stat::Lift => "Climb of a gust",
        Stat::Sink => "Stays aloft",
        Stat::Road => "Gallop on roads",
        Stat::Rough => "Gallop over grass",
        Stat::Wind => "Horse's breath",
        Stat::Leap => "Horse's leap",
        Stat::Sail => "Pace on water",
        Stat::Light => "Light it holds",
        Stat::Shine => "How far it shines",
        Stat::Ember => "Keeps a flame",
        Stat::Reach => "Gathers from",
        Stat::Sense => "Feels hidden things from",
        Stat::Luck => "Two for one",
        Stat::Haggle => "Off a trader's price",
    })
}

/// One step of a work: what it takes, and what it adds to the numbers (all
/// steps owned are added up).
#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub glims: u32,
    pub needs: &'static [(&'static str, u32)],
    /// The standing it is offered from.
    pub rank: u32,
    pub adds: &'static [(Stat, f64)],
    /// What is different, in a few words for the player.
    pub says: &'static str,
}

/// Something that can be made better, a step at a time.
#[derive(Clone, Copy, Debug)]
pub struct Work {
    pub id: &'static str,
    pub name: &'static str,
    pub says: &'static str,
    pub steps: &'static [Step],
}

const fn step(
    glims: u32,
    needs: &'static [(&'static str, u32)],
    rank: u32,
    adds: &'static [(Stat, f64)],
    says: &'static str,
) -> Step {
    Step {
        glims,
        needs,
        rank,
        adds,
        says,
    }
}

/// (Kept by the shops and upgrades thread.) What each step looks like, where
/// it shows, is in `src/gfx/roam/wares.rs`.
pub const WORKS: &[Work] = &[
    Work {
        id: "boots",
        name: "Boots",
        says: "Soles for a long round.",
        steps: &[
            step(
                60,
                &[("straw", 4)],
                1,
                &[(Stat::Walk, 0.8), (Stat::Run, 1.2)],
                "Quicker on foot",
            ),
            step(
                220,
                &[("reed", 6), ("acorn", 3)],
                3,
                &[(Stat::Climb, 0.5), (Stat::Run, 0.6)],
                "Hills slow you less",
            ),
            step(
                650,
                &[("resin", 8), ("crystal", 4)],
                6,
                &[(Stat::Climb, 0.4), (Stat::Jump, 1.8)],
                "A higher jump, over most walls",
            ),
        ],
    },
    Work {
        id: "sail",
        name: "Glider sail",
        says: "Cloth, cane and a good opinion of the wind.",
        steps: &[
            step(
                90,
                &[("straw", 5), ("feather", 1)],
                1,
                &[(Stat::Sink, -0.35), (Stat::Lift, 1.5)],
                "A wider sail: stays up longer, and climbs more on a gust",
            ),
            step(
                320,
                &[("blossom", 4), ("feather", 2)],
                4,
                &[(Stat::Gusts, 1.0), (Stat::Lift, 1.25)],
                "Swallow-tailed: holds a fourth gust, and climbs harder on each",
            ),
            step(
                850,
                &[("petal", 10), ("bamboo", 4)],
                7,
                &[
                    (Stat::Sink, -0.2),
                    (Stat::Gusts, 1.0),
                    (Stat::GustEvery, -1.2),
                    (Stat::Lift, 1.25),
                    (Stat::Hang, 1.0),
                ],
                "Lights at the tips and a fifth gust; and held back, it hangs still in the air",
            ),
        ],
    },
    Work {
        id: "tack",
        name: "Saddle and shoes",
        says: "The horse has opinions about both.",
        steps: &[
            step(
                80,
                &[("acorn", 3)],
                1,
                &[(Stat::Rough, 2.5), (Stat::Wind, 6.0)],
                "Surer over grass, and longer in the wind",
            ),
            step(
                300,
                &[("reed", 8), ("pearl", 1)],
                4,
                &[
                    (Stat::Road, 2.0),
                    (Stat::Rough, 1.0),
                    (Stat::Wind, 6.0),
                    (Stat::Leap, 0.9),
                ],
                "Faster everywhere, and leaps a wall with room to spare",
            ),
            step(
                800,
                &[("resin", 10), ("seaglass", 4)],
                7,
                &[
                    (Stat::Road, 2.5),
                    (Stat::Rough, 2.0),
                    (Stat::Leap, 1.1),
                    (Stat::Splash, 1.0),
                ],
                "Faster still, and gallops over water for as long as its breath lasts",
            ),
        ],
    },
    Work {
        id: "keel",
        name: "Boat",
        says: "She came with a hole and a good name.",
        steps: &[
            step(
                120,
                &[("reed", 8)],
                3,
                &[(Stat::Sail, 3.0)],
                "Copper along her sides: holds her way against a current",
            ),
            step(
                420,
                &[("driftwood", 10), ("seaglass", 3)],
                6,
                &[(Stat::Sail, 4.0)],
                "A mast and a sail",
            ),
            step(
                750,
                &[("bamboo", 5), ("amber", 1)],
                7,
                &[(Stat::Sail, 3.0), (Stat::Kite, 1.0)],
                "A kite's rig: leap from her and you are flying",
            ),
        ],
    },
    Work {
        id: "lantern",
        name: "Lantern",
        says: "The tool of the trade.",
        steps: &[
            step(
                100,
                &[("straw", 4), ("acorn", 2)],
                2,
                &[(Stat::Light, 30.0), (Stat::Shine, 0.2), (Stat::Ember, 15.0)],
                "Bound in brass: brighter, and holds more light",
            ),
            step(
                380,
                &[("crystal", 3), ("pearl", 1)],
                5,
                &[(Stat::Light, 40.0), (Stat::Shine, 0.35)],
                "Crowned: shines further",
            ),
            step(
                950,
                &[("amber", 2), ("stariron", 1)],
                8,
                &[
                    (Stat::Light, 60.0),
                    (Stat::Shine, 0.4),
                    (Stat::Ember, 25.0),
                    (Stat::Kindle, 1.2),
                ],
                "Sparks that go round it, and bring its light back by themselves",
            ),
        ],
    },
    Work {
        id: "satchel",
        name: "Satchel",
        says: "Deeper than it looks from outside.",
        steps: &[
            step(
                70,
                &[("straw", 6)],
                1,
                &[(Stat::Reach, 1.6)],
                "Gathers from further off",
            ),
            step(
                260,
                &[("reed", 6), ("acorn", 4)],
                3,
                &[(Stat::Sense, 35.0), (Stat::Haggle, 0.1)],
                "Hidden things are felt from further off, and a trader's seal: a tenth off",
            ),
            step(
                700,
                &[("bamboo", 6), ("jade", 1)],
                7,
                &[(Stat::Luck, 0.25), (Stat::Sense, 40.0)],
                "Now and then, two for one",
            ),
        ],
    },
];

pub fn work(id: &str) -> Option<&'static Work> {
    WORKS.iter().find(|w| w.id == id)
}

/// The numbers as they stand.
#[derive(Clone, Debug, PartialEq)]
pub struct Stats([f64; BASE.len()]);

impl Stats {
    pub fn of(owned: &BTreeMap<String, u32>) -> Stats {
        let mut s = Stats(std::array::from_fn(|k| BASE[k].1));
        for w in WORKS {
            let n = owned.get(w.id).copied().unwrap_or(0) as usize;
            for step in w.steps.iter().take(n) {
                for (stat, by) in step.adds {
                    s.0[*stat as usize] += by;
                }
            }
        }
        s
    }

    pub fn add(&mut self, stat: Stat, by: f64) {
        self.0[stat as usize] += by;
    }

    pub fn get(&self, stat: Stat) -> f64 {
        self.0[stat as usize]
    }
}

impl Default for Stats {
    fn default() -> Self {
        Stats::of(&BTreeMap::new())
    }
}
