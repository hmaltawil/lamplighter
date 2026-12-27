//! What the places along the lanes are called, and what is said at them.

use crate::gfx::roam::wayside::Kind;

pub type Lines = &'static [&'static str];

pub fn pick(from: Lines, n: usize) -> &'static str {
    from[n % from.len()]
}

pub fn slot(kind: Kind) -> usize {
    match kind {
        Kind::View => 0,
        Kind::Song => 1,
        Kind::Rest => 2,
        Kind::Bell => 3,
    }
}

/// By land and `slot`: its name, and what is noticed on finding it.
const PLACES: [[(&str, &str); 4]; 6] = [
    [
        ("The Long Stile", "Somebody carried a spyglass up here, and thought to leave it."),
        ("The Five Aunts", "Five stones, all leaning in, as if you had walked into the middle of something."),
        ("The Shepherd's Hut", "The door is on the latch and the fire is laid. The sheep are elsewhere."),
        ("The Field Bell", "It used to call people in to supper. Now it calls, and waits."),
    ],
    [
        ("The Leaning Rail", "The rail is worn smooth in one place, about the width of two elbows."),
        ("The Five Boatmen", "Five bells for five boats. The boats came home. The bells stayed."),
        ("The Woodcutters' Roof", "Dry wood along the back, stacked by someone who minded."),
        ("The Fog Bell", "Rung for whoever is out there, whether or not anyone is."),
    ],
    [
        ("The Old Man", "Everybody who gets this far adds a stone. He has grown."),
        ("The Cold Choir", "Five slabs on end. The wind goes round them, not between."),
        ("The Last Shelter", "Somebody has left a blanket. It is folded better than you would have."),
        ("The Wind Arch", "It has rung by itself in every storm for two hundred years, and once when there was none."),
    ],
    [
        ("Nobody's Temple", "Nobody knows whose it was. The view was always the point."),
        ("The Sea Jars", "Five jars with nothing in them but weather."),
        ("The Striped Shade", "Cushions, a rug, and a fire for after dark. No owner, and no notice either."),
        ("The Bell With No Church", "They meant to build the rest."),
    ],
    [
        ("The Small Gate", "You could walk round it. Nobody does."),
        ("Five Glass Bells", "Each has a strip of paper to catch the wind, and a wish on it, washed pale."),
        ("The House With No Walls", "The kettle is on the table. The table is on the mat. All is where it should be."),
        ("The Evening Bell", "One stroke is enough. It takes its time."),
    ],
    [
        ("The Snow Cairn", "Under the snow, stones. Under the stones, they say, a very good joke."),
        ("The Rune Sisters", "Five of them, and each has cut her own name. None agrees on the spelling."),
        ("The Fire Tent", "The hides are stiff with frost and the furs inside are dry."),
        ("The Storm Bell", "When you cannot see your own hand, you can still hear this."),
    ],
];

pub fn name(land: usize, kind: Kind) -> &'static str {
    PLACES[land][slot(kind)].0
}

pub fn noticed(land: usize, kind: Kind) -> &'static str {
    PLACES[land][slot(kind)].1
}

/// What is on offer among those that sing: to hear them, and to have one
/// sound.
pub const SINGERS: [(&str, &str); 6] = [
    ("Listen to the stones", "Touch the stone"),
    ("Listen to the bells", "Ring the bell"),
    ("Listen to the slabs", "Touch the slab"),
    ("Listen to the jars", "Blow across the jar"),
    ("Listen to the glass", "Ring the glass"),
    ("Listen to the stones", "Touch the stone"),
];

pub const SING: &str = "They sing, and wait. Give it back to them in the same order.";
pub const AGAIN: &str = "Not quite. They sing it over, without any reproach.";
pub const MORE: &str = "They like that. There is a little more of it.";
pub const SUNG: &str =
    "That was all of it. They hum to themselves now, and will play whatever you like.";

/// By the fire, one after another.
const FIRESIDE: [Lines; 6] = [
    &[
        "Your boots begin to steam. It is not a dignified smell.",
        "There are initials cut in the log. There is always room for one more pair.",
        "Something small runs over your foot, thinks better of it, and runs back.",
    ],
    &[
        "The lake says the same thing over and over. It does not seem to mind.",
        "A leaf comes down, takes its time, and lands in the fire.",
        "You could count the lamps from here. You count them twice.",
    ],
    &[
        "Up here you can hear how far away everything is.",
        "The stones by the fire tick as they warm.",
        "Somewhere below, a cowbell. Somewhere above, nothing at all.",
    ],
    &[
        "The rope creaks, the cloth breathes, the sea does the rest.",
        "Somebody left half a lemon. You leave it for the next one.",
        "It is hard to hurry on a cushion.",
    ],
    &[
        "The kettle has opinions. You let it finish.",
        "A petal lands on your sleeve and stays for the whole of the fire.",
        "Nobody has said anything for some time. It is very good company.",
    ],
    &[
        "The cold stops at the edge of the light, like a dog that is not allowed in.",
        "The snow squeaks somewhere out in the dark, and then it does not.",
        "You can feel your ears again. They were there the whole time.",
    ],
];

pub fn by_fire(land: usize, n: usize) -> &'static str {
    pick(FIRESIDE[land], n)
}

/// What someone met on the way says: of a place ("The Five Aunts", by the
/// lane to somewhere), with the lane dark, and with every lamp of it lit.
pub fn rumour(land: usize, kind: Kind, lane: &str) -> String {
    let name = name(land, kind);
    match kind {
        Kind::View => format!("If you want to see where you are, there is {name}. By {lane}."),
        Kind::Song => format!("Have you heard {name}? They sing. By {lane}. Go quietly."),
        Kind::Rest => format!("You look cold. There is {name}, by {lane}. The wood is dry."),
        Kind::Bell => {
            format!("Lost something? Ring {name}, by {lane}. Something always answers.")
        }
    }
}

pub const DARK: Lines = &[
    "I used to know this lane by its lamps. Now I know it by its puddles.",
    "It is longer in the dark. I have measured.",
    "I sing as I go. It keeps them off, or it keeps me company. One of those.",
    "I was told a lamplighter was about. You are taller than I was told. Or shorter.",
    "Mind the ditch. I have already minded it once today.",
    "Three villages, and the same news in each. I carry it anyway.",
];
pub const LIT: Lines = &[
    "Every lamp of it burning. I forgot to hurry.",
    "I can see my own feet. I had been wondering about them.",
    "Whoever lit these did it properly. Even the crooked one.",
    "I shall go home by this lane as well. It is not shorter. I like it.",
    "Last night I met four people. Before you came I met none, and heard two.",
];
