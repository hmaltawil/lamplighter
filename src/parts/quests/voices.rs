//! What gives the story its people: Orsolya's own words along the road,
//! questions with more than one answer, what is remembered of them, and who
//! comes to the First Lamp in the end. Only words are here; `mod.rs` plays
//! them.

use super::story::{Lines, Who, Who::*};
use std::collections::BTreeMap;

/// What the player answered: a question, and which of its answers.
pub type Said = BTreeMap<String, usize>;

/// Something in Orsolya's hand, found as a step is done.
pub struct Written {
    pub quest: &'static str,
    pub step: usize,
    /// Where it is, as it is shown over the words.
    pub place: &'static str,
    pub text: &'static str,
}

/// What came by post, a year late: how it all begins.
pub const LETTER: &str = "My dear apprentice,

The First Lamp has gone out, and every beacon with it. I am going north to see what is the matter. I did not wake you, because you would have come.

Your lantern is on the hook behind the door. It took its flame from the First Lamp on the day you came to me, and it has never once gone out. It may be the last that has not.

I shall be a week. If I am longer than a week, you will know what to do. Start with the nearest one.

O. Wren";
/// And what is on the back.
pub const POSTMARK: &str = "Posted a year ago. On the envelope, in another hand: \u{201c}Sorry. Very dark. Lost the road, then the horse, then the road again. H. Pockett, Post of the Vale.\u{201d}";

pub const WRITTEN: &[Written] = &[
    Written {
        quest: "main.vale",
        step: 4,
        place: "On the mill door, in chalk",
        text: "Oiled the hinges. Could not find the cogs. Somebody will come along who is better at mills than I am. Somebody generally does.",
    },
    Written {
        quest: "main.lake",
        step: 3,
        place: "On the castle\u{2019}s kiln, in chalk",
        text: "Nine days. The boatwright asked if anyone was expecting me. I said yes, crowds of them. I do not know why I said that.",
    },
    Written {
        quest: "main.pass",
        step: 4,
        place: "On the trough, in chalk",
        text: "A small boy asked me if I was scared. I said no. He said he was not either. We sat close together for some time, being not scared.",
    },
    Written {
        quest: "main.coast",
        step: 2,
        place: "On the lighthouse rail, in chalk",
        text: "I told the apprentice a week. It has been five. I should have woken them. It is a poor sort of kindness that leaves someone out.",
    },
    Written {
        quest: "main.sakura",
        step: 3,
        place: "At the foot of the gate, in chalk",
        text: "I talk to my lantern now. It is a good listener. I told it about you, how you put your boots on the wrong feet when you are in a hurry to help.",
    },
    Written {
        quest: "main.north",
        step: 1,
        place: "Under the runes, in chalk",
        text: "The First Lamp was not blown out. I have looked at it from every side. It simply stopped.",
    },
    Written {
        quest: "main.north",
        step: 2,
        place: "On the turf house, low down, in chalk",
        text: "There is dust on its step. Nobody has been to see it in three hundred years. We all lit our own from it, and never once came to say so.",
    },
    Written {
        quest: "main.north",
        step: 3,
        place: "On the church door, in small letters",
        text: "One ember left. If I put it down it will go out. So I shall hold it. It is only until somebody comes.",
    },
];

pub fn written(quest: &str, step: usize) -> Option<&'static Written> {
    WRITTEN.iter().find(|w| w.quest == quest && w.step == step)
}

/// An answer that can be given, and what is said to it.
pub struct Reply {
    pub says: &'static str,
    pub back: Lines,
}

/// A question that ends a step: after its lines, or as its deed is done.
pub struct Question {
    /// Kept in saved games: never to be changed.
    pub id: &'static str,
    pub quest: &'static str,
    pub step: usize,
    pub who: Who,
    /// Said first where the step has no lines of its own to say.
    pub asks: Lines,
    pub answers: &'static [Reply],
}

pub const QUESTIONS: &[Question] = &[
    Question {
        id: "flour",
        quest: "main.vale",
        step: 6,
        who: Marta,
        asks: &["One thing more. First flour in a year, and enough for one good baking. I could give the Vale its bread tonight. Or I could send the sack up the road, ahead of you, to wherever it is darkest. You choose. I have been choosing by myself for a year and I am sick of it."],
        answers: &[
            Reply {
                says: "Bread for the Vale",
                back: &["Then the Vale eats tonight. I shall leave the window open, so it gets about.", "Go on up the road, now. I will put a crust by for you. It will be a very old crust. Hurry back."],
            },
            Reply {
                says: "Send it where it is darkest",
                back: &["To strangers. Yes. That is what she would have said, too, and she would have been just as annoying about it.", "I will put your name on the sack. Go on, now, or it will get there before you."],
            },
        ],
    },
    Question {
        id: "looksafter",
        quest: "main.lake",
        step: 5,
        who: Ansel,
        asks: &["You are one of her trade. What would you have said? Who does look after the lamplighter?"],
        answers: &[
            Reply {
                says: "Nobody. You learn to manage",
                back: &["Hm. She said that, too. She said it looking at the water, as you are.", "I did not care for it then, either."],
            },
            Reply {
                says: "Whoever opens the door",
                back: &["Whoever opens the door.", "Then I had better do something about those hinges. Off you go. I have a deal to think about, and a door."],
            },
            Reply {
                says: "I was hoping you knew",
                back: &["Ha. Then that makes three of us, and one of us is a boat.", "I will work on it. You work on the lid."],
            },
        ],
    },
    Question {
        id: "agatha",
        quest: "main.pass",
        step: 3,
        who: Brannoch,
        asks: &[
            "Now. Three bells are in the pot. The fourth is Agatha's, and she is thirty, and she has worn it since she was a calf.",
            "With hers the cap will ring true. Without it, there will be a gap in the note. I cannot do it. I have tried twice. You say.",
        ],
        answers: &[
            Reply {
                says: "Into the pot. The lantern needs it",
                back: &[
                    "Aye. Look away, Agatha.",
                    "It is poured, but it must cool in snow-melt, and the trough is up by the chalet. Carry it there while it still glows. Not on the glider, if you like your glider.",
                ],
            },
            Reply {
                says: "Give it back to her",
                back: &[
                    "You would leave a hole in the Great Lantern for a cow. I have waited all my life to meet somebody like you.",
                    "Three bells, then. It must cool in snow-melt, and the trough is up by the chalet. Carry it there while it still glows. Not on the glider, if you like your glider.",
                ],
            },
        ],
    },
    Question {
        id: "nerys",
        quest: "main.coast",
        step: 5,
        who: Nerys,
        asks: &["Well. I have thought long enough. I am offering. When the way is lit, shall I come north and stand with you? Or stay, and keep a light you can steer home by? I would do either. I should like to be asked."],
        answers: &[
            Reply {
                says: "Come north. Stand with us",
                back: &["Then I shall want my other boots.", "Do not wait for me. I will see your light, and walk towards it. It is what I have been telling ships for forty years."],
            },
            Reply {
                says: "Keep the light for me",
                back: &["Then it will be there. Every night, at the hour. Three long.", "If you are ever unsure of anything up there, look south. That will be me."],
            },
        ],
    },
    Question {
        id: "child",
        quest: "main.sakura",
        step: 5,
        who: Hana,
        asks: &["There is one more thing to ask. The child born that night has no name yet. We thought that whoever brought the light back should say. It is a great deal to ask. She is asleep, so you may take your time."],
        answers: &[
            Reply {
                says: "Wren, after the one who left the wick",
                back: &["Wren. A small brown bird, and a very loud one. Oh, that is exactly right.", "Go on north, and tell the first Wren there is a second."],
            },
            Reply {
                says: "Akari. It means a light",
                back: &["Akari. Yes. She has been one since the night she came.", "I will write it on the good paper. Go on north, now. She will want to hear how it ends."],
            },
            Reply {
                says: "Let her choose, when she is ready",
                back: &["Then for now she is \u{201c}the child\u{201d}, and she will have something to look forward to.", "That is a kind answer. It will also be a long argument. Go on north, now, before she wakes and has opinions."],
            },
        ],
    },
    Question {
        id: "hand",
        quest: "main.north",
        step: 7,
        who: Wren,
        asks: &["Wait. Wait a moment. I have thought about this for a year, and now I should like to do it properly. It wants a hand to light it. Whose?"],
        answers: &[
            Reply {
                says: "Yours. You kept the ember",
                back: &["Mine. All right. Hold my hat.", "There, old thing. There. Look. Somebody came."],
            },
            Reply {
                says: "Mine. You have done enough",
                back: &["Quite right. My hands have gone to sleep. Go on, then. Steady. You have your boots on the right feet, I see.", "There. Oh, there it goes."],
            },
            Reply {
                says: "Both of us",
                back: &["Both. Yes. Your flame and my ember. They were the same fire once, you know. Yours went the long way round.", "Ready? Together, then. There."],
            },
        ],
    },
];

/// Which question ends a step.
pub fn question(quest: &str, step: usize) -> Option<usize> {
    (QUESTIONS.iter()).position(|q| q.quest == quest && q.step == step)
}

/// Whether the player gave this answer.
fn said(s: &Said, what: (&str, usize)) -> bool {
    s.get(what.0) == Some(&what.1)
}

/// Lines put into a step because of what was answered: before line `at` of
/// those it has.
struct Echo {
    quest: &'static str,
    step: usize,
    at: usize,
    of: (&'static str, usize),
    lines: Lines,
}

const ECHOES: &[Echo] = &[
    Echo {
        quest: "main.north",
        step: 0,
        at: 0,
        of: ("flour", 0),
        lines: &["You will be the lamplighter. We have been smelling bread on the south wind for weeks, very faint. I took it for a good sign, or for hunger."],
    },
    Echo {
        quest: "main.north",
        step: 0,
        at: 0,
        of: ("flour", 1),
        lines: &["You are the name on the sack. Flour, from a mill none of us has ever seen, sent on by eleven different people, and not a cupful missing. We had bread. There was singing. I am told I started it."],
    },
    Echo {
        quest: "main.pass",
        step: 6,
        at: 1,
        of: ("agatha", 0),
        lines: &["It rings true. I told Agatha what it was for. She has not spoken to me since. She did not speak to me before, but this is different."],
    },
    Echo {
        quest: "main.pass",
        step: 6,
        at: 1,
        of: ("agatha", 1),
        lines: &["Tap it. Hear the gap? Just there, where the low note should be. That is a cow, that gap. I would not mend it if you paid me."],
    },
    // The last talk: what she has heard of you from the ones who came.
    Echo {
        quest: "main.north",
        step: 8,
        at: 4,
        of: ("flour", 0),
        lines: &["That is Marta Quill, with a hamper. A year late with those sandwiches. She says you chose bread for the whole Vale, and that she could have kissed you."],
    },
    Echo {
        quest: "main.north",
        step: 8,
        at: 4,
        of: ("flour", 1),
        lines: &["That is Marta Quill, with a hamper. A year late with those sandwiches. She says you sent her first flour to people you had never met. I did not teach you that. I wish I had."],
    },
    Echo {
        quest: "main.north",
        step: 8,
        at: 4,
        of: ("looksafter", 0),
        lines: &["Ansel says he asked you his question, and that you said nobody does. I said the same. Turn round, and say it again."],
    },
    Echo {
        quest: "main.north",
        step: 8,
        at: 4,
        of: ("looksafter", 1),
        lines: &["Ansel says he asked you his question, and you told him: whoever opens the door. He has walked here from Stillwater to tell me he has oiled the hinges."],
    },
    Echo {
        quest: "main.north",
        step: 8,
        at: 4,
        of: ("looksafter", 2),
        lines: &["Ansel says he asked you his question, and you had hoped that he knew. Well. Look about you. I think that is the answer, and I think it has brought soup."],
    },
    Echo {
        quest: "main.north",
        step: 8,
        at: 4,
        of: ("agatha", 1),
        lines: &["And there is a hole in my lantern's note the exact size of a cow. I heard it the moment you came up the hill. Leave it in."],
    },
    Echo {
        quest: "main.north",
        step: 8,
        at: 4,
        of: ("nerys", 0),
        lines: &["Captain Oake shook my hand and did not let go of it. She says that this time she offered."],
    },
    Echo {
        quest: "main.north",
        step: 8,
        at: 4,
        of: ("nerys", 1),
        lines: &["See, there, low down in the south? Three long. That is Oake's light. All this way. You asked her to keep it for you, and she is keeping it."],
    },
    Echo {
        quest: "main.north",
        step: 8,
        at: 4,
        of: ("child", 0),
        lines: &["Hana tells me there is a second Wren, and that she is louder than the first. I had to go and look at the sea for a minute."],
    },
    Echo {
        quest: "main.north",
        step: 8,
        at: 4,
        of: ("child", 1),
        lines: &["Hana tells me you named a child. Akari. There, that is a lamp I never lit, and it will outlast all of mine."],
    },
    Echo {
        quest: "main.north",
        step: 8,
        at: 4,
        of: ("child", 2),
        lines: &["Hana tells me you were asked to name a child, and told her to wait and ask the child. Good. Nobody asked me about Orsolya."],
    },
];

/// A step's lines, with what is remembered put into them.
pub fn lines(quest: &str, step: usize, own: Lines, answers: &Said) -> Vec<String> {
    let echoes = |at: usize| {
        ECHOES
            .iter()
            .filter(move |e| e.quest == quest && e.step == step && e.at == at)
            .filter(|e| said(answers, e.of))
            .flat_map(|e| e.lines)
    };
    let mut all = Vec::new();
    for at in 0..=own.len() {
        all.extend(echoes(at).map(|l| l.to_string()));
        all.extend(own.get(at).map(|l| l.to_string()));
    }
    all
}

/// Words of a quest that are otherwise once something was answered.
pub struct Turn {
    pub quest: &'static str,
    /// The step they are of, or how it is asked (`None`).
    pub step: Option<usize>,
    of: (&'static str, usize),
    pub goal: &'static str,
    pub hint: &'static str,
    /// What the prompt says, for a deed.
    pub deed: Option<&'static str>,
    pub lines: Lines,
}

const TURNS: &[Turn] = &[
    Turn {
        quest: "side.agatha",
        step: None,
        of: ("agatha", 1),
        goal: "",
        hint: "",
        deed: None,
        lines: &[
            "Agatha has her bell. You saw to that. Since then she has stood at the top of the meadow every evening, looking down the road.",
            "She has never looked down a road in her life. I think that it is you she wants. Go and see her, would you?",
        ],
    },
    Turn {
        quest: "side.agatha",
        step: Some(0),
        of: ("agatha", 1),
        goal: "Go and see Agatha",
        hint: "She is with the cows, and is the one looking straight at you.",
        deed: Some("Say hello to Agatha"),
        lines: &["Was that her? I heard it from here. She rang it on purpose. She has never once rung it on purpose."],
    },
    Turn {
        quest: "side.agatha",
        step: Some(1),
        of: ("agatha", 1),
        goal: "Tell Brannoch how it went",
        hint: "In Bellhorn, pretending to file something.",
        deed: None,
        lines: &["She licked your hat. Thirty years, and she has never licked my hat.", "I have made four hundred bells. That is the first time that anybody was thanked for one. Here. She would want you to have it. I am guessing."],
    },
    Turn {
        quest: "side.round",
        step: Some(1),
        of: ("looksafter", 1),
        goal: "Look in on Ansel",
        hint: "In Reedhaven, on Stillwater.",
        deed: None,
        lines: &["Whoever opens the door, you said. So I built one. There is no house yet. But it is a good door, and it is open. Come through it."],
    },
    Turn {
        quest: "side.round",
        step: Some(3),
        of: ("nerys", 0),
        goal: "Look in on Captain Oake",
        hint: "In Porto Lume, on the Saltmarsh Coast.",
        deed: None,
        lines: &["Orsolya writes to me now. Pages of it. I am to have her for the whole of March. She has asked if there are stairs."],
    },
    Turn {
        quest: "side.round",
        step: Some(3),
        of: ("nerys", 1),
        goal: "Look in on Captain Oake",
        hint: "In Porto Lume, on the Saltmarsh Coast.",
        deed: None,
        lines: &["You saw it, then. Three long. I did wonder, you know, on the colder nights, whether anyone was looking. Sit down. I shall do it once more, and you can see it from this side."],
    },
    Turn {
        quest: "side.round",
        step: Some(4),
        of: ("child", 0),
        goal: "Look in on Hana",
        hint: "In Hanamura, at Sakura Lake.",
        deed: None,
        lines: &["Little Wren can walk now. She walked straight to the lantern by the door and blew on it, to keep it warm. We should have expected that. We did choose the name."],
    },
    Turn {
        quest: "side.round",
        step: Some(4),
        of: ("child", 1),
        goal: "Look in on Hana",
        hint: "In Hanamura, at Sakura Lake.",
        deed: None,
        lines: &["Akari can walk now. She walked straight to the lantern by the door, pointed at it, and then at herself. She is quite sure that it is a portrait."],
    },
];

pub fn turn(quest: &str, step: Option<usize>, answers: &Said) -> Option<&'static Turn> {
    TURNS
        .iter()
        .find(|t| t.quest == quest && t.step == step && said(answers, t.of))
}

/// How a quest is put down in the log, where that hangs on an answer.
pub fn after(quest: &str, answers: &Said) -> Option<&'static str> {
    let k = |id| answers.get(id).copied();
    Some(match (quest, k("agatha"), k("hand")) {
        ("main.pass", Some(1), _) => "Cast from three cow bells and one long night. There is a gap in its note, and the gap is called Agatha.",
        ("side.agatha", Some(1), _) => "She walked you to the edge of the meadow. That is further than she walks for anyone.",
        ("main.north", _, Some(0)) => "She lit it, in the end, with everyone watching. It burns at the end of the road, and it is never short of company.",
        ("main.north", _, Some(1)) => "You lit it, and she held your hat. It burns at the end of the road, and it is never short of company.",
        ("main.north", _, Some(2)) => "Two small flames, lit from the same fire, put back together. It burns at the end of the road, and it is never short of company.",
        _ => return None,
    })
}

/// When something is said in passing.
enum When {
    Done(&'static str),
    Said(&'static str, usize),
}
use When::*;

/// What people say in passing once something has happened: before their
/// usual words.
const PASSING: &[(Who, When, &str)] = &[
    (Marta, Said("flour", 0), "They ate it warm, standing up, in the lane. Somebody wept. I think it was me."),
    (Marta, Said("flour", 1), "A card came back down the road, with eleven names on it, in eleven sorts of handwriting. All it says is \u{201c}bread\u{201d}."),
    (Marta, Done("main.north"), "I took her the sandwiches. She ate them all, a year old. That is not appetite, that is manners."),
    (Tobb, Done("side.sheep"), "The one with the torn ear asks after you. She does. You learn to tell."),
    (Tobb, Done("main.vale"), "I heard the mill go round and thought it was rain. I stood out in it with my arms up. Don't tell Marta."),
    (Hen, Done("side.letters"), "A letter for me! From me. I do go on."),
    (Hen, Done("main.vale"), "I am sorry about your letter. The year late one. I had it inside my coat the whole time, if that helps. It was the warmest thing I had."),
    (Ansel, Said("looksafter", 0), "Nobody, you said. I have been cross about it all day. I have made a list of people. It is a long list."),
    (Ansel, Said("looksafter", 1), "Hear that? Nothing. That is a door with good hinges."),
    (Ansel, Said("looksafter", 2), "I asked the boat your question. She thinks it is a trick."),
    (Ida, Done("side.easel"), "People keep asking who the gold dab is. I say, look harder."),
    (Ida, Done("main.lake"), "Now there is colour everywhere and I can't choose. I may paint a potato."),
    (Joss, Done("side.crates"), "I read the clock's label again. It says \u{201c}not a clock\u{201d}. I have moved my chair."),
    (Brannoch, Done("side.agatha"), "She stood next to me this morning. Not near. Next to."),
    (Brannoch, Said("agatha", 1), "Every time the wind takes that bell of hers, I think: there is the hole in the Great Lantern, going about eating grass."),
    (Lio, Done("side.home"), "Dad's back. He'd only stopped where he was. He says he heard it every night, and it's very annoying, and don't ever stop."),
    (Lio, Done("side.wings"), "I've made a new one. It's got two hundred corners. You can't have it yet."),
    (Lio, Done("main.pass"), "She did chalk on the trough about me. The old lamplighter. I wasn't even scared. I was just next to her."),
    (Lio, Done("main.north"), "I told everyone at school that I know you. Do I? I said I did."),
    (Greta, Done("side.descent"), "I walked the road again, with a watch. In my day it was longer."),
    (Nerys, Said("nerys", 0), "I have the other boots out. They have been out a week. I am quite calm."),
    (Nerys, Said("nerys", 1), "Three long, on the hour. I have not missed one. Did you look?"),
    (Paolo, Done("side.blue"), "My aunt has asked for the shutters next. She said \u{201c}please\u{201d}. I had to sit down."),
    (Dina, Done("side.bottle"), "I am invited to the wedding. As the bottle, I think."),
    (Hana, Said("child", 0), "Wren has a tooth. She has told everyone, at some length, at night."),
    (Hana, Said("child", 1), "Akari laughs at lamps. Only lamps. We have had to buy more."),
    (Hana, Said("child", 2), "The child has begun to consider names. Today it was \u{201c}Ga\u{201d}. We wrote it down, to be fair."),
    (Kenji, Done("side.petals"), "I missed a spot this morning. There. That one is yours."),
    (Sumi, Done("side.unsent"), "The cat has written back. It is mostly a paw."),
    (Sigrun, Done("main.north"), "I ring for noon now, too, and for tea. People have asked me to choose."),
    (Sigrun, Said("flour", 1), "I kept the sack. It has your name on it. It is hanging where you would hang a picture."),
    (Tock, Done("side.clocks"), "Twenty past! Did you see it go? Of course you didn't. They never do it while you look."),
    (Aslak, Done("side.reindeer"), "They went elsewhere again on Tuesday. They came back on their own. I said nothing. I was very moved."),
];

/// What someone says in passing: what is new with them, then the usual.
pub fn passing(who: Who, usual: Lines, answers: &Said, done: &[String]) -> Vec<&'static str> {
    let now = PASSING.iter().filter(|(w, when, _)| {
        *w == who
            && match when {
                Done(q) => done.iter().any(|d| d == q),
                Said(q, k) => said(answers, (q, *k)),
            }
    });
    now.map(|(_, _, line)| *line)
        .chain(usual.iter().copied())
        .collect()
}

/// Who comes to the First Lamp once it is lit, and what they say there: the
/// keepers, and whoever else was helped along the way.
pub struct Visit {
    pub who: Who,
    /// The quest that brings them.
    needs: &'static str,
    unless: Option<(&'static str, usize)>,
    pub says: &'static str,
}

const fn visit(who: Who, needs: &'static str, says: &'static str) -> Visit {
    Visit {
        who,
        needs,
        unless: None,
        says,
    }
}

const VISITS: &[Visit] = &[
    visit(Marta, "main.vale", "I followed your lights. All the way up. There was one wherever I started to wonder. Have a sandwich."),
    visit(Ansel, "main.lake", "I walked. The boat wanted to come. I said, it is a hill. We have agreed to discuss it."),
    visit(Brannoch, "main.pass", "Listen to it. My bell, not making a sound, and doing it beautifully."),
    Visit {
        who: Nerys,
        needs: "main.coast",
        unless: Some(("nerys", 1)),
        says: "Forty years a light, and I had never once walked up to one from the outside. So that is what it is like. No wonder they came.",
    },
    visit(Hana, "main.sakura", "I bowed to it. I think it was surprised. I think nobody has been polite to it for a very long time."),
    visit(Lio, "side.wings", "I wasn't scared the whole way. There were lamps the whole way. I counted."),
    visit(Tobb, "side.sheep", "Fourteen of us. No. Thirteen. That one's a stone."),
    visit(Ida, "side.easel", "Don't move, anyone. This is the one. This is the painting."),
    visit(Kenji, "side.petals", "There was dust on the step. It is all right now. I brought my broom."),
    visit(Paolo, "side.blue", "What colour is that? In the middle, there. No, don't tell me. Nobody tell me."),
    visit(Hen, "side.letters", "I brought the post. It is all for her. A year of it. I had to borrow a horse."),
    visit(Greta, "side.descent", "Two hours and six minutes, door to door. Not that anybody was timing it."),
];

pub fn visits(answers: &Said, done: &[String]) -> impl Iterator<Item = &'static Visit> {
    let come: Vec<_> = (VISITS.iter())
        .filter(|v| done.iter().any(|d| d == v.needs))
        .filter(|v| v.unless.is_none_or(|u| !said(answers, u)))
        .collect();
    come.into_iter()
}
