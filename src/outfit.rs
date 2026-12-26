//! What there is to wear: sets of colours for the lamplighter's clothes.
//! The clothes themselves are modelled once (`tools/figures/lamplighter.py`)
//! and dyed as they are drawn.

use crate::gfx::roam::character::Dress;
use crate::gfx::roam::colour;

/// A set of dyes (sRGB).
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct Outfit {
    /// Kept in saves: never change one once it can be owned.
    pub id: &'static str,
    pub name: &'static str,
    pub says: &'static str,
    pub cape: [u8; 3],
    pub lining: [u8; 3],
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
    pub hat: [u8; 3],
    pub band: [u8; 3],
}

const LEATHER: [u8; 3] = [104, 62, 36];
const DARK: [u8; 3] = [66, 42, 28];
const STRAW: [u8; 3] = [197, 170, 115];

/// The first is what the lamplighter sets out in.
pub const OUTFITS: &[Outfit] = &[
    Outfit {
        id: "keeper",
        name: "Lamplighter's own",
        says: "Saffron, so that whoever is lost can see you coming.",
        cape: [231, 142, 52],
        lining: [153, 79, 63],
        trim: [222, 160, 70],
        tunic: [32, 78, 84],
        shirt: [206, 190, 154],
        trousers: [84, 68, 50],
        boots: LEATHER,
        gloves: Some([112, 72, 42]),
        strap: DARK,
        scarf: [160, 58, 34],
        hat: STRAW,
        band: [231, 142, 52],
    },
    Outfit {
        id: "harbour",
        name: "Harbour blue",
        says: "Dyed with whatever the boatyard had left over.",
        cape: [44, 76, 122],
        lining: [132, 164, 184],
        trim: [214, 206, 184],
        tunic: [60, 92, 120],
        shirt: [222, 214, 194],
        trousers: [52, 56, 68],
        boots: [70, 54, 44],
        gloves: Some([86, 66, 50]),
        strap: [52, 38, 30],
        scarf: [186, 62, 46],
        hat: [176, 160, 122],
        band: [44, 76, 122],
    },
    Outfit {
        id: "moss",
        name: "Moss and bark",
        says: "The owls have stopped noticing.",
        cape: [78, 94, 46],
        lining: [116, 86, 48],
        trim: [156, 126, 70],
        tunic: [96, 74, 46],
        shirt: [180, 172, 132],
        trousers: [66, 70, 48],
        boots: [82, 56, 34],
        gloves: Some([88, 64, 38]),
        strap: [58, 40, 24],
        scarf: [138, 110, 48],
        hat: [150, 134, 86],
        band: [78, 94, 46],
    },
    Outfit {
        id: "ember",
        name: "Ash and ember",
        says: "Grey until the wind gets under it.",
        cape: [74, 72, 74],
        lining: [214, 84, 34],
        trim: [204, 92, 42],
        tunic: [98, 94, 92],
        shirt: [186, 180, 170],
        trousers: [56, 54, 56],
        boots: [48, 42, 40],
        gloves: Some([62, 54, 50]),
        strap: [40, 34, 32],
        scarf: [204, 92, 42],
        hat: [116, 108, 98],
        band: [204, 92, 42],
    },
    Outfit {
        id: "plum",
        name: "Plum dusk",
        says: "The colour of the last ten minutes of the evening.",
        cape: [96, 48, 88],
        lining: [206, 132, 96],
        trim: [206, 160, 110],
        tunic: [70, 52, 92],
        shirt: [214, 190, 178],
        trousers: [72, 56, 62],
        boots: [84, 50, 42],
        gloves: Some([98, 62, 52]),
        strap: [54, 34, 32],
        scarf: [206, 132, 96],
        hat: [168, 138, 104],
        band: [96, 48, 88],
    },
    Outfit {
        id: "snow",
        name: "Winter wool",
        says: "Undyed. The sheep did most of the work.",
        cape: [214, 204, 184],
        lining: [142, 60, 48],
        trim: [142, 60, 48],
        tunic: [174, 158, 130],
        shirt: [228, 222, 206],
        trousers: [110, 96, 78],
        boots: [96, 66, 44],
        gloves: Some([128, 92, 60]),
        strap: [80, 54, 36],
        scarf: [142, 60, 48],
        hat: [188, 172, 140],
        band: [142, 60, 48],
    },
    Outfit {
        id: "festival",
        name: "Festival red",
        says: "For the night all the lanterns go up.",
        cape: [172, 40, 36],
        lining: [222, 168, 72],
        trim: [226, 178, 84],
        tunic: [120, 30, 38],
        shirt: [232, 220, 192],
        trousers: [62, 48, 46],
        boots: [58, 38, 32],
        gloves: None,
        strap: [186, 138, 60],
        scarf: [226, 178, 84],
        hat: [206, 176, 116],
        band: [172, 40, 36],
    },
    Outfit {
        id: "watch",
        name: "Night watch",
        says: "Only the lantern gives you away.",
        cape: [28, 34, 58],
        lining: [70, 88, 126],
        trim: [122, 134, 160],
        tunic: [36, 42, 62],
        shirt: [104, 112, 132],
        trousers: [34, 36, 48],
        boots: [34, 30, 34],
        gloves: Some([46, 42, 48]),
        strap: [26, 24, 28],
        scarf: [70, 88, 126],
        hat: [66, 66, 76],
        band: [122, 134, 160],
    },
];

impl Outfit {
    /// Put it on, over the same hair and with the same things in hand.
    #[allow(dead_code)]
    pub fn wear(&self, dress: &mut Dress) {
        let (fit, hair, skin, eyes) = (dress.fit, dress.hair, dress.skin, dress.eyes);
        *dress = Dress {
            fit,
            hair,
            skin,
            eyes,
            ..self.dress()
        };
    }

    pub fn dress(&self) -> Dress {
        Dress {
            cape: colour(self.cape),
            lining: colour(self.lining),
            trim: colour(self.trim),
            tunic: colour(self.tunic),
            shirt: colour(self.shirt),
            trousers: colour(self.trousers),
            boots: colour(self.boots),
            gloves: self.gloves.map(colour),
            strap: colour(self.strap),
            scarf: Some(colour(self.scarf)),
            hat: colour(self.hat),
            band: colour(self.band),
            ..Dress::plain()
        }
    }
}
