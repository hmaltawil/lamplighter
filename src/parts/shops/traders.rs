//! Who trades where, and their wagons.

use crate::folk;
use crate::game::Here;
use crate::gfx::roam::character::{Dress, Moves};
use crate::gfx::roam::survey::Place;
use crate::gfx::roam::wares::{self, Looks};
use crate::gfx::roam::Mesh;
use crate::parts::{Person, Set};
use std::sync::Arc;

pub struct Who {
    pub name: &'static str,
    /// What they are, after their name on the map.
    pub trade: &'static str,
    /// What they say to somebody new, to one who has filled an order of
    /// theirs, and to one who has filled a few.
    pub greets: [&'static str; 3],
    /// Their hat, of `wares::hat`'s; and their clothes, of its dyes.
    hat: usize,
    dye: usize,
}

const fn who(
    name: &'static str,
    trade: &'static str,
    greets: [&'static str; 3],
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
            [
                "Mind the step. There isn't one, that's why.",
                "You again. I moved the step out of your way.",
                "The kettle knows your walk by now.",
            ],
            (1, 1),
        ),
        who(
            "Perrin",
            "hatter",
            [
                "I kept a lamp in the window. It was that or paint the window.",
                "That was good straw. I have been wearing some of it.",
                "I told the window about you. It has kept a place.",
            ],
            (0, 4),
        ),
        who(
            "Hob",
            "sailmaker",
            [
                "Cloth wants to fly. My work is mostly not getting in its way.",
                "You bring things and then you leave. I have regulars who do neither.",
                "If a sail of mine ever lets you down, it will be gently.",
            ],
            (2, 0),
        ),
    ],
    [
        who(
            "Liesl",
            "boatwright",
            [
                "She floats. I won't promise you which way up.",
                "That went straight into a hull. It has hardly leaked since.",
                "I named one after you. She steers a little to the left.",
            ],
            (0, 2),
        ),
        who(
            "Matthis",
            "wick-dyer",
            [
                "Every colour burns the same. Don't tell the customers.",
                "I tried a new colour with it. Everyone says it is yellow.",
                "I would tell you the recipe, but you would only be disappointed by the onions.",
            ],
            (1, 0),
        ),
        who(
            "Wren",
            "sailmaker",
            [
                "The swallows left in a hurry. I took notes.",
                "One swallow came back. I like to think it was the smell of your reeds.",
                "My notes on you are nearly as long as the ones on swallows.",
            ],
            (0, 1),
        ),
    ],
    [
        who(
            "Ursin",
            "cobbler",
            [
                "You came up on those soles? I'll put the kettle on.",
                "Those soles are holding. I look at everybody's, it isn't personal.",
                "Sit. You have been up more of this mountain than my boots have.",
            ],
            (2, 3),
        ),
        who(
            "Flurina",
            "knitter",
            [
                "Take your time. The mountain does.",
                "I dropped a stitch when I saw you coming. Of joy, let's say.",
                "There is a chair here with your shape in it. I have stopped plumping it.",
            ],
            (2, 5),
        ),
        who(
            "Gian",
            "sailmaker",
            [
                "Best shop on the pass. The view does most of it.",
                "You brought what you said, up here. People have retired for less.",
                "I turned the wagon a little so that you get the view.",
            ],
            (1, 4),
        ),
    ],
    [
        who(
            "Benedetta",
            "chandler",
            [
                "Salt gets into everything but the prices.",
                "It arrived dry. I showed the neighbours.",
                "I keep your price in my head. It is a nicer number than the others'.",
            ],
            (0, 4),
        ),
        who(
            "Nunzio",
            "oilskin-maker",
            [
                "It will rain. It always comes round to my way of thinking.",
                "No rain today. I am not blaming you.",
                "I made you a promise of fair weather. The sea has yet to sign it.",
            ],
            (3, 0),
        ),
        who(
            "Caterina",
            "lamp-maker",
            [
                "The lighthouse is my best customer. Terrible hours.",
                "The lighthouse asked after you. Two short, one long.",
                "You light yours and I sell mine. Between us we have the coast covered.",
            ],
            (0, 5),
        ),
    ],
    [
        who(
            "Haru",
            "dyer",
            [
                "The petals are not for sale. They are in no hurry to be told so.",
                "The colour took at once. It must have liked the walk.",
                "A petal landed on your account. I have counted it as paid.",
            ],
            (0, 5),
        ),
        who(
            "Suzu",
            "paper-maker",
            [
                "Fold it, fly it, wear it. It is only paper until you decide.",
                "I folded your last order into a crane. It would not go back.",
                "I have written your name on good paper. That is the most I do for anyone.",
            ],
            (4, 3),
        ),
        who(
            "Genji",
            "mask-carver",
            [
                "The fox is the honest one. Watch the badger.",
                "The badger spoke well of you. I would not read into it.",
                "I have started a mask of you. It keeps smiling, I can't think why.",
            ],
            (5, 1),
        ),
    ],
    [
        who(
            "Sunniva",
            "furrier",
            [
                "Come to the brazier. The night is not going anywhere.",
                "You brought the cold in with you, and something useful. That is even.",
                "That side of the brazier is yours. The others know.",
            ],
            (6, 0),
        ),
        who(
            "Torvald",
            "tinsmith",
            [
                "Cold hands make straight seams.",
                "Good stuff. I only hit my thumb once.",
                "I soldered your name under the counter, where the draught won't get it.",
            ],
            (2, 4),
        ),
        who(
            "Eira",
            "sailmaker",
            [
                "I sew by the lights. When they go out, I rest.",
                "I stayed up. The lights were late, and so were you.",
                "When the lights go out now, I count the ones you lit.",
            ],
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
    wagon: [Arc<Mesh>; 2],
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
            wagon: [true, false].map(|near| Arc::new(wares::wagon(land, near))),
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
        set.stand(model, at, self.facing + std::f64::consts::PI, 1.0);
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
