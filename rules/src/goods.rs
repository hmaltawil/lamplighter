//! Everything that can be carried. An item is known by its id, kept in saves:
//! ids never change once players have them.

/// What an item is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    /// Gathered in the lands, for making and mending.
    Stuff,
    /// Used up: see what `says` promises.
    Supply,
    /// One of a set, kept for its own sake.
    Curio,
    /// Given for an errand; cannot be sold.
    Token,
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub says: &'static str,
    pub sort: Sort,
    /// What a trader gives for one, in glims; they ask three times that.
    /// Nought cannot be sold.
    pub worth: u32,
    /// The only land it is found in, if there is one.
    pub land: Option<usize>,
    /// 0 lies all about, 1 takes looking for, 2 is a find.
    pub rare: u8,
}

const fn stuff(
    id: &'static str,
    name: &'static str,
    says: &'static str,
    (land, rare, worth): (usize, u8, u32),
) -> Item {
    Item {
        id,
        name,
        says,
        sort: Sort::Stuff,
        worth,
        land: Some(land),
        rare,
    }
}

const fn supply(id: &'static str, name: &'static str, says: &'static str, worth: u32) -> Item {
    Item {
        id,
        name,
        says,
        sort: Sort::Supply,
        worth,
        land: None,
        rare: 0,
    }
}

const fn token(id: &'static str, name: &'static str, says: &'static str) -> Item {
    Item {
        id,
        name,
        says,
        sort: Sort::Token,
        worth: 0,
        land: None,
        rare: 0,
    }
}

/// What every part may count on: three things to a land, and supplies. A
/// part's own items go in its own list below.
pub const COMMON: &[Item] = &[
    stuff(
        "straw",
        "Golden straw",
        "Still warm. Nobody has told it the sun is out.",
        (0, 0, 2),
    ),
    stuff("acorn", "Acorn", "An oak, folded small.", (0, 1, 5)),
    stuff(
        "feather",
        "Owl feather",
        "Falls without a sound, as it flew.",
        (0, 2, 14),
    ),
    stuff(
        "reed",
        "Lake reed",
        "Splits into cane, twists into cord.",
        (1, 0, 2),
    ),
    stuff(
        "blossom",
        "Linden blossom",
        "Tea, if you wait. Honey, if you wait longer.",
        (1, 1, 6),
    ),
    stuff(
        "pearl",
        "Lake pearl",
        "A drop of Stillwater that decided to stay.",
        (1, 2, 16),
    ),
    stuff(
        "resin",
        "Larch resin",
        "The tree's own lamp oil. It was saving it.",
        (2, 0, 3),
    ),
    stuff(
        "crystal",
        "Rock crystal",
        "Clear as the air it was dug from.",
        (2, 1, 7),
    ),
    stuff(
        "edelweiss",
        "Edelweiss",
        "Grows where nobody asked it to, and does well.",
        (2, 2, 18),
    ),
    stuff(
        "driftwood",
        "Driftwood",
        "Dry, light, and already most of the way to being something.",
        (3, 0, 3),
    ),
    stuff(
        "seaglass",
        "Sea glass",
        "A bottle's second thoughts.",
        (3, 1, 7),
    ),
    stuff(
        "amber",
        "Amber",
        "An afternoon from before there were people to miss it.",
        (3, 2, 20),
    ),
    stuff(
        "petal",
        "Cherry petals",
        "A handful of the ten days.",
        (4, 0, 4),
    ),
    stuff(
        "bamboo",
        "Bamboo",
        "Bends to everyone and gives way to no one.",
        (4, 1, 8),
    ),
    stuff(
        "jade",
        "River jade",
        "The river worked on it for longer than there has been a road.",
        (4, 2, 22),
    ),
    stuff(
        "bellseed",
        "Bell seed",
        "Rings if you forget it is in your pocket.",
        (5, 0, 4),
    ),
    stuff(
        "splinter",
        "Singing splinter",
        "Holds one note, and means it.",
        (5, 1, 9),
    ),
    stuff(
        "stariron",
        "Star iron",
        "Warm on the side that faces home.",
        (5, 2, 26),
    ),
    supply(
        "oil",
        "Flask of oil",
        "Fills the lantern, wherever you are.",
        5,
    ),
    supply(
        "flare",
        "Paper flare",
        "Burns white for a moment. The dark does not care for it.",
        8,
    ),
];

/// Items that belong to one part, each list kept by its own thread of work.
pub const SHOPS: &[Item] = &[];
pub const QUESTS: &[Item] = &[
    token(
        "brassframe",
        "Frame of the Great Lantern",
        "Brass, six-sided. Smells of bread.",
    ),
    token(
        "lakeglass",
        "Glass of the Great Lantern",
        "Four panes, with the far shore in them.",
    ),
    token(
        "bellcap",
        "Cap of the Great Lantern",
        "A bell that keeps quiet.",
    ),
    token(
        "greatlens",
        "Lens of the Great Lantern",
        "One join in it, so that it knows it was mended.",
    ),
    token(
        "paperwick",
        "Wick of the Great Lantern",
        "Will not burn for anyone in a hurry.",
    ),
    token(
        "loaf",
        "Marta's first loaf",
        "It is a rule. She has just made it.",
    ),
    token(
        "wrenshat",
        "Orsolya's hat",
        "Keeps the rain off better than wisdom does.",
    ),
];
pub const FINDS: &[Item] = &[];
pub const DARES: &[Item] = &[];

pub fn all() -> impl Iterator<Item = &'static Item> {
    COMMON
        .iter()
        .chain(SHOPS)
        .chain(QUESTS)
        .chain(FINDS)
        .chain(DARES)
}

pub fn item(id: &str) -> Option<&'static Item> {
    all().find(|i| i.id == id)
}
