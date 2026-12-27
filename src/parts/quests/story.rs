//! The people of the six lands and what they ask of a lamplighter: the main
//! story, the side quests and the talk that goes with them. Only words and
//! numbers are here; `mod.rs` plays them.

use lamplighter_rules::pack::Reward;

/// Lines someone says, one at a time.
pub type Lines = &'static [&'static str];

/// Somewhere in a land, found once the land is there to look at.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    /// A beacon, in the order of [`crate::game::Trial`].
    Beacon(usize),
    /// Beside one of the people.
    By(Who),
    /// The nearest (0), the next nearest (1)... of the things of a note in
    /// [`crate::lands::LANDS`].
    Sight(usize, usize),
    /// Metres along the road from where you arrive, and to its right.
    Road(f64, f64),
    /// Where the First Lamp stands.
    First,
    /// A place to stand in one of the land's villages: which, and which of
    /// its places.
    Stand(usize, usize),
    /// Before a front door there.
    Door(usize, usize),
    /// Of the things of a note, the nearest to where someone lives that is
    /// still a walk away.
    Near(usize, Who),
}
use Spot::*;

/// Things that are looked for, picked up or handed over.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thing {
    Cog,
    Glass,
    Bell,
    Lens,
    Cocoon,
    Spark,
    Letter,
    Crate,
    Glider,
    Shell,
    Petal,
    Parcel,
}

/// What leads the way.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Beast {
    Jackdaw,
    /// Not to be run after. It leaves a cocoon wherever it rests.
    Moth,
}

/// A boat with something to say: long flashes are true.
#[derive(PartialEq, Debug)]
pub struct Boat {
    pub name: &'static str,
    pub says: &'static [bool],
    /// What Nerys makes of it.
    pub means: &'static str,
}

/// What a step asks for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Task {
    /// Go and speak to someone; the step's lines are what they say.
    Talk(Who),
    /// The same, with so many of a thing out of the bag.
    Bring(&'static str, u32, Who),
    /// Light this beacon, or so many of any.
    Light(usize),
    Lit(usize),
    /// Do something somewhere: what the prompt says.
    Do(Spot, &'static str),
    /// Gather `n` of a thing strewn within `wide` metres of a place, so high
    /// over the ground (or the water).
    Find {
        what: Thing,
        n: usize,
        round: Spot,
        wide: f64,
        up: f64,
        /// Seconds there are for it.
        within: Option<f64>,
    },
    /// Bring `n` strays to someone: they follow whoever finds them.
    Herd {
        n: usize,
        round: Spot,
        wide: f64,
        to: Who,
    },
    /// Carry something to a place before the time is up.
    Carry {
        what: Thing,
        to: Spot,
        within: f64,
    },
    /// Light `n` small lamps along the road, `gap` metres apart, the first
    /// so far from where you arrive.
    Lamps {
        from: f64,
        n: usize,
        gap: f64,
    },
    /// Follow something that flits ahead, `hops` perches `gap` metres apart,
    /// and at the last do what the prompt says, if it says anything.
    Follow {
        beast: Beast,
        from: Spot,
        hops: usize,
        gap: f64,
        deed: &'static str,
    },
    /// Find `n` things that cannot be seen from afar, only heard.
    Listen {
        what: Thing,
        n: usize,
        round: Spot,
        wide: f64,
    },
    /// Walk with someone who talks on the way; from where, if it is not
    /// where they live.
    Walk {
        who: Who,
        from: Option<Spot>,
        to: Spot,
        says: Lines,
    },
    /// Answer boats out at sea with a lamp, in kind.
    Signal {
        at: Spot,
        boats: &'static [Boat],
    },
}
use Task::*;

pub struct Step {
    pub task: Task,
    /// What to do, and how to go about it.
    pub goal: &'static str,
    pub hint: &'static str,
    /// Said to you (`Talk`), or by the one whose quest it is once it is done.
    pub lines: Lines,
}

const fn step(task: Task, goal: &'static str, hint: &'static str, lines: Lines) -> Step {
    Step {
        task,
        goal,
        hint,
        lines,
    }
}

pub struct Quest {
    /// Kept in saved games: never to be changed.
    pub id: &'static str,
    pub main: bool,
    pub land: usize,
    pub name: &'static str,
    pub giver: Who,
    /// What they say to ask it of you.
    pub asks: Lines,
    /// What has to be done before they will.
    pub needs: &'static str,
    /// What the log says of it once it is done.
    pub after: &'static str,
    pub pays: Reward,
    pub steps: &'static [Step],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Who {
    Marta,
    Tobb,
    Hen,
    Ansel,
    Ida,
    Joss,
    Brannoch,
    Lio,
    Greta,
    Nerys,
    Paolo,
    Dina,
    Hana,
    Kenji,
    Sumi,
    Sigrun,
    Tock,
    Aslak,
    Wren,
}
use Who::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hat {
    /// A wide brim, its crown so high.
    Brim(f32),
    Hood,
    Cap,
    /// A woven cone.
    Cone,
    Scarf,
    Bobble,
}

/// How someone is dressed, their colours in linear light.
#[derive(Clone, Copy)]
pub struct Dress {
    pub tall: f32,
    pub hat: Hat,
    pub hat_colour: [f32; 3],
    pub coat: [f32; 3],
    pub trim: [f32; 3],
    /// Trousers and shirt (sRGB).
    pub sleeves: [u8; 3],
    /// How far down the coat comes: 0 the hips, 1 the ankles.
    pub long: f32,
    pub apron: Option<[f32; 3]>,
    pub beard: Option<[f32; 3]>,
    pub shawl: Option<[f32; 3]>,
    /// Hair worn long, and whether it is put up.
    pub hair: Option<([f32; 3], bool)>,
}

pub struct Person {
    pub who: Who,
    pub name: &'static str,
    pub does: &'static str,
    pub land: usize,
    pub stands: Spot,
    /// Hands out work: the lamplighters' post.
    pub post: bool,
    pub dress: Dress,
    /// What they say with nothing else to say: while the land is dark, and
    /// once it is lit.
    pub dark: Lines,
    pub lit: Lines,
}

const PLAIN: Dress = Dress {
    tall: 1.0,
    hat: Hat::Brim(0.12),
    hat_colour: [0.30, 0.20, 0.09],
    coat: [0.10, 0.08, 0.06],
    trim: [0.45, 0.33, 0.16],
    sleeves: [92, 78, 62],
    long: 0.6,
    apron: None,
    beard: None,
    shawl: None,
    hair: None,
};

/// The post's own colours, the same in every land.
const POST: Dress = Dress {
    hat: Hat::Cap,
    hat_colour: [0.02, 0.055, 0.10],
    coat: [0.025, 0.07, 0.125],
    trim: [0.80, 0.42, 0.06],
    sleeves: [38, 62, 88],
    long: 0.42,
    ..PLAIN
};

const WHITE: [f32; 3] = [0.62, 0.60, 0.56];

pub const PEOPLE: [Person; 19] = [
    // --- The Vale ---
    Person {
        who: Marta,
        name: "Marta Quill",
        does: "Miller, keeper of the Vale",
        land: 0,
        stands: Stand(0, 0),
        post: false,
        dress: Dress {
            hat: Hat::Scarf,
            hat_colour: [0.50, 0.10, 0.06],
            coat: [0.24, 0.17, 0.10],
            trim: [0.55, 0.42, 0.24],
            sleeves: [176, 158, 128],
            long: 0.92,
            apron: Some([0.40, 0.36, 0.28]),
            hair: Some(([0.30, 0.14, 0.05], true)),
            ..PLAIN
        },
        dark: &[
            "Mind the ditch. It was there in the daytime too, but we had the manners to see it.",
            "I grind by feel these nights. The bread comes out surprised.",
        ],
        lit: &[
            "Listen to it turn. You would think it had never stopped.",
            "Come by when the loaves are out. You will know when. The whole Vale does.",
        ],
    },
    Person {
        who: Tobb,
        name: "Tobb Reed",
        does: "Shepherd",
        land: 0,
        stands: Stand(1, 0),
        post: false,
        dress: Dress {
            hat: Hat::Brim(0.09),
            hat_colour: [0.16, 0.12, 0.06],
            coat: [0.17, 0.20, 0.09],
            trim: [0.36, 0.32, 0.18],
            sleeves: [104, 100, 72],
            long: 0.5,
            beard: Some([0.24, 0.13, 0.05]),
            tall: 1.05,
            ..PLAIN
        },
        dark: &["Forty-one, forty-two. No. That one was a bush."],
        lit: &["All there. I count them twice now, for the pleasure of it."],
    },
    Person {
        who: Hen,
        name: "Hen Pockett",
        does: "Post of the Vale",
        land: 0,
        stands: Stand(0, 1),
        post: true,
        dress: POST,
        dark: &["The post goes out in all weathers. It says nothing about all darks, but I checked."],
        lit: &["People write more by daylight. I may need a bigger bag."],
    },
    // --- Stillwater ---
    Person {
        who: Ansel,
        name: "Ansel Thorne",
        does: "Boatwright, keeper of Stillwater",
        land: 1,
        stands: Stand(0, 0),
        post: false,
        dress: Dress {
            hat: Hat::Bobble,
            hat_colour: [0.40, 0.09, 0.05],
            coat: [0.05, 0.11, 0.13],
            trim: [0.40, 0.36, 0.28],
            sleeves: [58, 84, 92],
            long: 0.45,
            beard: Some(WHITE),
            ..PLAIN
        },
        dark: &["A lake this still, in a dark this thick. I have rowed into the shore twice today. The same shore."],
        lit: &["There. You can see which half is the lake again."],
    },
    Person {
        who: Ida,
        name: "Ida Vell",
        does: "Painter",
        land: 1,
        stands: Stand(1, 0),
        post: false,
        dress: Dress {
            hat: Hat::Brim(0.07),
            hat_colour: [0.42, 0.30, 0.13],
            coat: [0.22, 0.09, 0.17],
            trim: [0.55, 0.36, 0.22],
            sleeves: [142, 98, 120],
            long: 0.85,
            shawl: Some([0.48, 0.34, 0.12]),
            tall: 0.97,
            hair: Some(([0.05, 0.03, 0.025], true)),
            ..PLAIN
        },
        dark: &["I have nine paintings of the night now. They are all the same painting."],
        lit: &["Stand there a moment. No, there. You are holding up the composition."],
    },
    Person {
        who: Joss,
        name: "Joss",
        does: "Post of Stillwater",
        land: 1,
        stands: Stand(0, 1),
        post: true,
        dress: Dress { tall: 1.04, ..POST },
        dark: &["Half my round is by boat. The letters don't mind. The biscuits do."],
        lit: &["Good rowing light. Good reading light, too, but I would never."],
    },
    // --- The High Pass ---
    Person {
        who: Brannoch,
        name: "Brannoch",
        does: "Bell founder, keeper of the Pass",
        land: 2,
        stands: Stand(0, 0),
        post: false,
        dress: Dress {
            tall: 1.08,
            hat: Hat::Hood,
            hat_colour: [0.15, 0.10, 0.07],
            coat: [0.18, 0.09, 0.05],
            trim: [0.55, 0.50, 0.42],
            sleeves: [96, 70, 54],
            long: 0.55,
            apron: Some([0.11, 0.06, 0.035]),
            beard: Some([0.30, 0.10, 0.03]),
            ..PLAIN
        },
        dark: &["Keep your voice down. The mountain is trying to remember where it put the snow."],
        lit: &["Hear that? Every bell in its place. That is what morning sounds like."],
    },
    Person {
        who: Lio,
        name: "Lio",
        does: "Aged nine and three quarters",
        land: 2,
        stands: Stand(1, 0),
        post: false,
        dress: Dress {
            tall: 0.74,
            hat: Hat::Bobble,
            hat_colour: [0.52, 0.34, 0.03],
            coat: [0.42, 0.10, 0.05],
            trim: [0.60, 0.50, 0.32],
            sleeves: [70, 88, 120],
            long: 0.4,
            ..PLAIN
        },
        dark: &["I'm not scared. I'm standing near you because it's a good spot."],
        lit: &["I can see my house. It's smaller than I left it."],
    },
    Person {
        who: Greta,
        name: "Greta Stamm",
        does: "Post of the High Pass",
        land: 2,
        stands: Stand(0, 1),
        post: true,
        dress: Dress { shawl: Some([0.42, 0.12, 0.06]), hair: Some(([0.34, 0.22, 0.08], false)), ..POST },
        dark: &["Up here a letter takes three days, or one good slip."],
        lit: &["Clear to the ridge. I could throw the post from here. I have been asked not to."],
    },
    // --- Saltmarsh Coast ---
    Person {
        who: Nerys,
        name: "Captain Nerys Oake",
        does: "Keeper of the light",
        land: 3,
        stands: Stand(0, 0),
        post: false,
        dress: Dress {
            hat: Hat::Cap,
            hat_colour: [0.55, 0.53, 0.47],
            coat: [0.45, 0.27, 0.03],
            trim: [0.62, 0.58, 0.48],
            sleeves: [52, 62, 84],
            long: 0.62,
            hair: Some((WHITE, false)),
            ..PLAIN
        },
        dark: &["Forty years I told ships where not to be. Now I couldn't tell you myself."],
        lit: &["Sleep? In daylight? I suppose I could learn."],
    },
    Person {
        who: Paolo,
        name: "Paolo Brusco",
        does: "Painter of houses",
        land: 3,
        stands: Stand(1, 0),
        post: false,
        dress: Dress {
            hat: Hat::Brim(0.1),
            hat_colour: [0.58, 0.47, 0.27],
            coat: [0.55, 0.52, 0.46],
            trim: [0.06, 0.30, 0.45],
            sleeves: [206, 196, 178],
            long: 0.35,
            apron: Some([0.10, 0.28, 0.42]),
            beard: Some([0.03, 0.025, 0.02]),
            tall: 0.98,
            ..PLAIN
        },
        dark: &["In the dark every house is the same colour. I take it personally."],
        lit: &["Look at that blue. Go on, I'll wait."],
    },
    Person {
        who: Dina,
        name: "Dina Salt",
        does: "Post of the Coast",
        land: 3,
        stands: Stand(0, 1),
        post: true,
        dress: Dress { tall: 0.96, hat: Hat::Scarf, hair: Some(([0.02, 0.014, 0.012], false)), ..POST },
        dark: &["Messages in bottles count as post. I looked it up. Then I wished I hadn't."],
        lit: &["Tide's in, post's out."],
    },
    // --- Sakura Lake ---
    Person {
        who: Hana,
        name: "Hana Mori",
        does: "Paper maker, keeper of the lake",
        land: 4,
        stands: Stand(0, 0),
        post: false,
        dress: Dress {
            tall: 0.95,
            hat: Hat::Cone,
            hat_colour: [0.46, 0.34, 0.15],
            coat: [0.35, 0.09, 0.14],
            trim: [0.62, 0.50, 0.42],
            sleeves: [166, 104, 116],
            long: 1.0,
            shawl: Some([0.56, 0.46, 0.38]),
            hair: Some(([0.012, 0.010, 0.012], true)),
            ..PLAIN
        },
        dark: &["The blossom falls whether it is seen or not. Still, it is nicer to be seen."],
        lit: &["Thank you for the morning. We have put it by the window."],
    },
    Person {
        who: Kenji,
        name: "Old Kenji",
        does: "Sweeper of paths",
        land: 4,
        stands: Stand(1, 0),
        post: false,
        dress: Dress {
            tall: 0.96,
            hat: Hat::Cone,
            hat_colour: [0.30, 0.22, 0.10],
            coat: [0.12, 0.13, 0.14],
            trim: [0.36, 0.34, 0.28],
            sleeves: [112, 112, 108],
            long: 0.9,
            beard: Some(WHITE),
            ..PLAIN
        },
        dark: &["I sweep the path. The tree covers the path. We have an understanding."],
        lit: &["So many petals. I will start tomorrow. Tomorrow there will be more. Good."],
    },
    Person {
        who: Sumi,
        name: "Sumi",
        does: "Post of Sakura Lake",
        land: 4,
        stands: Stand(0, 1),
        post: true,
        dress: Dress { tall: 0.94, hat: Hat::Cone, hat_colour: [0.03, 0.08, 0.14], hair: Some(([0.012, 0.010, 0.012], false)), ..POST },
        dark: &["Each envelope is folded from one sheet. Opening it is considered a little rude."],
        lit: &["The whole lake is writing thank-you letters. Please stop being thanked."],
    },
    // --- Midwinter ---
    Person {
        who: Sigrun,
        name: "Sigrun Holm",
        does: "Ringer of the bell, keeper of Midwinter",
        land: 5,
        stands: Stand(0, 0),
        post: false,
        dress: Dress {
            hat: Hat::Hood,
            hat_colour: [0.20, 0.045, 0.04],
            coat: [0.17, 0.04, 0.04],
            trim: [0.62, 0.58, 0.50],
            sleeves: [120, 116, 108],
            long: 1.0,
            shawl: Some([0.40, 0.38, 0.34]),
            hair: Some((WHITE, true)),
            ..PLAIN
        },
        dark: &["I ring for morning every day, at what I think is morning. It has not come yet. It may be waiting to be asked nicely."],
        lit: &["I rang, and it came up. I am not saying it was me. I am only saying I rang."],
    },
    Person {
        who: Tock,
        name: "Tock",
        does: "Post of Midwinter, and its clocks",
        land: 5,
        stands: Stand(0, 1),
        post: true,
        dress: Dress {
            tall: 0.86,
            hat: Hat::Bobble,
            hat_colour: [0.02, 0.055, 0.10],
            beard: Some([0.52, 0.50, 0.46]),
            ..POST
        },
        dark: &["It has been the same night for a year. The post is still only one day late, if you count it that way. I do."],
        lit: &["Quarter past nine, and light. I had forgotten the two went together."],
    },
    Person {
        who: Aslak,
        name: "Aslak",
        does: "Reindeer herder",
        land: 5,
        stands: Stand(1, 0),
        post: false,
        dress: Dress {
            tall: 1.03,
            hat: Hat::Bobble,
            hat_colour: [0.44, 0.05, 0.03],
            coat: [0.04, 0.09, 0.20],
            trim: [0.58, 0.10, 0.04],
            sleeves: [110, 92, 70],
            long: 0.55,
            shawl: Some([0.46, 0.40, 0.30]),
            beard: Some([0.09, 0.05, 0.025]),
            ..PLAIN
        },
        dark: &["A reindeer can see in the dark. It is just that it will not say what."],
        lit: &["They are lying down facing the sun, all of them. I did not teach them that."],
    },
    Person {
        who: Wren,
        name: "Orsolya Wren",
        does: "Master of the lamplighters",
        land: 5,
        stands: First,
        post: false,
        dress: Dress {
            hat: Hat::Brim(0.14),
            hat_colour: [0.50, 0.36, 0.15],
            coat: [0.46, 0.15, 0.025],
            trim: [0.78, 0.50, 0.12],
            sleeves: [40, 74, 78],
            long: 0.95,
            shawl: Some([0.70, 0.24, 0.035]),
            hair: Some((WHITE, false)),
            ..PLAIN
        },
        dark: &["Not yet. My hands are full."],
        lit: &[
            "It burns well. It always did like company.",
            "Go on, there are roads out there. I shall be here, being warm.",
            "Six people came by this week. I have run out of cups.",
        ],
    },
];

pub fn person(who: Who) -> &'static Person {
    &PEOPLE[who as usize]
}

/// The six pieces of the Great Lantern, each kept by a land's keeper.
pub const PIECES: [&str; 6] = ["Frame", "Glass", "Cap", "Lens", "Wick", "Flame"];

const fn find(what: Thing, n: usize, round: Spot, wide: f64) -> Task {
    Find {
        what,
        n,
        round,
        wide,
        up: 0.0,
        within: None,
    }
}

/// What a chapter of the story gives: a piece of the Great Lantern goes with
/// most of them.
const fn chapter_pays(items: &'static [(&'static str, u32)]) -> Reward {
    Reward {
        glims: 120,
        renown: 40,
        items,
    }
}

const fn pays(glims: u32) -> Reward {
    Reward {
        glims,
        renown: 20,
        items: &[],
    }
}

const DAYBREAK: &str = "Any four beacons will do it. The blue lights show where they wait.";

const BOATS: &[Boat] = &[
    Boat {
        name: "The first boat",
        says: &[true, true, true],
        means: "Three long. That one means: is anybody there? Give them three back.",
    },
    Boat {
        name: "The Perpetua",
        says: &[false, true, false],
        means: "That is the Perpetua. It is either \u{201c}help\u{201d} or \u{201c}herring\u{201d}. Say it back, and we shall see.",
    },
    Boat {
        name: "The last boat",
        says: &[false, false, true, true],
        means: "And that one is my brother. He has not said a word to me in nine years. Carefully, please.",
    },
];

pub const QUESTS: &[Quest] = &[
    // --- the main story ----------------------------------------------------
    Quest {
        id: "main.vale",
        main: true,
        land: 0,
        name: "The dark end of the road",
        giver: Marta,
        asks: &[],
        needs: "",
        after: "Marta kept the brass frame in a flour bin for a year. It still smells of bread.",
        pays: chapter_pays(&[("brassframe", 1)]),
        steps: &[
            step(
                Light(0),
                "Light the first beacon",
                "Follow the blue light, just up the road.",
                &["Hello? Is that a light? Stay there. No, come here. I am by the well."],
            ),
            step(
                Talk(Marta),
                "Speak to the miller",
                "Marta Quill came out when the beacon caught. She is by the well in Candlewick.",
                &[
                    "A light. A real one. I had the kettle on before I believed it.",
                    "You are Orsolya Wren's apprentice. You have her way of standing about in the dark as if it were weather.",
                    "She came through the night the beacons died. They all take their fire from the First Lamp, she said, and the First Lamp had gone out.",
                    "So she took the Great Lantern to pieces, six of them, and left one with a keeper in every land. Then she walked off north, to Midwinter, to see what was the matter.",
                    "That was a year ago. I have her brass frame, safe and dry. But it goes to a lamplighter, not to anyone with a match.",
                    "Light the hilltop. Then we shall see about the mill.",
                ],
            ),
            step(
                Light(1),
                "Light the hilltop beacon",
                "Your horse will take you up. From the top, jump and jump again to open the glider.",
                &["I saw it from the yard. Now, the mill. A jackdaw has had three cogs out of it. It likes the shine. See where it goes home to."],
            ),
            step(
                Follow {
                    beast: Beast::Jackdaw,
                    from: Sight(0, 0),
                    hops: 7,
                    gap: 27.0,
                    deed: "Swap your spare button for three cogs",
                },
                "Follow the jackdaw home",
                "It is by the windmill, with something shiny in its beak. It thinks you have not seen.",
                &["All three, for one button? You were robbed. So was the bird. They fit just inside the mill door, big one last."],
            ),
            step(
                Do(Sight(0, 0), "Set the cogs back in the mill"),
                "Mend the windmill",
                "Take the cogs to the windmill's foot.",
                &["She turns. Hear her grumble. That is a happy mill."],
            ),
            step(Lit(4), "Bring day back to the Vale", DAYBREAK, &[]),
            step(
                Talk(Marta),
                "Go back to Marta",
                "She is by the well in Candlewick, with flour on her hands.",
                &[
                    "Look at it. All that green, and nobody using it.",
                    "Here. The frame of the Great Lantern. Forgive the flour.",
                    "The glass went to Ansel Thorne on Stillwater. He builds boats, and talks to them, so be patient.",
                    "A lit beacon will hold the day here for a while. Only the First Lamp will hold it for good.",
                    "If you find Orsolya, tell her she left without her sandwiches.",
                ],
            ),
        ],
    },
    Quest {
        id: "main.lake",
        main: true,
        land: 1,
        name: "Glass from still water",
        giver: Ansel,
        asks: &[],
        needs: "",
        after: "Four panes, cooled slowly in lake water. Hold them up and the far shore is in them.",
        pays: chapter_pays(&[("lakeglass", 1)]),
        steps: &[
            step(
                Talk(Ansel),
                "Find the boatwright",
                "Ansel Thorne keeps the glass. He is in Reedhaven, talking to a boat.",
                &[
                    "Marta's frame. Then somebody did come. I told the boats somebody would.",
                    "Orsolya gave me four panes to mind, and I minded them. Then the dark came down on the water and I minded them straight into a jetty.",
                    "They floated off in their cases. Lake glass does, it is half lake already.",
                    "Wade out until it is deep and a boat will have you. They are good like that.",
                ],
            ),
            step(
                find(Thing::Glass, 4, Beacon(2), 120.0),
                "Fish out the four panes",
                "Their cases float round the beacon out on the water.",
                &["All four, and hardly a chip. They want firing again. The castle has the only kiln that is hot enough."],
            ),
            step(
                Light(2),
                "Light the beacon on the water",
                "It stands on its raft, not far from the panes.",
                &["Now the lake has a light in the middle of it, as a lake should."],
            ),
            step(
                Do(Sight(1, 0), "Fire the panes in the castle's kiln"),
                "Take the panes to the castle",
                "It stands on its own isle. Row round until you find a way ashore.",
                &["You got in? They never let me in. I have only been asking for thirty years."],
            ),
            step(Lit(4), "Bring day back to Stillwater", DAYBREAK, &[]),
            step(
                Talk(Ansel),
                "Go back to Ansel",
                "He is in Reedhaven, telling a boat about it.",
                &[
                    "Clear as the day you brought. Set them in the frame, so. And so.",
                    "It wants a roof next, or the first rain will have it. Brannoch on the High Pass casts bells. A lantern's cap is only a bell that keeps quiet.",
                    "She stopped here too, you know. Orsolya. She sat on that stone and asked me who looks after the lamplighter.",
                    "I said I would think about it. I am still thinking about it.",
                ],
            ),
        ],
    },
    Quest {
        id: "main.pass",
        main: true,
        land: 2,
        name: "A bell for a roof",
        giver: Brannoch,
        asks: &[],
        needs: "",
        after: "Cast from four cow bells and one long night. Tap it and somewhere a cow looks up.",
        pays: chapter_pays(&[("bellcap", 1)]),
        steps: &[
            step(
                Talk(Brannoch),
                "Find the bell founder",
                "Brannoch works in Bellhorn, close by.",
                &[
                    "Frame. Glass. And no lid on it. You have come a long way to be rained on.",
                    "I had the cap. I melted it. No, listen: the herd was lost in the dark, and a bell was the only thing they would come to. I would do it again.",
                    "So we cast another. Bronze I have not got. But four of the herd shook their bells off round the hay huts, and four bells make a cap.",
                    "Do not go looking for them. A bell is no use to look at, and it is dark besides. Stand still, and listen.",
                ],
            ),
            step(
                Listen {
                    what: Thing::Bell,
                    n: 4,
                    round: Sight(0, 0),
                    wide: 105.0,
                },
                "Listen for the four lost bells",
                "They ring in the wind, somewhere about the hay hut, louder as you come near.",
                &["That is four. Hear the low one? That is Agatha's. She will want something in return."],
            ),
            step(
                Light(1),
                "Light the hilltop beacon",
                "A furnace wants a draught, and the draught comes down from the top.",
                &["There is my draught. Come down to me quickly, the bronze is nearly ready."],
            ),
            step(
                Talk(Brannoch),
                "Collect the hot bronze",
                "Brannoch has it glowing. Glide down, it is quickest.",
                &[
                    "Feel that draught? The furnace is singing. It has not sung in a year.",
                ],
            ),
            step(
                Carry {
                    what: Thing::Bell,
                    to: Sight(2, 0),
                    within: 150.0,
                },
                "Carry the bronze to the chalet",
                "Before it goes dull. Your horse (F) is quickest on the road.",
                &["Did you hear it ring when it went in? That is how you know."],
            ),
            step(Lit(4), "Bring day back to the High Pass", DAYBREAK, &[]),
            step(
                Talk(Brannoch),
                "Go back to Brannoch",
                "In Bellhorn, listening to the hills.",
                &[
                    "A good cap. A quiet one. Take it.",
                    "Next is the lens, on the Saltmarsh Coast. Captain Oake keeps it, and she keeps it polished.",
                    "Orsolya sheltered here two nights. She was not afraid of the dark. She said the dark was only a room nobody had been into lately.",
                ],
            ),
        ],
    },
    Quest {
        id: "main.coast",
        main: true,
        land: 3,
        name: "What the lighthouse sees",
        giver: Nerys,
        asks: &[],
        needs: "",
        after: "Ground by the sea, and finished by Captain Oake, who was stricter.",
        pays: chapter_pays(&[("greatlens", 1)]),
        steps: &[
            step(
                Talk(Nerys),
                "Report to the captain",
                "Captain Oake is in Porto Lume, close by.",
                &[
                    "Lamplighter. You are a year late, and I am glad to see you. Both of those are true.",
                    "The night it went dark I had three boats out. I took the great lens down and ran along the shore with a candle behind it.",
                    "All three came home. The lens did not. It is in five pieces on this coast, and I know the name of every rock that did it.",
                    "Bring me the pieces. I have the patience and I have the putty.",
                ],
            ),
            step(
                find(Thing::Lens, 5, Beacon(0), 190.0),
                "Find the five pieces of lens",
                "They lie about the shore and the road. They catch any light you carry.",
                &["Five. Good. While the putty sets, there are three boats past the bar, and nobody has answered them in a year. Go up to the lighthouse and be polite."],
            ),
            step(
                Signal {
                    at: Sight(0, 0),
                    boats: BOATS,
                },
                "Answer the boats from the lighthouse",
                "There is a lamp with a shutter at its foot. Whatever they flash, flash it back.",
                &["He says: sorry, it was dark. Nine years, and it was dark. Well. So it was. Now give them the beacon on the water, and they can all come in."],
            ),
            step(
                Light(2),
                "Light the beacon on the water",
                "The boats have asked for it by name.",
                &["That is one for the boats. They are flashing their thanks. Very poor spelling."],
            ),
            step(Lit(4), "Bring day back to the Coast", DAYBREAK, &[]),
            step(
                Talk(Nerys),
                "Report back to the captain",
                "In Porto Lume, with a cloth in her hand.",
                &[
                    "The great lens. You will find one join in it. I left it so it would know it had been mended.",
                    "You have everything now but something to burn. The wick is with Hana Mori, at Sakura Lake.",
                    "I asked Orsolya why she went alone. She said that nobody had offered.",
                    "I have thought about that on a good many night watches.",
                ],
            ),
        ],
    },
    Quest {
        id: "main.sakura",
        main: true,
        land: 4,
        name: "Paper, thread and patience",
        giver: Hana,
        asks: &[],
        needs: "",
        after: "Silk and mulberry paper, twisted one way by Hana and the other way by the wind.",
        pays: chapter_pays(&[("paperwick", 1)]),
        steps: &[
            step(
                Talk(Hana),
                "Visit the paper maker",
                "Hana Mori lives in Hanamura, close by.",
                &[
                    "Come in out of the dark. There is no in, but come anyway.",
                    "Your teacher left me a wick. I am sorry to say it was used. The village had one winter's night with no fire and a child on the way.",
                    "The child is well, and very loud. So: a new wick. It needs silk, paper, and patience. I have the paper.",
                    "The silk moths spin among the cherry trees. Six cocoons, the empty ones, please. Follow a moth, and walk. They do not care for running.",
                ],
            ),
            step(
                Follow {
                    beast: Beast::Moth,
                    from: Sight(4, 0),
                    hops: 6,
                    gap: 21.0,
                    deed: "",
                },
                "Walk with the silk moth",
                "It leaves an empty cocoon wherever it rests. Walk after it. If you run, it hides.",
                &["Six, and you are not even out of breath. Then you have found the patience, too. Light the stone lanterns, and don't hurry those either."],
            ),
            step(
                Lamps {
                    from: 40.0,
                    n: 7,
                    gap: 55.0,
                },
                "Light seven stone lanterns",
                "They stand beside the road, small cousins of the beacons.",
                &["Now the path knows where it is going. The thread is twisted. It must hang where the wind comes off the water."],
            ),
            step(
                Do(Sight(1, 0), "Hang the wick beneath the great gate"),
                "Hang the wick at the great gate",
                "It stands in the lake, where the wind goes through.",
                &["It will be dry by daylight. So, when you are ready, some daylight."],
            ),
            step(Lit(4), "Bring day back to Sakura Lake", DAYBREAK, &[]),
            step(
                Talk(Hana),
                "Go back to Hana",
                "In Hanamura, watching the petals land.",
                &[
                    "Here is your wick. It will not burn for anyone in a hurry.",
                    "Frame, glass, cap, lens and wick. There is only the flame left, and no one on this side has it.",
                    "The road goes on north from my lake, to Midwinter, where the sun has not come up since. Orsolya bowed to the gate before she went. I thought that was well brought up.",
                    "She is still there. The geese come down from the north, and they are not worried. Geese would say.",
                ],
            ),
        ],
    },
    Quest {
        id: "main.north",
        main: true,
        land: 5,
        name: "The First Lamp",
        giver: Sigrun,
        asks: &[],
        needs: "",
        after: "It burns at the end of the road. Someone looks in on it now and then. Usually several people.",
        pays: Reward {
            glims: 200,
            renown: 40,
            items: &[],
        },
        steps: &[
            step(
                Talk(Sigrun),
                "Find the bell ringer",
                "Sigrun Holm is in Hearthby, close by.",
                &[
                    "Come in to the fire. There is one. It is small, but it has manners.",
                    "Your master came through here a year ago, going up to the First Lamp. I said wait for morning. She said that was rather the point.",
                    "She writes in chalk as she goes, so as to have somebody to talk to. It is on the rune stone, and on the wall of the old turf house, and on the church door.",
                    "I have not read it. It seemed private. But you are family, or near enough.",
                ],
            ),
            step(
                Do(Sight(1, 0), "Read the chalk on the rune stone"),
                "Read the rune stone",
                "Somebody has written under the old letters, in chalk.",
                &[],
            ),
            step(
                Do(Sight(3, 0), "Read the chalk on the turf house"),
                "Read the wall of the turf-roofed house",
                "Low down, out of the wind, where somebody sat for a while.",
                &[],
            ),
            step(
                Do(Sight(0, 0), "Read the chalk on the church door"),
                "Read the door of the stave church",
                "It stands in Stavholm. The letters are smaller here. Her hands were cold.",
                &["You have read it, then. I can see that you have. Light the beacons, all of them. She has waited long enough in the dark."],
            ),
            step(
                Lit(6),
                "Light all six beacons",
                "The First Lamp is a long way from anywhere. She will want to see the way back.",
                &["I can see the hill now. There is somebody up there. She is standing up."],
            ),
            step(
                Do(First, "Put the Great Lantern together"),
                "Bring the Great Lantern to the First Lamp",
                "Frame, glass, cap, lens and wick. She has the rest.",
                &["Frame. Glass. That dreadful quiet bell. You found them all. Hold it steady, here comes the ember. There. That is every beacon out, everywhere, till this is lit. Oh. And there go the sparks. Catch them, would you?"],
            ),
            step(
                Find {
                    what: Thing::Spark,
                    n: 7,
                    round: First,
                    wide: 46.0,
                    up: 0.6,
                    within: Some(75.0),
                },
                "Catch the first sparks",
                "Seven of them, before they go out.",
                &["Every one. Quick now, while they are warm."],
            ),
            step(
                Do(First, "Light the First Lamp"),
                "Light the First Lamp",
                "It is yours to do.",
                &["Now, who is that? There are lanterns on the hill. A whole string of them. They are coming up."],
            ),
            step(
                Talk(Wren),
                "Speak to Orsolya",
                "She is by the First Lamp, warming her hands.",
                &[
                    "There. Let me look at it. Let me look at you.",
                    "A year I stood here with a spark in my hands, thinking: somebody will come. Then thinking: why would they? Nobody ever had.",
                    "That was all that was wrong with it, you know. It was never the dark. It was only that nobody visited.",
                    "And now look. I count more of them than I can count.",
                    "I am stopping here a while. My feet have earned it. So the road is yours.",
                    "Master of the lamplighters. It sounds grand. Mostly it is walking.",
                    "There is one more thing, when you have your breath back. Ask me.",
                ],
            ),
        ],
    },
    // --- on the side -------------------------------------------------------
    Quest {
        id: "side.sheep",
        main: false,
        land: 0,
        name: "Counting sheep",
        giver: Tobb,
        asks: &[
            "You have a lantern. I have forty-one sheep. I used to have forty-five.",
            "They won't come to a whistle in the dark. But they will follow a light. Anyone would.",
        ],
        needs: "",
        after: "Forty-five. Tobb fell asleep while checking.",
        pays: pays(70),
        steps: &[
            step(
                Herd {
                    n: 4,
                    round: By(Tobb),
                    wide: 170.0,
                    to: Tobb,
                },
                "Bring Tobb his four lost sheep",
                "Go near and they will follow your lantern. Run and they fall behind.",
                &[],
            ),
            step(
                Talk(Tobb),
                "Tell Tobb",
                "In Oast Hollow. He is counting. Try not to interrupt.",
                &["Forty-three, forty-four, forty-five. Say it again with me. Forty-five.", "Here, take this. And if you ever can't sleep, I know a method."],
            ),
        ],
    },
    Quest {
        id: "side.letters",
        main: false,
        land: 0,
        name: "Letters on the wind",
        giver: Hen,
        asks: &[
            "You didn't see this. But if you had, you'd have seen a post bag come open on the hill in a stiff breeze.",
            "Six letters. If anyone asks, they are taking the scenic route.",
        ],
        needs: "",
        after: "All six delivered. One was from Hen, to Hen, saying well done.",
        pays: pays(80),
        steps: &[
            step(
                find(Thing::Letter, 6, Beacon(5), 150.0),
                "Find Hen's six letters",
                "They blew about the meadow.",
                &["That's six. Now, one of them is urgent. It says so, look, in very calm handwriting."],
            ),
            step(
                Carry {
                    what: Thing::Letter,
                    to: Sight(2, 0),
                    within: 140.0,
                },
                "Take the urgent letter to the great barn",
                "Whoever lives there has waited long enough.",
                &[],
            ),
            step(
                Talk(Hen),
                "Tell Hen it is done",
                "Hen keeps the post in Candlewick.",
                &["The scenic route. They loved it. You have the makings of a postie.", "I have regular work, too, if you want it. Paid, even."],
            ),
        ],
    },
    Quest {
        id: "side.easel",
        main: false,
        land: 1,
        name: "The tenth painting",
        giver: Ida,
        asks: &[
            "You go about. I sit. Between us we make one good painter.",
            "Go and look at three things for me, properly, and tell me what colour they are in lantern light. Nobody ever says.",
        ],
        needs: "",
        after: "It hangs in the castle, where Ansel is not allowed to see it.",
        pays: pays(75),
        steps: &[
            step(
                Do(Sight(2, 0), "Look at the willow, properly"),
                "Look at a weeping willow",
                "Go in under it.",
                &["Green, but whispering? Yes. Yes, I can mix that."],
            ),
            step(
                Do(Sight(1, 0), "Look at the castle isle, properly"),
                "Look at the castle isle",
                "Row out to it. It is shy from the shore.",
                &["Honey, with the dark for a frame, and the lake to say it twice. Good. One more."],
            ),
            step(
                Do(Sight(0, 0), "Look at the boathouse, properly"),
                "Look at the boathouse",
                "Half in the lake, half on the land.",
                &["Red twice, once upside down. Oh, that's the picture."],
            ),
            step(
                Talk(Ida),
                "Go back to Ida",
                "In Upper Linden. She has started without you.",
                &["Don't look yet. There. That small gold dab, in the middle of all that blue?", "That's you. I ran out of gold, so stand up straight."],
            ),
        ],
    },
    Quest {
        id: "side.crates",
        main: false,
        land: 1,
        name: "What the lake took",
        giver: Joss,
        asks: &[
            "I had the winter post for the whole far shore in one boat. One tired boat.",
            "Five crates, bobbing about like ducks. I would go myself, but the boat and I are not speaking.",
        ],
        needs: "",
        after: "Delivered by spring. The biscuits had become soup, and were eaten anyway.",
        pays: pays(80),
        steps: &[
            step(
                find(Thing::Crate, 5, Beacon(2), 170.0),
                "Haul in five floating crates",
                "Out on the open water. A boat will carry you.",
                &["I can see you from here. You are lower in the water than you were."],
            ),
            step(
                Talk(Joss),
                "Bring the crates to Joss",
                "In Reedhaven, where the road meets the lake.",
                &["Five. And this one is still ticking. It is a clock. It says so. I hope it's a clock."],
            ),
        ],
    },
    Quest {
        id: "side.home",
        main: false,
        land: 2,
        name: "Somebody tall",
        giver: Lio,
        asks: &[
            "I left my whistle up at the big stone. It's not far.",
            "I'm not scared of the dark. I just think it would be better with somebody tall.",
        ],
        needs: "",
        after: "Three blows, every night, for a year. And then one night, one blow back.",
        pays: pays(80),
        steps: &[
            step(
                Walk {
                    who: Lio,
                    from: None,
                    to: Near(4, Lio),
                    says: &[
                        "I can go faster than this. I'm being polite.",
                        "Is it true you sleep standing up? Greta says you do.",
                        "What's that? It's a cow. I knew it was a cow.",
                        "The old lamplighter let me hold her lantern. She says that's most of the job, holding.",
                    ],
                },
                "Walk with Lio to the big stone",
                "He keeps up if you walk. Don't leave him behind.",
                &["This is it. You look round the back. I'll stand here and guard."],
            ),
            step(
                Do(Near(4, Lio), "Feel about behind the stone"),
                "Look for Lio's whistle",
                "Behind the big stone, somewhere. He says it is a loud one.",
                &["That's it. And that's my sock. I've been looking for that sock since the spring. The stone moves, you know. That's how you lose things."],
            ),
            step(
                Walk {
                    who: Lio,
                    from: Some(Near(4, Lio)),
                    to: Stand(1, 0),
                    says: &[
                        "My dad went over the ridge the day before it went dark. He's a good walker. He'll have stopped somewhere.",
                        "I blow it every night. Three times. So he knows which way it is.",
                        "She said you can be scared and still go. I said I wasn't asking.",
                        "You can do the last blow, if you want. Just the one.",
                    ],
                },
                "Walk Lio home",
                "Back to Cloudfold, with the whistle.",
                &["Here's good. You can hear it all the way up from here."],
            ),
            step(
                Do(Stand(1, 0), "Blow the whistle, three times"),
                "Blow the whistle",
                "Towards the ridge, he says. As loud as you like.",
                &[
                    "Shh. Listen.",
                    "Did you hear that? That was one. Somebody blew one. Over the ridge. That's his. That's his, he does it with his fingers.",
                ],
            ),
        ],
    },
    Quest {
        id: "side.wings",
        main: false,
        land: 2,
        name: "Paper wings",
        giver: Lio,
        asks: &[
            "I made six gliders out of my homework and they went really, really well.",
            "They're stuck up in the air. It's true. It's the warm wind, it holds them. You've got wings. Could you?",
        ],
        needs: "",
        after: "The homework came back with a note: \u{201c}Excellent. Slightly singed.\u{201d}",
        pays: pays(80),
        steps: &[
            step(
                Find {
                    what: Thing::Glider,
                    n: 6,
                    round: Beacon(1),
                    wide: 150.0,
                    up: 11.0,
                    within: None,
                },
                "Catch Lio's six paper gliders",
                "They hang on the wind about the hilltop. Take off from there.",
                &["You got them all? I was counting. I ran out of fingers on one hand."],
            ),
            step(
                Talk(Lio),
                "Take them back to Lio",
                "In Cloudfold, trying to stand still.",
                &["This one's the best one. You can keep a corner of it.", "When I'm ten I'm going to be a lamplighter. Is that all right? I'll do weekends."],
            ),
        ],
    },
    Quest {
        id: "side.descent",
        main: false,
        land: 2,
        name: "Signed for",
        giver: Greta,
        asks: &[
            "There is a parcel for the watchman down at the far beacon. It says \u{201c}this way up\u{201d}. It says nothing about how fast.",
            "The record is mine, from when I had knees. Two minutes and a half. Take a horse.",
        ],
        needs: "",
        after: "A new record. Greta has asked for it to be written in pencil.",
        pays: pays(80),
        steps: &[
            step(
                Carry {
                    what: Thing::Parcel,
                    to: Beacon(4),
                    within: 150.0,
                },
                "Race the parcel down the road",
                "To the beacon at the far end, inside two and a half minutes.",
                &[],
            ),
            step(
                Talk(Greta),
                "Tell Greta your time",
                "In Bellhorn. She will pretend not to be waiting.",
                &["Hm. Hm. Well. The road was drier than in my day.", "Take the money before I think of something else."],
            ),
        ],
    },
    Quest {
        id: "side.blue",
        main: false,
        land: 3,
        name: "The right blue",
        giver: Paolo,
        asks: &[
            "My aunt's villa was blue. I painted it from memory in the dark and now it is a sort of soup.",
            "The true blue is ground from shells. Seven of them, still shining. My aunt comes home tomorrow. You have not met my aunt.",
        ],
        needs: "",
        after: "The aunt said it was \u{201c}nearly\u{201d}. Paolo wept with joy.",
        pays: pays(80),
        steps: &[
            step(
                find(Thing::Shell, 7, Road(330.0, 0.0), 170.0),
                "Find seven blue shells",
                "Strewn about the shore road, and shining.",
                &["Yes. That is it. That is the colour of being told off."],
            ),
            step(
                Do(Sight(2, 0), "Paint the aunt's front door"),
                "Paint the villa's door",
                "The nearest painted villa. Quickly, and inside the lines.",
                &["From here it looks perfect. From here is where she will stand. I shall see to it."],
            ),
            step(
                Talk(Paolo),
                "Go back to Paolo",
                "Pacing the street in Olivara.",
                &["You have saved a nephew. Here, everything in this pocket.", "And this pocket."],
            ),
        ],
    },
    Quest {
        id: "side.bottle",
        main: false,
        land: 3,
        name: "Post by sea",
        giver: Dina,
        asks: &[
            "Seven bottles came in on the tide, all with letters in, and every one says \u{201c}urgent\u{201d}. The dates are from last year.",
            "The tide has had them again since. Would you row out? I have the stamps ready.",
        ],
        needs: "",
        after: "Answered, all seven. Two are getting married.",
        pays: pays(75),
        steps: &[
            step(
                find(Thing::Letter, 7, Beacon(2), 200.0),
                "Gather seven bottled letters",
                "Out on the water, round its beacon.",
                &["Seven. Bring them in and mind the wet end. It is all wet end."],
            ),
            step(
                Talk(Dina),
                "Bring them to Dina",
                "In Porto Lume, by the water.",
                &["\u{201c}Dear whoever finds this.\u{201d} Well. That's you, then.", "It says thank you, mostly. People do, when you give them a bottle and enough time."],
            ),
        ],
    },
    Quest {
        id: "side.petals",
        main: false,
        land: 4,
        name: "Ten days a year",
        giver: Kenji,
        asks: &[
            "I have swept this path for sixty years, and never once caught a petal before it landed.",
            "I am too slow now. You are not. Eight would be plenty. One would be plenty, but bring eight.",
        ],
        needs: "",
        after: "They are pressed in a book about sweeping.",
        pays: pays(70),
        steps: &[
            step(
                Find {
                    what: Thing::Petal,
                    n: 8,
                    round: By(Kenji),
                    wide: 120.0,
                    up: 2.6,
                    within: None,
                },
                "Catch eight petals in the air",
                "They hang just out of reach. Jump.",
                &["I saw. You looked very foolish, and then you had it. That is the way of it."],
            ),
            step(
                Talk(Kenji),
                "Give Kenji the petals",
                "In Kazemichi, leaning on his broom.",
                &["So light. All those years I thought of them as heavy.", "Thank you. I shall miss one spot tomorrow, in your honour."],
            ),
        ],
    },
    Quest {
        id: "side.unsent",
        main: false,
        land: 4,
        name: "The unfolded letter",
        giver: Sumi,
        asks: &[
            "This one has no address. Only: \u{201c}to the house where the roof is warm.\u{201d} I have had it for a year.",
            "I think that means one of the thatched ones in Tanida. It is fresh ink, somehow. Would you go while it lasts?",
        ],
        needs: "",
        after: "It was for the cat.",
        pays: pays(70),
        steps: &[
            step(
                Carry {
                    what: Thing::Letter,
                    to: Door(2, 1),
                    within: 210.0,
                },
                "Take the letter to Tanida",
                "To the house with the warm roof, while the ink is fresh.",
                &[],
            ),
            step(
                Talk(Sumi),
                "Tell Sumi who it was for",
                "In Hanamura. She has been wondering for a year.",
                &["The cat? Of course. The roof is warm.", "I will write that down under \u{201c}delivered\u{201d}. And under \u{201c}favourite\u{201d}."],
            ),
        ],
    },
    Quest {
        id: "side.loaf",
        main: false,
        land: 0,
        name: "The smell of bread",
        giver: Marta,
        asks: &[
            "The mill turns, the oven is hot, and I have nothing to light it with that is not a chair.",
            "Straw does it. Five good handfuls. It lies about in the fields for anyone who bends down.",
        ],
        needs: "main.vale",
        after: "The loaves came out unsurprised. Three houses down, somebody opened a window.",
        pays: Reward {
            glims: 70,
            renown: 20,
            items: &[("loaf", 1)],
        },
        steps: &[step(
            Bring("straw", 5, Marta),
            "Bring Marta five handfuls of golden straw",
            "It lies about in the fields of the Vale. Marta is by the well in Candlewick.",
            &[
                "That is the stuff. Stand back, she catches quickly.",
                "Here, the first one is yours. It is a rule. I have just made it.",
            ],
        )],
    },
    Quest {
        id: "side.seams",
        main: false,
        land: 1,
        name: "A boat with an opinion",
        giver: Ansel,
        asks: &[
            "This one lets the lake in. She says it is hospitality. I say it is a seam.",
            "Reeds, twisted tight, and a coat of pitch. I have the pitch. Six reeds, if you pass any, and you will.",
        ],
        needs: "main.lake",
        after: "She floats. She has not mentioned it, but she floats.",
        pays: pays(75),
        steps: &[
            step(
                Bring("reed", 6, Ansel),
                "Bring Ansel six reeds",
                "They grow at the edge of the lake. Ansel is in Reedhaven.",
                &[
                    "Good and green. Now, she will not have it done here in front of everybody.",
                    "Take them to the boathouse, would you, and press them in along the keel. Speak kindly.",
                ],
            ),
            step(
                Do(Sight(0, 0), "Press the reeds into the seams"),
                "Mend the boat at the boathouse",
                "Along the keel, and firmly.",
                &["I heard that from here. That was a contented creak."],
            ),
            step(
                Talk(Ansel),
                "Tell Ansel she floats",
                "He is in Reedhaven, not asking.",
                &["Did she say anything about me? No. No, she wouldn't.", "Take this. It is what I put by for a new boat. I shan't be needing one, and don't tell her I ever thought it."],
            ),
        ],
    },
    Quest {
        id: "side.agatha",
        main: false,
        land: 2,
        name: "What Agatha is owed",
        giver: Brannoch,
        asks: &[
            "Three bells into the lantern's cap, and the herd has forgiven me. The fourth was Agatha's.",
            "I have cast her a new one. She will not take it from me. She turns her back. Would you?",
        ],
        needs: "main.pass",
        after: "She wears it on the left, so that Brannoch has to walk round to see it.",
        pays: pays(75),
        steps: &[
            step(
                Do(Sight(1, 0), "Hang the bell on Agatha"),
                "Take the new bell to Agatha",
                "She is with the cows, and is the one not looking at you.",
                &["That's it. That's her note. A little flat. She always was."],
            ),
            step(
                Talk(Brannoch),
                "Tell Brannoch how it went",
                "In Bellhorn, holding his hat.",
                &["Did she look at you? Straight at you? Well.", "Thirty years I have been making bells and that is the only customer I am afraid of."],
            ),
        ],
    },
    Quest {
        id: "side.lamp",
        main: false,
        land: 3,
        name: "A light in the window",
        giver: Nerys,
        asks: &[
            "The great lens has gone travelling, and I do not grudge it. But the lighthouse has a hole in its face.",
            "Sea glass would do for a small light. Five pieces, the sea has already ground them. It will not reach the ships. It will reach me.",
        ],
        needs: "main.coast",
        after: "Two boats have asked what the small green light is for. \u{201c}Company,\u{201d} said Captain Oake.",
        pays: pays(75),
        steps: &[
            step(
                Bring("seaglass", 5, Nerys),
                "Bring Captain Oake five pieces of sea glass",
                "Along the shore, where the waves put them down. She is in Porto Lume.",
                &["Green, green, white, green, and one that used to be a bottle of something good. Set them in the lamp room for me. My knees and those stairs have agreed to part."],
            ),
            step(
                Do(Sight(0, 0), "Set the sea glass in the lamp room"),
                "Set the glass in the lighthouse",
                "The door is on the latch. It always is, for whoever needs it.",
                &["There it is. I can see it from my chair. That is all I wanted it for."],
            ),
            step(
                Talk(Nerys),
                "Go back to the captain",
                "In Porto Lume, facing the lighthouse.",
                &["Forty years I kept a light for other people. It turns out you can have one just to look at."],
            ),
        ],
    },
    Quest {
        id: "side.bows",
        main: false,
        land: 4,
        name: "Three bows",
        giver: Hana,
        asks: &[
            "When a thing has been put right, one goes and says so. It is only polite, and it is only three places.",
            "The great gate, a stone lantern, and the oldest cherry you can find. You need not say anything. Bow, and mean it.",
        ],
        needs: "main.sakura",
        after: "The lantern was seen to flicker back. It is a very well brought up lantern.",
        pays: pays(70),
        steps: &[
            step(
                Do(Sight(1, 0), "Bow to the great gate"),
                "Bow to the great gate",
                "It stands in the lake.",
                &["Good. A little lower next time. It is older than you."],
            ),
            step(
                Do(Sight(3, 0), "Bow to the stone lantern"),
                "Bow to a stone lantern",
                "A great deal smaller than the gate, and just as proud.",
                &["It has stood there four hundred years, and you are the first this week."],
            ),
            step(
                Do(Sight(4, 0), "Bow to the cherry tree"),
                "Bow to a cherry tree",
                "Whichever you like best. They do not compare.",
                &["And it bowed back? No. That was the wind. We say that it was the wind."],
            ),
            step(
                Talk(Hana),
                "Go back to Hana",
                "In Hanamura, folding something.",
                &["This is for you. It is a crane, or it will be, if you are patient with it.", "Now you may go anywhere. You have said goodbye properly."],
            ),
        ],
    },
    Quest {
        id: "side.clocks",
        main: false,
        land: 5,
        name: "A quarter past",
        giver: Tock,
        asks: &[
            "I had the church clock down to oil it when the sun went. I carried it out into the snow to see better. You see the flaw in that.",
            "Eight cogs. Without them it is now, and now, and now. I would so like a later.",
        ],
        needs: "",
        after: "It became later. Tock was asleep for it.",
        pays: pays(75),
        steps: &[
            step(
                find(Thing::Cog, 8, Beacon(5), 150.0),
                "Find eight cogs in the snow",
                "They fell about where the wisps wander.",
                &["Tick, it went. I heard it from here. Now it only needs the other half."],
            ),
            step(
                Talk(Tock),
                "Take the cogs to Tock",
                "In Hearthby, by a clock with no hands.",
                &["In, in, in. And there. Tock.", "That's me. I had forgotten what it was short for."],
            ),
        ],
    },
    Quest {
        id: "side.reindeer",
        main: false,
        land: 5,
        name: "Not lost, only elsewhere",
        giver: Aslak,
        asks: &[
            "I have not lost three reindeer. I know them well. I only do not know where they are.",
            "They will come to a warm light. Walk, do not run. They think running is showing off.",
        ],
        needs: "",
        after: "They were not lost. They have asked that this be written down.",
        pays: pays(75),
        steps: &[
            step(
                Herd {
                    n: 3,
                    round: By(Aslak),
                    wide: 170.0,
                    to: Aslak,
                },
                "Bring Aslak his three reindeer",
                "Go near and they will follow your lantern. Hurry and they fall behind.",
                &[],
            ),
            step(
                Talk(Aslak),
                "Speak to Aslak",
                "In Stavholm, not looking worried.",
                &["There you are. I was talking to the reindeer. But also there you are.", "The small one likes you. That is unusual. She does not like me, and I am her favourite."],
            ),
        ],
    },
    Quest {
        id: "side.round",
        main: false,
        land: 5,
        name: "The whole of the job",
        giver: Wren,
        asks: &[
            "You have lit everything there is to light. So this is not that sort of errand.",
            "Go round and see them all. The five who kept my pieces. Not to fetch anything. Only to look in.",
            "That is the whole of the job. The lighting is just how you get invited.",
        ],
        needs: "main.north",
        after: "The kettle was on in all five lands. It generally is.",
        pays: Reward {
            glims: 120,
            renown: 40,
            items: &[("wrenshat", 1)],
        },
        steps: &[
            step(
                Talk(Marta),
                "Look in on Marta",
                "In Candlewick, in the Vale.",
                &["You came all this way for nothing? Sit down. That is the best thing anyone has come for."],
            ),
            step(
                Talk(Ansel),
                "Look in on Ansel",
                "In Reedhaven, on Stillwater.",
                &["Who looks after the lamplighter? I did think about it. I have built you a bench. It is by the water. It does not leak."],
            ),
            step(
                Talk(Brannoch),
                "Look in on Brannoch",
                "In Bellhorn, on the High Pass.",
                &["Orsolya was right about the dark. It was only a room. We have been going in and out of it all week. Agatha has moved in."],
            ),
            step(
                Talk(Nerys),
                "Look in on Captain Oake",
                "In Porto Lume, on the Saltmarsh Coast.",
                &["She went alone because nobody offered. So I have written to her. I have offered. I shall need somebody to mind the light in March."],
            ),
            step(
                Talk(Hana),
                "Look in on Hana",
                "In Hanamura, at Sakura Lake.",
                &["The child can walk now. She walked straight to the lantern by the door and blew on it, to keep it warm. We have a small lamplighter, I think."],
            ),
            step(
                Talk(Wren),
                "Tell Orsolya they are well",
                "By the First Lamp, in Midwinter. She will have the kettle on.",
                &[
                    "All of them? And Brannoch's cow? Good.",
                    "Then here. I said the road was yours. This goes with the road, and it keeps the rain off better than wisdom does.",
                    "Come and see us.",
                ],
            ),
        ],
    },
];

/// Whose voice it is that speaks of a step once it is done.
pub fn voice(quest: usize, step: usize) -> Who {
    match QUESTS[quest].id {
        // (The chalk is hers too.)
        "main.north" if !matches!(step, 0 | 3 | 4) => Wren,
        _ => QUESTS[quest].giver,
    }
}

/// The villages, nearest to where you arrive first.
pub const VILLAGES: [[&str; 3]; 6] = [
    ["Candlewick", "Oast Hollow", "Larkover"],
    ["Reedhaven", "Upper Linden", "Willowmere"],
    ["Bellhorn", "Cloudfold", "Larchen"],
    ["Porto Lume", "Olivara", "Salt Steps"],
    ["Hanamura", "Kazemichi", "Tanida"],
    ["Hearthby", "Stavholm", "Rimefall"],
];

/// The land a step of a quest is done in: where whoever it is about lives.
pub fn land_of(quest: usize, step: usize) -> usize {
    let q = &QUESTS[quest];
    match q.steps.get(step).map(|s| s.task) {
        Some(Talk(who) | Bring(_, _, who)) => person(who).land,
        _ => q.land,
    }
}

/// Which quest carries the story in a land.
pub fn chapter(land: usize) -> usize {
    QUESTS
        .iter()
        .position(|q| q.main && q.land == land)
        .expect("a chapter in every land")
}

pub fn quest(id: &str) -> Option<usize> {
    QUESTS.iter().position(|q| q.id == id)
}

/// What the page needs to write the log with, as JSON.
pub fn told() -> serde_json::Value {
    let quests: Vec<_> = QUESTS
        .iter()
        .map(|q| {
            let steps: Vec<_> = q.steps.iter().map(|s| s.goal).collect();
            serde_json::json!({
                "id": q.id, "main": q.main, "land": q.land, "name": q.name,
                "from": person(q.giver).name, "steps": steps, "after": q.after,
            })
        })
        .collect();
    serde_json::json!({ "quests": quests, "pieces": PIECES })
}
