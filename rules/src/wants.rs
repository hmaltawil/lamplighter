//! What traders sell that is only for show: hats, dyes, flames, sails, and
//! horses and what they wear.
//! Bought once and kept; ids never change once players have them.

use std::collections::{BTreeMap, BTreeSet};

/// Where a thing is worn. One of each at a time, or none: their own.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Slot {
    Cape,
    Hat,
    Lamp,
    Flame,
    Sail,
    /// Which horse it is, and the cloth under its saddle.
    Coat,
    Cloth,
    /// Tunic, shirt, trousers, boots and the rest under the cape.
    Clothes,
}

impl Slot {
    pub const ALL: [Slot; 8] = [
        Slot::Cape,
        Slot::Clothes,
        Slot::Hat,
        Slot::Lamp,
        Slot::Flame,
        Slot::Sail,
        Slot::Coat,
        Slot::Cloth,
    ];

    /// As it is saved, and as the page knows it.
    pub fn id(self) -> &'static str {
        match self {
            Slot::Cape => "cape",
            Slot::Hat => "hat",
            Slot::Lamp => "lamp",
            Slot::Flame => "flame",
            Slot::Sail => "sail",
            Slot::Coat => "coat",
            Slot::Cloth => "cloth",
            Slot::Clothes => "clothes",
        }
    }
    /// What they have to begin with.
    pub fn own(self) -> &'static str {
        match self {
            Slot::Cape => "Saffron, as issued",
            Slot::Hat => "Your own straw hat",
            Slot::Lamp => "The brass one you were given",
            Slot::Flame => "Ember",
            Slot::Sail => "Saffron strips",
            Slot::Coat => "The bay you came with",
            Slot::Cloth => "Teal, with an amber edge",
            Slot::Clothes => "Lamplighter's teal",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Want {
    pub id: &'static str,
    pub slot: Slot,
    pub name: &'static str,
    pub says: &'static str,
    pub glims: u32,
    /// The land it is sold in, and which of its traders has it.
    pub land: usize,
    pub stall: usize,
    /// Its place in the list of looks for its slot (`wares.rs`).
    pub look: usize,
    /// Kept under the counter until this many of the land's traders'
    /// orders are filled.
    pub orders: u32,
}

const fn want(
    (id, slot, look): (&'static str, Slot, usize),
    name: &'static str,
    says: &'static str,
    glims: u32,
    (land, stall): (usize, usize),
) -> Want {
    Want {
        id,
        slot,
        name,
        says,
        glims,
        land,
        stall,
        look,
        orders: 0,
    }
}

/// A lantern of the land's own, for whoever has been of use there.
const fn kept(
    (id, look): (&'static str, usize),
    name: &'static str,
    says: &'static str,
    glims: u32,
    place: (usize, usize),
) -> Want {
    Want {
        orders: 3,
        ..want((id, Slot::Lamp, look), name, says, glims, place)
    }
}

pub const WANTS: &[Want] = &[
    // The Vale.
    want(
        ("cape-moss", Slot::Cape, 1),
        "Moss cape",
        "Dyed with what grew on the north side of the mill.",
        75,
        (0, 0),
    ),
    want(
        ("hat-miller", Slot::Hat, 1),
        "Miller's felt",
        "The feather was a gift. The owl has not been asked.",
        90,
        (0, 1),
    ),
    want(
        ("flame-honey", Slot::Flame, 1),
        "Honey wick",
        "Burns a little sweeter, and draws no more moths than usual.",
        60,
        (0, 1),
    ),
    want(
        ("sail-meadow", Slot::Sail, 2),
        "Meadow sail",
        "From below, sheep have been known to follow it.",
        110,
        (0, 2),
    ),
    want(
        ("cloth-harvest", Slot::Cloth, 1),
        "Harvest cloth",
        "Two loaves went into the price. It was a long afternoon.",
        60,
        (0, 0),
    ),
    want(
        ("coat-chestnut", Slot::Coat, 1),
        "A chestnut",
        "Answers to nothing, but comes to a whistle.",
        120,
        (0, 0),
    ),
    want(
        ("clothes-moss", Slot::Clothes, 2),
        "Moss and bark",
        "The owls have stopped noticing.",
        55,
        (0, 1),
    ),
    // Stillwater.
    want(
        ("cape-lake", Slot::Cape, 2),
        "Lake cape",
        "The colour the water is when nobody is looking at it.",
        140,
        (1, 0),
    ),
    want(
        ("flame-jade", Slot::Flame, 2),
        "Jade wick",
        "Copper in the wick. The boatmen take it for a harbour light.",
        110,
        (1, 1),
    ),
    want(
        ("sail-swallow", Slot::Sail, 1),
        "Swallow sail",
        "Cut from a drawing of the real thing, by someone who had seen it leave.",
        170,
        (1, 2),
    ),
    want(
        ("coat-dapple", Slot::Coat, 2),
        "A dapple grey",
        "It rained while she was drying, they say.",
        160,
        (1, 0),
    ),
    want(
        ("clothes-harbour", Slot::Clothes, 1),
        "Harbour blues",
        "Dyed with whatever the boatyard had left over.",
        65,
        (1, 1),
    ),
    // The High Pass.
    want(
        ("cape-snow", Slot::Cape, 3),
        "Snowfield cape",
        "Undyed. It took three washings to get it to say nothing at all.",
        190,
        (2, 0),
    ),
    want(
        ("hat-wool", Slot::Hat, 2),
        "Mountain wool cap",
        "The bobble is not load-bearing.",
        140,
        (2, 1),
    ),
    want(
        ("sail-dawn", Slot::Sail, 4),
        "First light sail",
        "Rose in the middle, gold at the tips, as it comes over the pass.",
        230,
        (2, 2),
    ),
    want(
        ("coat-black", Slot::Coat, 3),
        "A black",
        "Hard to find before the beacons are lit. Feel for the warm part.",
        200,
        (2, 0),
    ),
    want(
        ("cloth-edelweiss", Slot::Cloth, 2),
        "Edelweiss cloth",
        "Felted twice. The horse stood still for it, which is praise.",
        100,
        (2, 1),
    ),
    want(
        ("clothes-ash", Slot::Clothes, 3),
        "Ash and ember",
        "Grey until the wind gets under it.",
        75,
        (2, 1),
    ),
    // Saltmarsh Coast.
    want(
        ("cape-harbour", Slot::Cape, 4),
        "Harbour cape",
        "Navy, with a red lining for the inside of bad weather.",
        250,
        (3, 0),
    ),
    want(
        ("hat-oilskin", Slot::Hat, 3),
        "Oilskin hat",
        "Long at the back, so the sea goes down somebody else's neck.",
        180,
        (3, 1),
    ),
    want(
        ("flame-rose", Slot::Flame, 4),
        "Rose wick",
        "Seaweed ash does it. Best not to stand downwind the first time.",
        190,
        (3, 2),
    ),
    want(
        ("coat-palomino", Slot::Coat, 4),
        "A palomino",
        "Bred on the dunes. Still thinks that everywhere should give a little.",
        240,
        (3, 0),
    ),
    want(
        ("clothes-festival", Slot::Clothes, 6),
        "Festival reds",
        "For the night all the lanterns go up.",
        80,
        (3, 1),
    ),
    // Sakura Lake.
    want(
        ("cape-blossom", Slot::Cape, 5),
        "Blossom cape",
        "Ten days a year it is hard to find you.",
        330,
        (4, 0),
    ),
    want(
        ("hat-crown", Slot::Hat, 4),
        "Blossom crown",
        "Paper. The trees were very particular about that.",
        210,
        (4, 1),
    ),
    want(
        ("sail-koi", Slot::Sail, 3),
        "Koi sail",
        "Swims upstream, given the choice.",
        320,
        (4, 1),
    ),
    want(
        ("hat-fox", Slot::Hat, 5),
        "Fox mask",
        "Worn pushed up, so that everyone knows it is you. Probably.",
        300,
        (4, 2),
    ),
    want(
        ("cloth-plum", Slot::Cloth, 3),
        "Plum silk cloth",
        "It was a festival banner until the wind had it.",
        150,
        (4, 0),
    ),
    want(
        ("clothes-plum", Slot::Clothes, 4),
        "Plum dusk",
        "The colour of the last ten minutes of the evening.",
        85,
        (4, 0),
    ),
    // The far north.
    want(
        ("cape-night", Slot::Cape, 6),
        "Long night cape",
        "The stars are in the right places. Somebody checked.",
        460,
        (5, 0),
    ),
    want(
        ("hat-hood", Slot::Hat, 6),
        "Fur-lined hood",
        "It is warm in there, and quiet, and rather hard to leave.",
        330,
        (5, 1),
    ),
    want(
        ("flame-moon", Slot::Flame, 3),
        "Moon wick",
        "Cold to look at. It is every bit as warm as the others.",
        260,
        (5, 1),
    ),
    want(
        ("sail-north", Slot::Sail, 5),
        "Northern lights sail",
        "Green, then violet, then it thinks about it and starts again.",
        480,
        (5, 2),
    ),
    want(
        ("flame-dusk", Slot::Flame, 5),
        "Dusk wick",
        "The last colour the sky does before it gives up for the day.",
        300,
        (5, 2),
    ),
    want(
        ("coat-white", Slot::Coat, 5),
        "A white",
        "In the snow there is only a saddle, coming nearer.",
        320,
        (5, 0),
    ),
    want(
        ("cloth-north", Slot::Cloth, 4),
        "Midwinter cloth",
        "Red wool, white stitches. Somebody's grandmother did not hurry.",
        190,
        (5, 1),
    ),
    want(
        ("clothes-wool", Slot::Clothes, 5),
        "Winter wool",
        "Undyed. The sheep did most of the work.",
        85,
        (5, 0),
    ),
    want(
        ("clothes-watch", Slot::Clothes, 7),
        "Night watch",
        "Only the lantern gives you away.",
        95,
        (5, 2),
    ),
    // One in every land, kept under a counter.
    kept(
        ("lamp-gourd", 1),
        "Harvest gourd",
        "It grew that shape. All anybody did was let the light out.",
        140,
        (0, 1),
    ),
    kept(
        ("lamp-float", 2),
        "Net float lantern",
        "Blown to hold up a net. It holds up very well on dry land.",
        190,
        (1, 1),
    ),
    kept(
        ("lamp-larch", 3),
        "Herder's box lantern",
        "Larch, with a roof on it. The wind up there reads that as manners.",
        240,
        (2, 0),
    ),
    kept(
        ("lamp-ship", 4),
        "Ship's lantern",
        "Ringed glass, to be seen from the next headland by someone tired.",
        300,
        (3, 2),
    ),
    kept(
        ("lamp-paper", 5),
        "Paper lantern",
        "Weighs less than the light in it.",
        360,
        (4, 0),
    ),
    kept(
        ("lamp-horn", 6),
        "Horn lantern",
        "Shed horn, scraped thin as a window. Snow does not bother it.",
        450,
        (5, 1),
    ),
];

/// What is owned, and what of it is worn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wardrobe {
    pub owned: BTreeSet<String>,
    /// By slot; a slot left out is their own.
    pub worn: BTreeMap<String, String>,
}

impl Wardrobe {
    /// Which look a slot has now: 0 is their own.
    pub fn look(&self, slot: Slot) -> usize {
        let id = self.worn.get(slot.id());
        id.and_then(|id| find(id)).map_or(0, |w| w.look)
    }

    /// Put on something owned, or (with `None`) their own again.
    pub fn wear(&mut self, slot: Slot, id: Option<&str>) -> Result<(), String> {
        let Some(id) = id else {
            self.worn.remove(slot.id());
            return Ok(());
        };
        if !self.owned.contains(id) || find(id).is_none_or(|w| w.slot != slot) {
            return Err("You do not have that".into());
        }
        self.worn.insert(slot.id().into(), id.into());
        Ok(())
    }

    /// Drop from a save whatever this version does not know.
    pub fn tidied(mut self) -> Wardrobe {
        self.owned.retain(|id| find(id).is_some());
        let owned = &self.owned;
        self.worn
            .retain(|slot, id| owned.contains(id) && find(id).is_some_and(|w| w.slot.id() == slot));
        self
    }
}

pub fn find(id: &str) -> Option<&'static Want> {
    WANTS.iter().find(|w| w.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::works::WORKS;

    #[test]
    fn every_want_is_different_and_is_sold_somewhere() {
        let mut ids = BTreeSet::new();
        let mut looks = BTreeSet::new();
        for w in WANTS {
            assert!(ids.insert(w.id), "two wants called {}", w.id);
            assert!(looks.insert((w.slot, w.look)), "{} looks as another", w.id);
            assert!(w.look > 0 && w.land < crate::pack::LANDS && w.stall < 3);
            assert!(w.id.starts_with(w.slot.id()));
        }
        // Every trader has something nobody else does.
        for land in 0..crate::pack::LANDS {
            for stall in 0..3 {
                let any = WANTS.iter().any(|w| (w.land, w.stall) == (land, stall));
                assert!(any, "nothing to want at {land}, {stall}");
            }
        }
    }

    #[test]
    fn everything_together_costs_what_the_game_gives() {
        let works: u32 = WORKS.iter().flat_map(|w| w.steps).map(|s| s.glims).sum();
        assert!((6_500..=7_600).contains(&works), "works cost {works}");
        // (What is kept under a counter is paid for by filling orders.)
        let open = WANTS.iter().filter(|w| w.orders == 0);
        let wants: u32 = open.map(|w| w.glims).sum();
        assert!((5_600..=7_100).contains(&wants), "wants cost {wants}");
    }

    #[test]
    fn only_what_is_owned_is_worn() {
        let mut w = Wardrobe::default();
        assert!(w.wear(Slot::Hat, Some("hat-fox")).is_err());
        w.owned.insert("hat-fox".into());
        assert!(w.wear(Slot::Cape, Some("hat-fox")).is_err());
        assert_eq!(w.wear(Slot::Hat, Some("hat-fox")), Ok(()));
        assert_eq!((w.look(Slot::Hat), w.look(Slot::Sail)), (5, 0));
        assert_eq!(w.wear(Slot::Hat, None), Ok(()));
        assert_eq!(w.look(Slot::Hat), 0);
        w.owned.insert("hat-from-next-year".into());
        w.worn.insert("cape".into(), "hat-fox".into());
        let w = w.tidied();
        assert_eq!((w.owned.len(), w.worn.len()), (1, 0));
    }
}
