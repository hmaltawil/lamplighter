//! Who trades where, and their wagons.

use crate::folk;
use crate::game::Here;
use crate::gfx::roam::character::{Dress, Moves};
use crate::gfx::roam::survey::Place;
use crate::gfx::roam::wares::{self, Looks};
use crate::gfx::roam::Mesh;
use crate::parts::{Person, Set};

pub struct Who {
    pub name: &'static str,
    /// What they are, after their name on the map.
    pub trade: &'static str,
    pub greets: &'static str,
    /// Their hat, of `wares::hat`'s; and their clothes, of its dyes.
    hat: usize,
    dye: usize,
}

const fn who(
    name: &'static str,
    trade: &'static str,
    greets: &'static str,
    (hat, dye): (usize, usize),
) -> Who {
    Who {
        name,
        trade,
        greets,
        hat,
        dye,
    }
}

/// Three to a land, the first near where one arrives.
pub const WHO: [[Who; 3]; 6] = [
    [
        who(
            "Tamsin",
            "saddler",
            "Mind the step. There isn't one, that's why.",
            (1, 1),
        ),
        who(
            "Perrin",
            "hatter",
            "I kept a lamp in the window. It was that or paint the window.",
            (0, 4),
        ),
        who(
            "Hob",
            "sailmaker",
            "Cloth wants to fly. My work is mostly not getting in its way.",
            (2, 0),
        ),
    ],
    [
        who(
            "Liesl",
            "boatwright",
            "She floats. I won't promise you which way up.",
            (0, 2),
        ),
        who(
            "Matthis",
            "wick-dyer",
            "Every colour burns the same. Don't tell the customers.",
            (1, 0),
        ),
        who(
            "Wren",
            "sailmaker",
            "The swallows left in a hurry. I took notes.",
            (0, 1),
        ),
    ],
    [
        who(
            "Ursin",
            "cobbler",
            "You came up on those soles? I'll put the kettle on.",
            (2, 3),
        ),
        who(
            "Flurina",
            "knitter",
            "Take your time. The mountain does.",
            (2, 5),
        ),
        who(
            "Gian",
            "sailmaker",
            "Best shop on the pass. The view does most of it.",
            (1, 4),
        ),
    ],
    [
        who(
            "Benedetta",
            "chandler",
            "Salt gets into everything but the prices.",
            (0, 4),
        ),
        who(
            "Nunzio",
            "oilskin-maker",
            "It will rain. It always comes round to my way of thinking.",
            (3, 0),
        ),
        who(
            "Caterina",
            "lamp-maker",
            "The lighthouse is my best customer. Terrible hours.",
            (0, 5),
        ),
    ],
    [
        who(
            "Haru",
            "dyer",
            "The petals are not for sale. They are in no hurry to be told so.",
            (0, 5),
        ),
        who(
            "Suzu",
            "paper-maker",
            "Fold it, fly it, wear it. It is only paper until you decide.",
            (4, 3),
        ),
        who(
            "Genji",
            "mask-carver",
            "The fox is the honest one. Watch the badger.",
            (5, 1),
        ),
    ],
    [
        who(
            "Sunniva",
            "furrier",
            "Come to the brazier. The night is not going anywhere.",
            (6, 0),
        ),
        who(
            "Torvald",
            "tinsmith",
            "Cold hands make straight seams.",
            (2, 4),
        ),
        who(
            "Eira",
            "sailmaker",
            "I sew by the lights. When they go out, I rest.",
            (6, 2),
        ),
    ],
];

pub struct Trader {
    pub who: &'static Who,
    /// Which of the land's three.
    pub stall: usize,
    /// The middle of the wagon, on the ground, and where one stands to buy.
    pub at: Place,
    pub front: Place,
    /// Which way the counter faces.
    pub facing: f64,
    /// As it is close by, and from far off.
    wagon: [Mesh; 2],
    grounded: std::cell::Cell<bool>,
}

fn beside(at: Place, facing: f64, right: f64, ahead: f64) -> Place {
    let (s, c) = facing.sin_cos();
    [
        at[0] + s * ahead + c * right,
        at[1],
        at[2] + c * ahead - s * right,
    ]
}

/// The traders of this land, their wagons made solid.
pub fn set_up(here: &mut Here) -> Vec<Trader> {
    let land = here.land();
    let spots = here.plan().places.market.clone();
    let mut all = Vec::new();
    for (stall, s) in spots.iter().take(3).enumerate() {
        for right in [-1.45, -0.5, 0.5, 1.45] {
            here.solid(beside(s.at, s.facing, right, 0.0), 0.85, 3.5);
        }
        all.push(Trader {
            who: &WHO[land][stall],
            stall,
            at: s.at,
            front: beside(s.at, s.facing, 0.0, 2.6),
            facing: s.facing,
            wagon: [true, false].map(|near| wares::wagon(land, near)),
            grounded: false.into(),
        });
    }
    all
}

impl Trader {
    pub fn draw(&self, here: &Here, set: &mut Set) {
        let away = set.away(self.at);
        if away > 420.0 {
            return;
        }
        let at = here.grounded(self.at);
        self.grounded.set(true);
        // (Its counter is the model's south.)
        let model = &self.wagon[usize::from(away > 50.0)];
        set.model(model, at, self.facing + std::f64::consts::PI, 1.0);
        if away > 90.0 {
            return;
        }
        // Behind the counter, turning to whoever comes.
        let stand = beside([at[0], at[1] + 0.95, at[2]], self.facing, 0.55, 0.42);
        let you = here.at();
        let to = (you[0] - stand[0]).atan2(you[2] - stand[2]);
        let off = (to - self.facing + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
            - std::f64::consts::PI;
        let near = here.away(self.at) < 14.0;
        let turn = if near { off.clamp(-0.9, 0.9) } else { 0.0 };
        let dye = &wares::DYES[self.who.dye];
        let mut dress = Dress {
            cape: dye.cloth,
            trim: dye.trim,
            tunic: dye.lining,
            shirt: [dye.cloth[0] * 0.5, dye.cloth[1] * 0.5, dye.cloth[2] * 0.5],
            band: dye.cloth,
            fit: Looks {
                hat: self.who.hat,
                ..Looks::default()
            },
            ..Dress::default()
        };
        folk::someone(self.who.name).wear(&mut dress);
        set.person(&Person {
            at: stand,
            moves: Moves {
                heading: (self.facing + turn) as f32,
                time: set.t + self.stall as f32 * 7.0,
                ..Moves::default()
            },
            dress: &dress,
            hat: true,
        });
    }
}
