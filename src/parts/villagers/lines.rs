//! What villagers are called, what they wear, and what they say.

use crate::parts::quests::story::{Dress, Hat};

pub type Lines = &'static [&'static str];

pub fn pick(from: Lines, n: usize) -> &'static str {
    from[n % from.len()]
}

const SHE: [Lines; 6] = [
    &[
        "Nell", "Agnes", "Bess", "Hettie", "Maud", "Dorothy", "Winnie", "Clara", "Ivy", "Rose",
        "Edith", "Peg",
    ],
    &[
        "Liesel", "Vreni", "Klara", "Rosalind", "Annika", "Trudi", "Marlene", "Elke", "Heidi",
        "Berta", "Ilse", "Lotte",
    ],
    &[
        "Ladina", "Seraina", "Mengia", "Braida", "Onna", "Chatrina", "Ursina", "Aita", "Nesa",
        "Barla", "Tina", "Madlaina",
    ],
    &[
        "Rosa", "Chiara", "Giulia", "Bianca", "Lucia", "Marina", "Elena", "Sofia", "Carla", "Ines",
        "Gemma", "Pia",
    ],
    &[
        "Yuki", "Aiko", "Emi", "Kiku", "Natsu", "Tomoe", "Rin", "Sachi", "Mei", "Fumi", "Chiyo",
        "Ume",
    ],
    &[
        "Astrid", "Runa", "Inga", "Solveig", "Liv", "Hedda", "Marit", "Synne", "Ragna", "Tuva",
        "Gudrun", "Berit",
    ],
];
const HE: [Lines; 6] = [
    &[
        "Wilf", "Harold", "Tom", "Alfie", "George", "Percy", "Ned", "Arthur", "Stan", "Jack",
        "Bert", "Sid",
    ],
    &[
        "Emil", "Jakob", "Otto", "Felix", "Konrad", "Ruedi", "Anton", "Walter", "Hannes", "Beat",
        "Egon", "Kaspar",
    ],
    &[
        "Gieri",
        "Duri",
        "Curdin",
        "Flurin",
        "Reto",
        "Andri",
        "Jon",
        "Gian-Marchet",
        "Linard",
        "Not",
        "Luzi",
        "Clo",
    ],
    &[
        "Aldo", "Beppe", "Carlo", "Dario", "Enzo", "Franco", "Livio", "Marco", "Pietro", "Renzo",
        "Sandro", "Tullio",
    ],
    &[
        "Taro", "Jiro", "Ken", "Shiro", "Daichi", "Goro", "Isamu", "Masa", "Noboru", "Ryo",
        "Satoru", "Yasu",
    ],
    &[
        "Olav", "Leif", "Einar", "Sten", "Arne", "Halvor", "Knut", "Magnus", "Nils", "Sverre",
        "Tore", "Ulf",
    ],
];

pub fn name(land: usize, she: bool, n: usize) -> &'static str {
    let from = if she { SHE } else { HE }[land];
    // (Three villages of eight: whoever shares a name lives in another.)
    from[(n + n / from.len()) % from.len()]
}

/// Coats, each with the trim and sleeves that go with it, and hats.
type Cloth = ([f32; 3], [f32; 3], [u8; 3]);

const CLOTH: [[Cloth; 5]; 6] = [
    [
        ([0.20, 0.10, 0.05], [0.46, 0.36, 0.20], [158, 142, 112]),
        ([0.07, 0.11, 0.17], [0.42, 0.40, 0.34], [150, 152, 150]),
        ([0.13, 0.17, 0.08], [0.44, 0.32, 0.13], [140, 134, 104]),
        ([0.26, 0.07, 0.05], [0.50, 0.42, 0.30], [170, 154, 128]),
        ([0.24, 0.19, 0.13], [0.20, 0.08, 0.05], [176, 166, 142]),
    ],
    [
        ([0.05, 0.13, 0.12], [0.46, 0.38, 0.22], [146, 148, 134]),
        ([0.22, 0.08, 0.10], [0.42, 0.36, 0.30], [160, 140, 130]),
        ([0.30, 0.17, 0.05], [0.12, 0.07, 0.04], [170, 156, 126]),
        ([0.10, 0.08, 0.16], [0.44, 0.38, 0.42], [136, 128, 146]),
        ([0.15, 0.15, 0.13], [0.36, 0.12, 0.06], [156, 152, 140]),
    ],
    [
        ([0.24, 0.05, 0.04], [0.52, 0.48, 0.40], [182, 174, 158]),
        ([0.06, 0.10, 0.07], [0.50, 0.38, 0.16], [176, 168, 148]),
        ([0.11, 0.09, 0.08], [0.44, 0.10, 0.06], [172, 164, 146]),
        ([0.06, 0.09, 0.18], [0.50, 0.44, 0.34], [168, 168, 164]),
        ([0.27, 0.21, 0.14], [0.10, 0.14, 0.08], [150, 136, 110]),
    ],
    [
        ([0.44, 0.40, 0.32], [0.08, 0.24, 0.36], [206, 196, 176]),
        ([0.07, 0.24, 0.30], [0.56, 0.50, 0.38], [200, 192, 172]),
        ([0.50, 0.24, 0.07], [0.52, 0.48, 0.38], [204, 188, 158]),
        ([0.38, 0.09, 0.06], [0.54, 0.46, 0.32], [198, 180, 156]),
        ([0.17, 0.24, 0.12], [0.54, 0.48, 0.32], [192, 186, 160]),
    ],
    [
        ([0.05, 0.08, 0.17], [0.52, 0.50, 0.44], [116, 124, 146]),
        ([0.36, 0.13, 0.17], [0.56, 0.48, 0.42], [176, 130, 134]),
        ([0.15, 0.20, 0.13], [0.52, 0.46, 0.30], [138, 144, 120]),
        ([0.24, 0.20, 0.24], [0.44, 0.13, 0.14], [150, 142, 152]),
        ([0.30, 0.22, 0.12], [0.09, 0.10, 0.18], [164, 146, 116]),
    ],
    [
        ([0.22, 0.05, 0.045], [0.58, 0.54, 0.46], [130, 122, 112]),
        ([0.045, 0.09, 0.18], [0.56, 0.52, 0.46], [104, 116, 132]),
        ([0.11, 0.14, 0.10], [0.50, 0.12, 0.06], [118, 116, 100]),
        ([0.26, 0.19, 0.12], [0.42, 0.10, 0.06], [130, 112, 90]),
        ([0.13, 0.12, 0.13], [0.52, 0.46, 0.36], [116, 112, 110]),
    ],
];

pub fn dress(land: usize, she: bool, old: bool, n: usize) -> Dress {
    let (coat, trim, sleeves) = CLOTH[land][(n * 3 + n / 5) % 5];
    let (hat, hat_colour) = match (land, she, n % 4) {
        (4, _, 0..=2) => (Hat::Cone, [0.42, 0.31, 0.14]),
        (5, _, 0) => (Hat::Hood, coat.map(|c| 0.8 * c)),
        (5, _, _) => (Hat::Bobble, CLOTH[5][(n + 1) % 5].0),
        (3, false, 0..=2) => (Hat::Brim(0.09), [0.52, 0.42, 0.24]),
        (_, true, 0 | 2) => (Hat::Scarf, CLOTH[land][(n + 2) % 5].0),
        (_, true, _) => (Hat::Brim(0.08), [0.44, 0.33, 0.16]),
        (2, false, _) => (Hat::Brim(0.13), [0.09, 0.10, 0.06]),
        (_, false, 1 | 3) => (Hat::Cap, CLOTH[land][(n + 3) % 5].0),
        _ => (Hat::Brim(0.10), [0.20, 0.13, 0.06]),
    };
    let long = match (land, she) {
        (4, _) => 0.9,
        (_, true) => 0.92,
        _ => 0.42,
    };
    Dress {
        tall: 0.95 + 0.02 * ((n * 7) % 5) as f32 - if she { 0.03 } else { 0.0 },
        hat,
        hat_colour,
        coat,
        trim,
        sleeves,
        long,
        apron: (she && !old && n % 3 != 1).then(|| trim.map(|c| 0.9 * c)),
        shawl: (old || land == 5 && she).then_some(CLOTH[land][(n + 1) % 5].1),
    }
}

/// Got out of the way of a horse.
pub const WHOA: Lines = &[
    "Steady! There are people attached to these feet.",
    "Whoa! The street was here first.",
    "Easy there! I had plans for this evening.",
    "Mind out! Oh, it's you. Carry on, then.",
    "Goodness. If the light travelled that fast we'd be done by now.",
];

pub const GIFT: Lines = &[
    "Here, I picked too many. It isn't for you. It's for the horse.",
    "Take this for your horse. Flat hand, mind, or it will count your fingers.",
    "I've been saving an apple for whoever lit that beacon. You'll do.",
];

/// What the first to see them says of the last beacon lit.
pub fn news(lit: usize) -> &'static str {
    [
        "It's the lamplighter! We'd stopped looking up.",
        "We saw it! One light, right up there. I had to sit down.",
        "Two of them now! I counted. Then I had everyone else count.",
        "Three! I can see my own front door. It needs painting.",
        "Four lit, and that's daylight, that is. I'd forgotten the colour of that roof.",
        "Five! There's just the one left. We've put a pie by for you.",
        "All six! Come here. No, stay there, I'm crying. All six!",
    ][lit.min(6)]
}

const DARK: Lines = &[
    "I'd ask you in, but I can't find the house.",
    "Stay close to the village after nightfall. The shades don't care for company, and there are more of us.",
    "Keep your lantern fed. A burst of it, just as their eyes flash, and they fall about like skittles.",
    "I said good evening to a post for a week. We'd got quite close.",
    "My lamp's good for the doorstep. Whoever lit the hills had bigger ideas.",
    "If you hear humming out there, it's me, hoping it isn't something else.",
    "They say the beacons used to answer each other. I'd like to hear that said again, only louder.",
    "You're the first new face in a year. Well. The first I've been able to see.",
];
const DUSK: Lines = &[
    "More of us come out for every beacon. We were always here. We just weren't going to walk into things.",
    "You can glide from a lit beacon. The warm air does the work, and you may take the credit.",
    "I found my other shoe this morning. Thank you.",
    "The traders pay well for what grows by the road. I'd pick some, but then I'd have to stop talking.",
    "Have you tried asking at the board? People write down what they won't say.",
    "There's an old chest or two out in the fields. Nobody remembers the way in. That's rather the point of them.",
    "Whistle for that horse and it'll come from anywhere. I whistle for my husband. Nothing.",
    "It gets dark by the last ones, still. Fill your flask before you go up.",
];
const DAY: Lines = &[
    "I've been outside all day. For no reason! That's the reason.",
    "Look at the state of those windows. Isn't it wonderful?",
    "You've done your work here. You're allowed to just sit down, you know.",
    "The children asked what the lamps are for. I said, for next time.",
    "I'd shake your hand, but you've likely had enough of that. Go on, then.",
    "There's something big been seen out on its own ground, now it's light. I'd take a full flask to that.",
    "We're naming a cow after you. It's the best cow.",
    "Other lands must be waiting on you. Let them wait a minute. Stand in the sun.",
];
const RIDER: Lines = &[
    "That's a fine horse. Does it know?",
    "Stroke it now and then. They keep count.",
    "Mine only ever goes one way. Home.",
    "It likes apples best of what grows. And cake best of all, but don't let on I said.",
];
const LAND: [Lines; 6] = [
    &[
        "The barley's in, the hops are up, and the sheep are where they please.",
        "If the mill's turning, there's bread by four.",
        "Tobb counts his sheep out loud. We all know how many there are.",
    ],
    &[
        "The lake's so still you could trip over it.",
        "Ansel says a boat is a house that's changed its mind.",
        "Don't row where the water pulls. It wants a better boat than most of us have.",
    ],
    &[
        "It's four hours up and one long shout down.",
        "The cows know the way to the high meadow. We just carry the cheese back.",
        "If the ground bleats at you and it isn't a goat, stand aside and let it go by.",
    ],
    &[
        "The houses are painted so the boats can find their wives.",
        "A light out at sea that winks at you isn't being friendly.",
        "You can't hurry a tide. You can only be rude to it.",
    ],
    &[
        "The petals come down faster than Old Kenji goes along.",
        "Bow to the gate as you ride under. It has been standing a long while.",
        "Tea is at the third bell. The first two are for finding the cups.",
    ],
    &[
        "We've eleven words for snow, and I'm not saying ten of them in front of you.",
        "Keep moving when the cold one's about. Your light goes thin before your toes do.",
        "Tock's clocks all tell different times. We take the one we like.",
    ],
];

/// The `n`th thing someone says when spoken to.
pub fn talk(land: usize, lit: usize, rides: bool, n: usize) -> &'static str {
    if rides && n.is_multiple_of(3) {
        return pick(RIDER, n / 3 + land);
    }
    if n % 3 == 1 {
        return pick(LAND[land], n / 3 + n);
    }
    let of = match lit {
        0..=2 => DARK,
        3..=5 => DUSK,
        _ => DAY,
    };
    pick(of, n + land * 3)
}
