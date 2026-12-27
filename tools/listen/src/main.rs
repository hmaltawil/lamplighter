//! `cargo run --release -p lamplighter-listen -- <folder> [what...]`: every
//! land's music by night, at dusk and by day, its beacons' tune, the dark,
//! the hurry and the villages, as `.wav` files, with how loud each is.
//! `what` keeps those whose names hold one of the words.

#[allow(dead_code, unused_imports, clippy::needless_range_loop)]
#[path = "../../../src/sound/mod.rs"]
mod sound;

use sound::{fill, Band, Ears, Mood, Sounds};
use std::path::Path;

const LANDS: [&str; 6] = ["vale", "stillwater", "pass", "coast", "sakura", "midwinter"];
static QUIET: Sounds = Sounds {
    leaves: 0.3,
    brook: 0.0,
    callers: [&[]; 3],
};

fn main() {
    let mut args = std::env::args().skip(1);
    let to = args.next().unwrap_or("listen".into());
    let words: Vec<String> = args.collect();
    std::fs::create_dir_all(&to).expect("a folder to write to");
    let wanted = |n: &str| words.is_empty() || words.iter().any(|w| n.contains(w.as_str()));
    let jobs: Vec<(String, usize, Mood, usize)> = (0..6)
        .flat_map(|k| {
            let calm = |lit, hour| Mood {
                lit,
                hour,
                ..Mood::default()
            };
            [
                ("night", calm(0, 2), 60),
                ("dusk", calm(3, 1), 90),
                ("day", calm(6, 0), 110),
                (
                    "village",
                    Mood {
                        village: 1.0,
                        ..calm(4, 0)
                    },
                    40,
                ),
                (
                    "village-night",
                    Mood {
                        village: 1.0,
                        ..calm(0, 2)
                    },
                    40,
                ),
                (
                    "near",
                    Mood {
                        dread: 1,
                        ..calm(0, 2)
                    },
                    20,
                ),
                (
                    "great",
                    Mood {
                        dread: 2,
                        ..calm(6, 2)
                    },
                    25,
                ),
                (
                    "hurry",
                    Mood {
                        hurry: true,
                        ..calm(4, 0)
                    },
                    25,
                ),
            ]
            .map(|(n, m, secs)| (format!("{}-{n}", LANDS[k]), k, m, secs))
        })
        .collect();
    std::thread::scope(|s| {
        for part in jobs.chunks(jobs.len().div_ceil(4)) {
            let (to, wanted) = (&to, &wanted);
            s.spawn(move || {
                for (name, land, mood, secs) in part {
                    if wanted(name) {
                        let mut band = Band::new(*land, *mood);
                        let t = std::time::Instant::now();
                        let all = fill(secs * 100, |o| band.block(o));
                        let share = t.elapsed().as_secs_f32() / *secs as f32;
                        write(Path::new(to), name, &all, share);
                    }
                }
            });
        }
    });
    for (k, land) in LANDS.iter().enumerate() {
        let name = format!("{land}-beacons");
        if wanted(&name) {
            let mut band = Band::new(k, Mood::default());
            let all: Vec<f32> = (1..=6).flat_map(|n| band.beacon(n)).collect();
            write(Path::new(&to), &name, &all, 0.0);
        }
        for (hour, at) in ["day", "dusk", "night"].into_iter().enumerate() {
            let name = format!("{land}-place-{at}");
            if wanted(&name) {
                let mut ears = Ears::new(k, &QUIET);
                ears.hear(&[0.0, hour as f32, 0.0, 0.0, 1.0, 0.5, -0.4]);
                write(Path::new(&to), &name, &ears.mix(4000), 0.0);
            }
        }
    }
}

/// Write it, and say how loud it is: on the whole, and at its loudest.
fn write(to: &Path, name: &str, all: &[f32], share: f32) {
    let mut out = Vec::with_capacity(44 + all.len() * 2);
    let bytes = all.len() as u32 * 2;
    out.extend(b"RIFF");
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(48_000u32.to_le_bytes());
    out.extend(192_000u32.to_le_bytes());
    out.extend(4u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    for v in all {
        out.extend(((v.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes());
    }
    std::fs::write(to.join(format!("{name}.wav")), out).expect("written");
    let peak = all.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let power = all.iter().map(|v| v * v).sum::<f32>() / all.len() as f32;
    println!(
        "{name:26} {:6.1} dB on the whole, {:5.1} dB at most, {:.1}% of one core",
        10.0 * power.max(1e-12).log10(),
        20.0 * peak.max(1e-6).log10(),
        100.0 * share,
    );
}
