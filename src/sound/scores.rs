//! The music of the six lands. Each has a tune for the dark and one for the
//! day, both grown from the same four notes (the fifth below, then one, two,
//! three: a lamplighter going up a ladder), and the band that plays them.
//!
//! Tunes are written a bar at a time, `|` between them: `d5` lasts a beat,
//! `d5=2` two, `-` is a rest. Chords are one to a bar.

use super::voices::Voice;

pub struct Score {
    /// Beats in a bar, and beats a minute by day, at dusk and by night.
    pub beats: f32,
    pub pace: [f32; 3],
    pub night: Tune,
    pub day: Tune,
    /// What comes between, and goes somewhere else.
    pub turn: Tune,
    pub band: Band,
    /// The day's key: what its beacons ring in (a MIDI number near 62).
    pub key: f32,
    /// How long the land rings (s).
    pub ring: f32,
}

pub struct Tune {
    pub chords: &'static str,
    pub tune: &'static str,
}

pub struct Band {
    /// Who has the tune, by turns.
    pub leads: [Voice; 2],
    /// Who has it by night.
    pub lone: Voice,
    /// Who answers under it, and who holds the harmony.
    pub second: Voice,
    pub pads: [Voice; 2],
    pub plucked: Voice,
    /// Its figure: (beat, which note of the chord from the bottom, how loud).
    pub figure: &'static [(f32, i32, f32)],
    /// The same by night: a few notes only.
    pub sparse: &'static [(f32, i32, f32)],
    /// Glints high over it.
    pub glint: Voice,
    /// What beats time, once most of the beacons burn, and in villages.
    pub beat: &'static [(f32, Voice, f32)],
    /// The strum of a village.
    pub strum: Voice,
}

pub static SCORES: [Score; 6] = [
    // The Vale: a waltz for a lane between hedges. D.
    Score {
        beats: 3.0,
        pace: [96.0, 84.0, 60.0],
        night: Tune {
            chords: "Bm | G | D | A | Bm | G | Em7 | F#m | Bm | G | D | A | Em | G | F#m | Bm",
            tune: "f#4 b4=2 | c#5 d5=2 | a4=3 | -=3 | f#4 b4=2 | d5=1.5 c#5=0.5 b4 | g4 b4=2 | a4=3 | \
                   f#4 b4=2 | c#5 d5=2 | f#5=2 e5 | c#5=3 | b4=2 g4 | b4 a4 g4 | f#4=3 | -=3",
        },
        day: Tune {
            chords: "D | Bm | A | G | G | D/F# | Asus4 | A | D | Bm | F#m | Bm | G | A | D | D",
            tune: "a4 d5=2 | e5 f#5=2 | a5=1.5 f#5=0.5 e5 | d5=3 | b4 d5=2 | e5 f#5 d5 | e5=3 | a4=2 - | \
                   a4 d5=2 | e5 f#5=2 | a5=1.5 b5=0.5 a5 | f#5=3 | g5 f#5 e5 | f#5 e5 c#5 | d5=3 | d5=2 -",
        },
        turn: Tune {
            chords: "G | A | F#m | Bm | G | D/F# | Em7 | A",
            tune: "b5=2 a5 | a5=1.5 g5=0.5 e5 | f#5=2 a5 | f#5=2 d5 | b4 d5 g5 | f#5=2 d5 | e5 g5 f#5 | e5=3",
        },
        band: Band {
            leads: [Voice::Flute, Voice::Fiddle],
            lone: Voice::Flute,
            second: Voice::Clarinet,
            pads: [Voice::Strings, Voice::Strings],
            plucked: Voice::Harp,
            figure: &[(0.0, 0, 1.0), (0.5, 2, 0.5), (1.0, 3, 0.7), (1.5, 4, 0.5), (2.0, 5, 0.65), (2.5, 3, 0.45)],
            sparse: &[(0.0, 0, 0.9), (1.0, 2, 0.6), (2.0, 4, 0.5)],
            glint: Voice::Celesta,
            beat: &[(0.0, Voice::Drum, 0.8), (1.0, Voice::Shaker, 0.5), (2.0, Voice::Shaker, 0.6), (2.5, Voice::Drum, 0.3)],
            strum: Voice::Lute,
        },
        key: 62.0,
        ring: 2.4,
    },
    // Stillwater: a boat song, six to the bar. F.
    Score {
        beats: 6.0,
        pace: [168.0, 148.0, 112.0],
        night: Tune {
            chords: "Dm | Bb | F | C | Gm | Dm/F | Bb | Asus4",
            tune: "a4 d5=3 e5=2 | f5=4 d5=2 | c5=6 | -=6 | bb4=2 d5=4 | a4=4 f4=2 | d5=3 c5 bb4=2 | a4=6",
        },
        day: Tune {
            chords: "F | Dm | Bb | C | F/A | Bb | Gm7 | C | F | Dm | Bb | F/A | Gm | C | F | F",
            tune: "c5 f5=3 g5=2 | a5=4 f5=2 | d5=3 f5=2 g5 | e5=3 g5=3 | a5=3 c6=2 a5 | bb5=2 a5 f5=3 | \
                   d5=2 f5 g5=3 | e5=2 d5 c5=3 | c5 f5=3 g5=2 | a5=4 f5=2 | bb5=3 d6=2 bb5 | c6=3 a5=3 | \
                   bb5=2 a5 g5=3 | e5=3 g5=3 | f5=6 | f5=3 -=3",
        },
        turn: Tune {
            chords: "Bb | C | Am | Dm | Gm | C | F | C",
            tune: "d5=3 f5=3 | e5=3 g5=3 | c6=4 a5=2 | a5=3 f5=3 | d5=2 g5 bb5=3 | a5=2 g5 e5=3 | f5=4 c5=2 | c5=6",
        },
        band: Band {
            leads: [Voice::Clarinet, Voice::Flute],
            lone: Voice::Clarinet,
            second: Voice::Fiddle,
            pads: [Voice::Strings, Voice::Choir],
            plucked: Voice::Harp,
            figure: &[(0.0, 0, 1.0), (1.0, 2, 0.5), (2.0, 4, 0.6), (3.0, 6, 0.75), (4.0, 4, 0.5), (5.0, 2, 0.45)],
            sparse: &[(0.0, 0, 0.9), (1.0, 2, 0.5), (2.0, 4, 0.5), (3.0, 5, 0.5)],
            glint: Voice::Glass,
            beat: &[(0.0, Voice::Drum, 0.7), (2.0, Voice::Shaker, 0.4), (3.0, Voice::Drum, 0.4), (5.0, Voice::Shaker, 0.5)],
            strum: Voice::Lute,
        },
        key: 65.0,
        ring: 3.0,
    },
    // The High Pass: a horn, and what the rock says back. G.
    Score {
        beats: 4.0,
        pace: [84.0, 74.0, 58.0],
        night: Tune {
            chords: "Em | C | Am | Em | G | D | C | Em",
            tune: "b3 e4=2 f#4 | g4=4 | -=4 | e4 g4 b3=2 | d4 g4=2 a4 | f#4=4 | e4=2 g4=2 | e4=4",
        },
        day: Tune {
            chords: "G | Em | C | D | G | F | C | G | G | Bm | C | Am | Em | C | D | G",
            tune: "d4 g4=2 a4 | b4=3 g4 | e4 g4 c5=2 | a4=4 | d4 g4=2 a4 | c5=2 a4 f4 | g4=2 e4 g4 | g4=3 - | \
                   b4 d5=2 b4 | d5=3 b4 | c5 b4 g4=2 | e4 a4 c5=2 | b4=2 g4=2 | e4 g4 c5 b4 | a4=3 d4 | g4=3 -",
        },
        turn: Tune {
            chords: "Em | C | G/B | D | Em | C | Am | D",
            tune: "g4=2 b4=2 | e5=3 d5 | d5=2 b4=2 | a4=4 | b4 e5=2 d5 | c5=2 g4=2 | a4 c5 e5=2 | d5=4",
        },
        band: Band {
            leads: [Voice::Horn, Voice::Fiddle],
            lone: Voice::Horn,
            second: Voice::Clarinet,
            pads: [Voice::Choir, Voice::Strings],
            plucked: Voice::Dulcimer,
            figure: &[(0.0, 0, 1.0), (0.5, 2, 0.5), (1.0, 3, 0.6), (1.5, 4, 0.5), (2.0, 5, 0.75), (2.5, 4, 0.45), (3.0, 3, 0.55), (3.5, 2, 0.4)],
            sparse: &[(0.0, 0, 0.9), (2.0, 3, 0.5)],
            glint: Voice::Glass,
            beat: &[(0.0, Voice::Drum, 0.9), (1.0, Voice::Wood, 0.25), (2.0, Voice::Drum, 0.5), (3.0, Voice::Wood, 0.3), (3.5, Voice::Drum, 0.3)],
            strum: Voice::Dulcimer,
        },
        key: 67.0,
        ring: 4.2,
    },
    // Saltmarsh Coast: a song for hauling on a rope, gone soft. A minor.
    Score {
        beats: 6.0,
        pace: [212.0, 180.0, 116.0],
        night: Tune {
            chords: "Am | F | C | G | Am | F | Dm | Em",
            tune: "e4 a4=3 b4=2 | c5=6 | g4=3 e4=3 | -=6 | e4 a4=3 b4=2 | c5=2 a4=4 | a4=3 f4=3 | e4=6",
        },
        day: Tune {
            chords: "Am | C | G | Am | F | C | G | Am | Am | C | G | Am | F | C | G | Am",
            tune: "e5 a5=2 b5 c6=2 | c6=2 b5 g5=3 | g5=2 a5 b5=2 g5 | a5=3 e5=3 | f5=2 g5 a5=2 c6 | g5=3 e5=2 c5 | \
                   d5=2 e5 d5=2 b4 | a4=5 - | e5 a5=2 b5 c6=2 | c6=2 b5 g5=3 | g5=2 a5 b5=2 g5 | a5=2 b5 c6=3 | \
                   a5=2 g5 f5=3 | e5=2 g5 c6=3 | b5=2 a5 g5=2 b5 | a5=5 -",
        },
        turn: Tune {
            chords: "F | C | G | Am | F | C | Dm | G",
            tune: "a5=3 c6=3 | g5=4 e5=2 | d5=2 g5 b5=3 | c6=2 b5 a5=3 | f5=2 a5 c6=3 | e6=2 d6 c6=3 | d6=2 c6 a5=3 | b5=3 g5=3",
        },
        band: Band {
            leads: [Voice::Concertina, Voice::Flute],
            lone: Voice::Concertina,
            second: Voice::Fiddle,
            pads: [Voice::Strings, Voice::Choir],
            plucked: Voice::Lute,
            figure: &[(0.0, 0, 1.0), (1.0, 3, 0.45), (2.0, 4, 0.55), (3.0, 2, 0.8), (4.0, 4, 0.45), (5.0, 5, 0.55)],
            sparse: &[(0.0, 0, 0.9), (2.0, 2, 0.5), (3.0, 4, 0.6)],
            glint: Voice::Celesta,
            beat: &[(0.0, Voice::Drum, 0.9), (2.0, Voice::Shaker, 0.5), (3.0, Voice::Drum, 0.6), (4.0, Voice::Shaker, 0.35), (5.0, Voice::Shaker, 0.55)],
            strum: Voice::Lute,
        },
        key: 60.0,
        ring: 2.2,
    },
    // Sakura Lake: by night the old scale with its two half steps, by day
    // the open one. D, and G.
    Score {
        beats: 4.0,
        pace: [76.0, 66.0, 50.0],
        night: Tune {
            chords: "D5 | Dm | A5 | A5 | Dm | Bb | A5 | A5 | Dm | Bb | Dm/F | A5 | Bb | Dm | A5 | D5",
            tune: "a4 d5=3 | e5 f5=3 | e5=4 | -=4 | f5 e5 d5=2 | bb4=3 a4 | a4=4 | -=4 | \
                   a4 d5=3 | f5 a5=3 | bb5=1.5 a5=0.5 f5=2 | e5=4 | f5 e5 d5=2 | a4=1.5 bb4=0.5 a4=2 | e4=4 | d4=3 -",
        },
        day: Tune {
            chords: "G | Em7 | Cadd9 | Dsus4 | G | Em | Am7 | Dsus4 | G | Em | Cmaj7 | D | Em | C | D | G",
            tune: "d5 g5=1.5 a5=0.5 b5 | a5 g5 e5=2 | g5 a5=0.5 g5=0.5 e5 d5 | d5=3 - | b4 d5 e5 g5 | b5=1.5 d6=0.5 b5 g5 | \
                   a5 g5 e5 g5 | a5=3 - | d5 g5=1.5 a5=0.5 b5 | g5 b5 d6=2 | e6 d6 b5 g5 | a5=3 - | g5 e5 d5 e5 | \
                   g5=2 a5 g5 | e5 d5 b4 d5 | g5=3 -",
        },
        turn: Tune {
            chords: "Em | Bm | Cadd9 | G | Em | Am7 | C | Dsus4",
            tune: "b5=4 | d6=2 b5=2 | g5=2 a5 e5 | d5=4 | e5 g5 b5=2 | a5=3 g5 | e5=2 g5=2 | a5=4",
        },
        band: Band {
            leads: [Voice::Shakuhachi, Voice::Koto],
            lone: Voice::Shakuhachi,
            second: Voice::Koto,
            pads: [Voice::Strings, Voice::Choir],
            plucked: Voice::Koto,
            figure: &[(0.0, 0, 1.0), (1.0, 2, 0.6), (1.5, 3, 0.5), (2.0, 4, 0.75), (2.75, 5, 0.4), (3.0, 4, 0.5), (3.5, 3, 0.4)],
            sparse: &[(0.0, 0, 1.0), (0.12, 2, 0.6), (2.5, 4, 0.5)],
            glint: Voice::Bowl,
            beat: &[(0.0, Voice::Taiko, 0.6), (1.5, Voice::Wood, 0.25), (3.0, Voice::Taiko, 0.3), (3.5, Voice::Wood, 0.2)],
            strum: Voice::Koto,
        },
        key: 67.0,
        ring: 3.4,
    },
    // Midwinter: strings over ice; the first sunrise turns it to E flat.
    Score {
        beats: 4.0,
        pace: [80.0, 68.0, 52.0],
        night: Tune {
            chords: "Cm | Ab | Eb | Bb | Cm | Ab | Fm | G5 | Cm | Ab | Eb/G | Bb | Fm | Ab | G5 | Cm",
            tune: "g4 c5=2 d5 | eb5=4 | bb4=3 g4 | -=4 | g4 c5=2 d5 | eb5=2 c5=2 | ab4=2 c5 ab4 | g4=4 | \
                   g4 c5=2 d5 | eb5=3 g5 | g5=2 f5 eb5 | d5=4 | c5 ab4 f4=2 | ab4=2 c5=2 | g4=3 bb4 | c5=4",
        },
        day: Tune {
            chords: "Eb | Cm | Ab | Bb | Eb/G | Ab | Fm | Bb | Eb | Cm | Ab | Eb/G | Fm | Bb | Ab | Eb",
            tune: "bb4 eb5=2 f5 | g5=3 eb5 | c5 eb5 ab5=2 | f5=4 | g5 bb5=2 g5 | ab5 g5 eb5=2 | c5 f5 ab5 g5 | f5=3 - | \
                   bb4 eb5=2 f5 | g5=2 c6=2 | c6 bb5 ab5=2 | g5=3 eb5 | f5 g5 ab5=2 | g5 f5 d5=2 | eb5=4 | eb5=3 -",
        },
        turn: Tune {
            chords: "Cm | Gm | Ab | Eb | Fm | Cm | Ab | Bb",
            tune: "eb5=4 | d5=4 | c5=2 eb5=2 | bb4=4 | c5=2 f5=2 | g5=4 | eb5=2 c5=2 | d5=4",
        },
        band: Band {
            leads: [Voice::Bone, Voice::Fiddle],
            lone: Voice::Bone,
            second: Voice::Drone,
            pads: [Voice::Choir, Voice::Strings],
            plucked: Voice::Kantele,
            figure: &[(0.0, 0, 1.0), (0.5, 2, 0.5), (1.0, 4, 0.6), (1.5, 3, 0.45), (2.0, 5, 0.75), (2.5, 4, 0.45), (3.0, 6, 0.55), (3.5, 3, 0.4)],
            sparse: &[(0.0, 0, 0.9), (1.0, 2, 0.5), (2.0, 4, 0.55), (3.0, 5, 0.35)],
            glint: Voice::Glass,
            beat: &[(0.0, Voice::Drum, 0.8), (0.0, Voice::Sleigh, 0.3), (1.0, Voice::Sleigh, 0.22), (2.0, Voice::Sleigh, 0.3), (2.0, Voice::Drum, 0.4), (3.0, Voice::Sleigh, 0.22), (3.5, Voice::Sleigh, 0.15)],
            strum: Voice::Kantele,
        },
        key: 63.0,
        ring: 3.8,
    },
];

/// (Beat it starts on within its bar, how long, its pitch.)
pub type Written = (f32, f32, f32);

impl Tune {
    pub fn bars(&self) -> usize {
        self.chords.split('|').count()
    }

    pub fn chord(&self, bar: usize) -> Chord {
        let c = self.chords.split('|').nth(bar % self.bars());
        Chord::read(c.unwrap_or("D").trim())
    }

    /// The notes of a bar.
    pub fn bar(&self, bar: usize) -> Vec<Written> {
        let text = self.tune.split('|').nth(bar % self.bars()).unwrap_or("");
        let mut at = 0.0;
        let mut out = Vec::new();
        for word in text.split_whitespace() {
            let (name, long) = word.split_once('=').unwrap_or((word, "1"));
            let long: f32 = long.parse().unwrap_or(1.0);
            if let Some(p) = pitch(name) {
                out.push((at, long, p));
            }
            at += long;
        }
        out
    }
}

/// "f#5" as a MIDI number; nothing for a rest.
fn pitch(name: &str) -> Option<f32> {
    let (class, rest) = class(name)?;
    let octave: i32 = rest.parse().ok()?;
    Some((12 * (octave + 1) + class) as f32)
}

/// The letter a name starts with, sharp or flat, and what comes after.
fn class(name: &str) -> Option<(i32, &str)> {
    let letter = name.chars().next()?.to_ascii_lowercase();
    let k = [9, 11, 0, 2, 4, 5, 7][(letter as usize)
        .checked_sub('a' as usize)
        .filter(|k| *k < 7)?];
    let rest = &name[1..];
    Some(match rest.as_bytes().first() {
        Some(b'#') => (k + 1, &rest[1..]),
        Some(b'b') => (k - 1, &rest[1..]),
        _ => (k, rest),
    })
}

/// The notes of a chord, as steps over C (0 to 11), its root first.
#[derive(Debug, Clone, PartialEq)]
pub struct Chord {
    pub notes: Vec<i32>,
    pub bass: i32,
}

impl Chord {
    pub fn read(text: &str) -> Chord {
        let (name, under) = text.split_once('/').unwrap_or((text, ""));
        let (root, kind) = class(name).unwrap_or((2, ""));
        let steps: &[i32] = match kind {
            "m" => &[0, 3, 7],
            "5" => &[0, 7],
            "m7" => &[0, 3, 7, 10],
            "maj7" => &[0, 4, 7, 11],
            "sus4" => &[0, 5, 7],
            "add9" => &[0, 4, 7, 2],
            _ => &[0, 4, 7],
        };
        Chord {
            notes: steps.iter().map(|s| (root + s).rem_euclid(12)).collect(),
            bass: class(under).map_or(root, |c| c.0).rem_euclid(12),
        }
    }

    /// The chord's notes from `from` up, one after another.
    pub fn ladder(&self, from: f32, n: usize) -> Vec<f32> {
        (from as i32..)
            .filter(|p| self.notes.contains(&p.rem_euclid(12)))
            .take(n)
            .map(|p| p as f32)
            .collect()
    }

    pub fn has(&self, pitch: f32) -> bool {
        self.notes.contains(&(pitch as i32).rem_euclid(12))
    }

    /// The bass, at or over `from`.
    pub fn root(&self, from: f32) -> f32 {
        from + (self.bass as f32 - from).rem_euclid(12.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every bar is full, every tune is as long as its chords, and what
    /// falls on the first beat belongs to the chord or leans on it kindly.
    #[test]
    fn the_tunes_are_written_right() {
        for (k, s) in SCORES.iter().enumerate() {
            for (name, t) in [("night", &s.night), ("day", &s.day), ("turn", &s.turn)] {
                assert_eq!(t.tune.split('|').count(), t.bars(), "{k} {name}");
                for (b, text) in t.tune.split('|').enumerate() {
                    let mut sum = 0.0;
                    for w in text.split_whitespace() {
                        let (n, long) = w.split_once('=').unwrap_or((w, "1"));
                        assert!(n == "-" || pitch(n).is_some(), "{k} {name} {b}: {w}");
                        sum += long.parse::<f32>().expect("a length");
                    }
                    assert_eq!(sum, s.beats, "{k} {name} bar {b}: {text}");
                    let c = t.chord(b);
                    // Long notes sound with the chord: never a half step
                    // over one of its notes.
                    for (at, long, p) in t.bar(b) {
                        let rub = c.notes.iter().any(|n| (p as i32 - n).rem_euclid(12) == 1);
                        assert!(
                            c.has(p) || long < 2.0 || !rub,
                            "{k} {name} bar {b}: {at} {p}"
                        );
                    }
                }
            }
        }
    }
}
