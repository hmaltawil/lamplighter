//! What there is to wear under the cape: sets of colours for the clothes.
//! The clothes themselves are modelled once (`tools/figures/lamplighter.py`)
//! and dyed as they are drawn.

use crate::gfx::roam::character::Dress;
use crate::gfx::roam::colour;

/// A set of dyes (sRGB).
#[derive(Debug, Clone, Copy)]
pub struct Outfit {
    /// The binding of the tunic, and the hems.
    pub trim: [u8; 3],
    pub tunic: [u8; 3],
    pub shirt: [u8; 3],
    pub trousers: [u8; 3],
    pub boots: [u8; 3],
    /// None goes bare-handed.
    pub gloves: Option<[u8; 3]>,
    /// Belt and buckled straps.
    pub strap: [u8; 3],
    pub scarf: [u8; 3],
}

const LEATHER: [u8; 3] = [104, 62, 36];
const DARK: [u8; 3] = [66, 42, 28];

/// Lamplighter's teal, which they set out in; harbour, moss, ash and ember,
/// plum, winter wool, festival, night watch. (`wants.rs` sells them.)
pub const OUTFITS: &[Outfit] = &[
    Outfit {
        trim: [222, 160, 70],
        tunic: [32, 78, 84],
        shirt: [206, 190, 154],
        trousers: [84, 68, 50],
        boots: LEATHER,
        gloves: Some([112, 72, 42]),
        strap: DARK,
        scarf: [160, 58, 34],
    },
    Outfit {
        trim: [214, 206, 184],
        tunic: [60, 92, 120],
        shirt: [222, 214, 194],
        trousers: [52, 56, 68],
        boots: [70, 54, 44],
        gloves: Some([86, 66, 50]),
        strap: [52, 38, 30],
        scarf: [186, 62, 46],
    },
    Outfit {
        trim: [156, 126, 70],
        tunic: [96, 74, 46],
        shirt: [180, 172, 132],
        trousers: [66, 70, 48],
        boots: [82, 56, 34],
        gloves: Some([88, 64, 38]),
        strap: [58, 40, 24],
        scarf: [138, 110, 48],
    },
    Outfit {
        trim: [204, 92, 42],
        tunic: [98, 94, 92],
        shirt: [186, 180, 170],
        trousers: [56, 54, 56],
        boots: [48, 42, 40],
        gloves: Some([62, 54, 50]),
        strap: [40, 34, 32],
        scarf: [204, 92, 42],
    },
    Outfit {
        trim: [206, 160, 110],
        tunic: [70, 52, 92],
        shirt: [214, 190, 178],
        trousers: [72, 56, 62],
        boots: [84, 50, 42],
        gloves: Some([98, 62, 52]),
        strap: [54, 34, 32],
        scarf: [206, 132, 96],
    },
    Outfit {
        trim: [142, 60, 48],
        tunic: [174, 158, 130],
        shirt: [228, 222, 206],
        trousers: [110, 96, 78],
        boots: [96, 66, 44],
        gloves: Some([128, 92, 60]),
        strap: [80, 54, 36],
        scarf: [142, 60, 48],
    },
    Outfit {
        trim: [226, 178, 84],
        tunic: [120, 30, 38],
        shirt: [232, 220, 192],
        trousers: [62, 48, 46],
        boots: [58, 38, 32],
        gloves: None,
        strap: [186, 138, 60],
        scarf: [226, 178, 84],
    },
    Outfit {
        trim: [122, 134, 160],
        tunic: [36, 42, 62],
        shirt: [104, 112, 132],
        trousers: [34, 36, 48],
        boots: [34, 30, 34],
        gloves: Some([46, 42, 48]),
        strap: [26, 24, 28],
        scarf: [70, 88, 126],
    },
];

impl Outfit {
    /// Put it on, under the same cape and hat.
    pub fn wear(&self, dress: &mut Dress) {
        dress.trim = colour(self.trim);
        dress.tunic = colour(self.tunic);
        dress.shirt = colour(self.shirt);
        dress.trousers = colour(self.trousers);
        dress.boots = colour(self.boots);
        dress.gloves = self.gloves.map(colour);
        dress.strap = colour(self.strap);
        dress.scarf = Some(colour(self.scarf));
    }
}
