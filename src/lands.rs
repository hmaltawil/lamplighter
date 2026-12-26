//! The six lands: which of the app's routes each is built on, where you
//! arrive, and what there is to find.

use crate::gfx::roam::{terrain as t, wonders as w};
use crate::route::{builtin, Route};

/// Something to find: a kind of thing in the land, or one of its great
/// things.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Thing(usize),
    Great(usize),
}
use Kind::{Great, Thing};

pub struct Note {
    pub kinds: &'static [Kind],
    pub name: &'static str,
    pub says: &'static str,
}

pub struct Land {
    pub name: &'static str,
    pub route: &'static str,
    /// Metres along the route where you arrive.
    pub from: f64,
    /// What its roads and lanes are made of, for whoever hears steps on it.
    pub surface: &'static str,
    pub notes: [Note; 5],
}

const fn note(kinds: &'static [Kind], name: &'static str, says: &'static str) -> Note {
    Note { kinds, name, says }
}

pub const LANDS: [Land; 6] = [
    Land {
        name: "The Vale",
        route: "valley-loop",
        from: 700.0,
        surface: "earth",
        notes: [
            note(&[Thing(t::WINDMILL)], "Windmill", "Its sails turn whether or not there is corn. The miller says they are practising."),
            note(&[Thing(t::OAST_HOUSE)], "Oast house", "Hops were dried under the pointed roof. The cowl on top still turns its back to the wind."),
            note(&[Thing(t::GREAT_BARN)], "Great barn", "Older than the road. Swallows hold the lease."),
            note(&[Thing(t::SHEEP), Thing(t::COW)], "The grazers", "They watched the lights go out, and carried on chewing."),
            note(&[Thing(t::OAK)], "Old oak", "Four people holding hands can just reach round it. Nobody has counted its owls."),
        ],
    },
    Land {
        name: "Stillwater",
        route: "lakeside~reversed",
        from: 0.0,
        surface: "stone",
        notes: [
            note(&[Great(w::BOATHOUSE)], "Boathouse", "Half in the lake, half on the land, and unable to choose."),
            note(&[Great(w::CASTLE_ISLE)], "Castle on the isle", "It has never been taken. It has never been attacked, either."),
            note(&[Thing(t::WILLOW)], "Weeping willow", "Go in under it. It is another room in there."),
            note(&[Thing(t::LAKE_HOUSE), Thing(t::LAKE_TOWNHOUSE)], "Timbered house", "The beams lean on each other, as neighbours should."),
            note(&[Great(w::TIMBER_GATE)], "Timber gate", "Lakeside carpenters built one for every mile, to have somewhere to shelter from the rain."),
        ],
    },
    Land {
        name: "The High Pass",
        route: "col-loop",
        from: 1500.0,
        surface: "earth",
        notes: [
            note(&[Thing(t::HAY_HUT)], "Hay hut", "Summer, stored in a wooden box for the cows' winter."),
            note(&[Thing(t::COW_GRAZING), Thing(t::COW_WATCHING)], "Bell cows", "Each bell has its own note, so the herder can tell who is late."),
            note(&[Thing(t::CHALET), Thing(t::LOG_HOUSE)], "Chalet", "Stones on the roof keep the roof on the chalet."),
            note(&[Thing(t::LARCH)], "Larch", "The one needle tree that turns gold and lets go, like the others have always wanted to."),
            note(&[Thing(t::ROCK)], "Wandering boulder", "A glacier carried it here and forgot to come back for it."),
        ],
    },
    Land {
        name: "Saltmarsh Coast",
        route: "island-coast",
        from: 5000.0,
        surface: "stone",
        notes: [
            note(&[Great(w::LIGHTHOUSE)], "Lighthouse", "A colleague. It works nights too."),
            note(&[Great(w::SEA_ARCH), Great(w::STACK), Great(w::STACK + 1), Great(w::STACK + 2)], "Rock in the sea", "The sea is still carving. It will not say what."),
            note(&[Thing(t::VILLA_TALL), Thing(t::VILLA_WIDE), Thing(t::VILLA_SMALL)], "Painted villa", "Painted a new colour each spring, so sailors can find their way home and argue about which it is."),
            note(&[Thing(t::UMBRELLA)], "Umbrella pine", "All its shade is kept at the top, for when the sun is highest."),
            note(&[Thing(t::OLIVE)], "Olive tree", "It was here before the village and expects to be here after."),
        ],
    },
    Land {
        name: "Sakura Lake",
        route: "sakura-lake",
        from: 0.0,
        surface: "sand",
        notes: [
            note(&[Thing(t::PAGODA)], "Pagoda", "Five roofs, one for each element. The lowest one is for the rain."),
            note(&[Thing(t::TORII), Great(w::LANE_GATE), Great(w::GREAT_TORII), Great(w::ROAD_GATE)], "Vermilion gate", "On the far side of it, the same path. But you came through a gate."),
            note(&[Thing(t::MINKA)], "Thatched farmhouse", "The roof is a metre thick and warm to sleep under. The cat knows."),
            note(&[Thing(t::TORO)], "Stone lantern", "A small cousin of the beacons. It has been waiting for a light."),
            note(&[Thing(t::SAKURA)], "Cherry in blossom", "Ten days a year, and here all of them at once."),
        ],
    },
    Land {
        name: "The Otherworld",
        route: "halo-reach",
        from: 500.0,
        surface: "stone",
        notes: [
            note(&[Thing(t::BELL)], "Bell tree", "It rings when nobody touches it, and stops when somebody does."),
            note(&[Thing(t::CRYSTAL), Great(w::SHARDS), Great(w::LAND_SHARDS)], "Singing crystal", "Put an ear to it. It hums the hour, though not one of ours."),
            note(&[Thing(t::MONOLITH)], "Monolith", "Smooth on every side. The moss does not seem to like it."),
            note(&[Great(w::ARCH), Great(w::ARCH + 1), Great(w::ARCH + 2)], "Stone arch", "Grown, not built. It is still growing, very politely."),
            note(&[Thing(t::CURL), Thing(t::CLOCK), Thing(t::PLATE)], "Unlikely tree", "Somebody described a tree to this place, once, and it did its best."),
        ],
    },
];

pub fn route(land: usize) -> Route {
    let id = LANDS[land].route;
    let (base, turned) = match id.split_once('~') {
        Some((b, _)) => (b, true),
        None => (id, false),
    };
    let r = builtin().into_iter().find(|r| r.id == base);
    let r = r.expect("one of the app's own routes");
    if turned {
        r.reversed()
    } else {
        r
    }
}
