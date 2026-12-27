//! What everyone but the lamplighter looks like in themselves: their face,
//! build and skin, their eyes, and how they wear their hair. What they wear
//! is said where they stand (`parts/quests/story.rs`, `outfit.rs`,
//! `gfx/roam/wares.rs`).

use crate::gfx::roam::character::{
    Dress, Hairdo, GRANDFATHER, GRANDMOTHER, MAN, STOUT, WOMAN, YOUTH,
};
use crate::gfx::roam::colour;

/// Skin, from the fairest: the figure's own is the second.
pub const SKINS: [[u8; 3]; 6] = [
    [196, 158, 138],
    [177, 140, 120],
    [170, 130, 98],
    [146, 104, 78],
    [112, 76, 56],
    [82, 55, 42],
];
/// Eyes.
pub const EYES: [[u8; 3]; 5] = [
    [92, 74, 50],
    [58, 38, 26],
    [86, 110, 128],
    [84, 100, 66],
    [104, 108, 110],
];
/// Hair.
pub const HAIRS: [[u8; 3]; 8] = [
    [72, 46, 30],
    [34, 26, 24],
    [18, 16, 18],
    [120, 58, 28],
    [168, 118, 62],
    [198, 164, 104],
    [128, 122, 116],
    [214, 208, 198],
];

/// A face, and which of the skins, eyes and hairs; and how it is worn.
pub struct Own {
    pub face: usize,
    pub skin: usize,
    pub eyes: usize,
    pub hair: usize,
    pub worn: Hairdo,
}

const fn own(face: usize, skin: usize, eyes: usize, hair: usize, worn: Hairdo) -> Own {
    Own {
        face,
        skin,
        eyes,
        hair,
        worn,
    }
}

impl Own {
    pub fn wear(&self, d: &mut Dress) {
        d.face = self.face;
        d.skin = colour(SKINS[self.skin]);
        d.eyes = colour(EYES[self.eyes]);
        d.hair = colour(HAIRS[self.hair]);
        d.worn = self.worn;
    }
}

/// Someone by name; a stranger looks like the name's own numbers have it.
pub fn someone(name: &str) -> Own {
    use Hairdo::{Beard, Braids, Bun, Long, Loose, Short};
    match name {
        // Those with work to give.
        "Marta Quill" => own(WOMAN, 1, 3, 0, Bun),
        "Tobb Reed" => own(MAN, 1, 2, 0, Beard),
        "Hen Pockett" => own(STOUT, 0, 0, 3, Short),
        "Ansel Thorne" => own(GRANDFATHER, 0, 2, 7, Long),
        "Ida Vell" => own(WOMAN, 4, 1, 2, Bun),
        "Joss" => own(MAN, 3, 1, 1, Short),
        "Brannoch" => own(STOUT, 1, 3, 3, Beard),
        "Lio" => own(YOUTH, 1, 0, 0, Short),
        "Greta Stamm" => own(WOMAN, 0, 2, 4, Braids),
        "Captain Nerys Oake" => own(GRANDMOTHER, 5, 1, 7, Loose),
        "Paolo Brusco" => own(STOUT, 2, 1, 2, Beard),
        "Dina Salt" => own(WOMAN, 3, 1, 2, Braids),
        "Hana Mori" => own(WOMAN, 2, 1, 2, Bun),
        "Old Kenji" => own(GRANDFATHER, 2, 1, 7, Long),
        "Sumi" => own(WOMAN, 2, 1, 2, Braids),
        "Sigrun Holm" => own(GRANDMOTHER, 0, 2, 7, Bun),
        "Tock" => own(GRANDFATHER, 0, 4, 6, Long),
        "Aslak" => own(MAN, 2, 1, 1, Beard),
        "Orsolya Wren" => own(GRANDMOTHER, 1, 4, 7, Loose),
        // Traders.
        "Matthis" | "Gian" | "Genji" => own(GRANDFATHER, 1, 2, 6, Beard),
        "Wren" | "Flurina" | "Caterina" | "Tamsin" => own(WOMAN, 2, 0, 1, Loose),
        "Ursin" | "Nunzio" => own(STOUT, 1, 0, 1, Beard),
        "Benedetta" => own(GRANDMOTHER, 2, 1, 6, Bun),
        "Haru" => own(MAN, 2, 1, 2, Short),
        "Suzu" => own(WOMAN, 2, 1, 2, Bun),
        "Sunniva" => own(GRANDMOTHER, 0, 2, 7, Braids),
        "Torvald" => own(MAN, 0, 2, 5, Beard),
        "Eira" => own(WOMAN, 0, 2, 5, Braids),
        _ => stranger(
            name.bytes()
                .fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b))),
        ),
    }
}

/// Anyone at all: another for each `n`.
pub fn stranger(n: u32) -> Own {
    use Hairdo::{Beard, Braids, Bun, Loose, Short};
    let of = |k: u32, m: usize| {
        let h =
            (n.wrapping_mul(2_654_435_761) ^ k.wrapping_mul(40_503)).wrapping_mul(2_246_822_519);
        (h >> 16) as usize % m
    };
    let face = [WOMAN, MAN, WOMAN, STOUT, GRANDMOTHER, GRANDFATHER][of(1, 6)];
    let old = face == GRANDMOTHER || face == GRANDFATHER;
    let she = face == WOMAN || face == GRANDMOTHER;
    let skin = [0, 1, 1, 2, 3, 4, 5][of(2, 7)];
    let hair = match (old, skin) {
        (true, _) => 6 + of(3, 2),
        (_, 0..=1) => of(3, 6),
        _ => 1 + of(3, 2),
    };
    let eyes = if skin > 1 { of(4, 2) } else { of(4, 5) };
    let worn = match (she, of(5, 3)) {
        (true, 0) => Bun,
        (true, 1) => Braids,
        (true, _) => Loose,
        (false, 0) => Beard,
        _ => Short,
    };
    own(face, skin, eyes, hair, worn)
}
