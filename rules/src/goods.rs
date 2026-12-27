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

/// Kept because someone gave it: never sold.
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

/// Kept for its own sake: never sold.
const fn curio(
    id: &'static str,
    name: &'static str,
    says: &'static str,
    land: Option<usize>,
) -> Item {
    Item {
        id,
        name,
        says,
        sort: Sort::Curio,
        worth: 0,
        land,
        rare: 2,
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
        "birchbark",
        "Birch bark",
        "Takes a flame wet, and a letter dry.",
        (5, 0, 4),
    ),
    stuff(
        "antler",
        "Shed antler",
        "Put down on purpose. There will be another next year.",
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
/// For the horse.
pub const HORSE: &[Item] = &[supply(
    "apple",
    "Russet apple",
    "Too sharp for you. The horse has no such opinion.",
    2,
)];
pub const FINDS: &[Item] = &[
    supply(
        "gust",
        "Bottled gust",
        "Pull the cork and hold on to your hat. It throws you up as high as a steeple.",
        6,
    ),
    supply(
        "needle",
        "Straw needle",
        "Hang it from its thread and it leans towards whatever is hidden nearest.",
        6,
    ),
    supply(
        "cake",
        "Linden cake",
        "Honey and patience. For a while you gather two of everything.",
        8,
    ),
    curio(
        "spoon",
        "Miller's spoon",
        "Worn thin on one side. He was left-handed.",
        Some(0),
    ),
    curio(
        "weathercock",
        "Weathercock",
        "Came down in the great gale and has pointed at the ground ever since.",
        Some(0),
    ),
    curio(
        "handbell",
        "Harvest bell",
        "Rung once a year, for supper. Ring it, and all there is to gather near you shines.",
        Some(0),
    ),
    curio(
        "owljug",
        "Owl jug",
        "Pours well. Watches you do it.",
        Some(0),
    ),
    curio(
        "millstone",
        "Small millstone",
        "The apprentice's first. It has never ground anything but time.",
        Some(0),
    ),
    curio(
        "goldear",
        "Golden ear",
        "The last ear of the last good harvest. It turned, as they do, and then kept going.",
        Some(0),
    ),
    curio(
        "goblet",
        "Hall goblet",
        "There is a tide mark inside it.",
        Some(1),
    ),
    curio(
        "oldkey",
        "Drowned key",
        "The door it opens is forty feet down, and open.",
        Some(1),
    ),
    curio(
        "swan",
        "Pewter swan",
        "One of a pair. The other is still looking.",
        Some(1),
    ),
    curio(
        "signet",
        "Signet ring",
        "It seals letters with a small wave.",
        Some(1),
    ),
    curio(
        "mirror",
        "Hand mirror",
        "Keeps a little light back for whoever asks. It fills some of the lantern.",
        Some(1),
    ),
    curio(
        "lakecrown",
        "Lake king's crown",
        "He took it off to swim.",
        Some(1),
    ),
    curio(
        "cowbell",
        "Lead cow's bell",
        "A low C. The whole herd would follow it over the pass.",
        Some(2),
    ),
    curio(
        "marmot",
        "Whittled marmot",
        "One winter, one knife, one marmot.",
        Some(2),
    ),
    curio(
        "alphorn",
        "Short alphorn",
        "For short valleys. A stray spark that hears it comes to look.",
        Some(2),
    ),
    curio(
        "frostflask",
        "Flask of first frost",
        "Do not open it near the washing.",
        Some(2),
    ),
    curio(
        "cuckoo",
        "Cuckoo clock",
        "The cuckoo has gone over the border. The clock is still right.",
        Some(2),
    ),
    curio(
        "summitstar",
        "Summit star",
        "It was on top. Somebody had to put it there, and nobody says who.",
        Some(2),
    ),
    curio(
        "bottleship",
        "Ship in a bottle",
        "She was built there, and has never minded.",
        Some(3),
    ),
    curio(
        "spyglass",
        "Keeper's spyglass",
        "It finds what is hidden the way you look, and puts it on the map.",
        Some(3),
    ),
    curio(
        "spiral",
        "Spiral shell",
        "Hold it to your ear. It is asking who is there.",
        Some(3),
    ),
    curio(
        "compass",
        "Stubborn compass",
        "Points home. Not yours.",
        Some(3),
    ),
    curio(
        "anchor",
        "Little anchor",
        "Kept a rowing boat in its place for thirty years.",
        Some(3),
    ),
    curio(
        "firstlens",
        "First lens",
        "The lighthouse saw by this before it had its big one.",
        Some(3),
    ),
    curio(
        "teabowl",
        "Mended bowl",
        "Broken once, and better for it.",
        Some(4),
    ),
    curio(
        "fan",
        "Folding fan",
        "One wave lifts a sail, or hurries a boat along.",
        Some(4),
    ),
    curio(
        "papercrane",
        "Paper crane",
        "Number nine hundred and ninety-nine.",
        Some(4),
    ),
    curio(
        "spintop",
        "Spinning top",
        "Still going when it was put away.",
        Some(4),
    ),
    curio(
        "foxmask",
        "Fox mask",
        "For the festival. The fox wore one of a person.",
        Some(4),
    ),
    curio(
        "goldkoi",
        "Golden koi",
        "Swam up the falls, as in the story. This is what the story leaves out.",
        Some(4),
    ),
    curio(
        "horncup",
        "Horn cup",
        "It cannot be put down until it is empty. That was the idea.",
        Some(5),
    ),
    curio(
        "boneskate",
        "Bone skate",
        "One of two. The other got across.",
        Some(5),
    ),
    curio(
        "runestick",
        "Rune stick",
        "It says: gone for firewood, back soon.",
        Some(5),
    ),
    curio(
        "brooch",
        "Silver brooch",
        "Held a cloak shut through a hundred winters, and one wedding.",
        Some(5),
    ),
    curio(
        "sledgebell",
        "Sledge bell",
        "Horses remember it. Ring it in the saddle, and yours runs.",
        Some(5),
    ),
    curio(
        "northjar",
        "Jar of northern light",
        "Somebody held it up at the right moment and was quick with the lid.",
        Some(5),
    ),
    curio(
        "keep_vale",
        "Miller's thumb",
        "A miller could tell good corn by touch. Now and then your hands come back with two.",
        Some(0),
    ),
    curio(
        "keep_lake",
        "Swan feather pennant",
        "Your boat goes quicker, and holds its neck up.",
        Some(1),
    ),
    curio(
        "keep_pass",
        "Herder's staff",
        "Slopes argue less with someone who carries one.",
        Some(2),
    ),
    curio(
        "keep_coast",
        "Keeper's wick",
        "Trimmed the way the lighthouse has it. Your lantern shines further.",
        Some(3),
    ),
    curio(
        "keep_sakura",
        "Silk streamer",
        "Tied to the glider, it finds the wind. You hold one gust more.",
        Some(4),
    ),
    curio(
        "keep_winter",
        "Reindeer bell",
        "It hears hidden things before you do.",
        Some(5),
    ),
    curio(
        "pin",
        "Feather pin",
        "Your sail comes down more slowly for it.",
        None,
    ),
    curio(
        "whistle",
        "Acorn whistle",
        "Two notes. The horse knows the second one means oats.",
        None,
    ),
    curio(
        "cord",
        "Frost cord",
        "Round a carried flame it burns slow and even.",
        None,
    ),
    curio(
        "glasseye",
        "Glass eye",
        "Look through it and hidden things hum a little louder.",
        None,
    ),
    curio(
        "button",
        "Amber button",
        "It has some light of its own to lend the lantern.",
        None,
    ),
    curio(
        "hook",
        "Jade hook",
        "What you reach for comes the last inch by itself.",
        None,
    ),
    curio(
        "clasp",
        "Star clasp",
        "The wind comes back to you sooner.",
        None,
    ),
];
pub const DARES: &[Item] = &[
    keepsake(
        "murkstraw",
        "Straw from Old Murk",
        "It went back to being a hat. This was left over.",
        0,
    ),
    keepsake(
        "clapper",
        "Clapper of the Drowned Bell",
        "It says nothing now, and seems the happier for it.",
        1,
    ),
    keepsake(
        "hornring",
        "Ring from the Lost Herder's horn",
        "One for every winter it was out looking.",
        2,
    ),
    keepsake(
        "falselight",
        "The Wrecker's glass",
        "Green, and cold. Good for looking at the sun through.",
        3,
    ),
    keepsake(
        "mothwing",
        "Scrap of the Paper Moth",
        "Somebody had written on it, once: come home before dark.",
        4,
    ),
    keepsake(
        "nightthread",
        "Thread of the Long Night",
        "Black, until you hold it up. Then there are stars in it.",
        5,
    ),
];

/// Left by the great ones: not for selling.
const fn keepsake(id: &'static str, name: &'static str, says: &'static str, land: usize) -> Item {
    Item {
        id,
        name,
        says,
        sort: Sort::Curio,
        worth: 0,
        land: Some(land),
        rare: 2,
    }
}

pub fn all() -> impl Iterator<Item = &'static Item> {
    COMMON
        .iter()
        .chain(SHOPS)
        .chain(QUESTS)
        .chain(HORSE)
        .chain(FINDS)
        .chain(DARES)
}

pub fn item(id: &str) -> Option<&'static Item> {
    all().find(|i| i.id == id)
}
