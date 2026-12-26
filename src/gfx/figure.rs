//! The lamplighter and the horse: textured models made by `tools/figures`
//! (modelled there, painted onto one atlas each), read here and bent by
//! bones on the graphics card.
//!
//! Each has vertices (position, normal, tangent, texture coordinates, up to
//! four bones), an index list for each level of detail, and three maps:
//! colour and roughness; normals (as signed square roots, so that the
//! gentlest slopes keep their precision), ambient shade and metalness; and
//! how much of each of four chosen colours shows at a point (which four,
//! the vertex says: `slots`).

use super::math::*;
use std::io::Read;

/// Bytes per vertex: position (3 x f32), normal (4 x i16), tangent (4 x
/// i8), texture (2 x u16), bones and weights (4 x u8 each), then the group
/// of slots, how it is lit (`FIGURE_FS`) and two spare.
pub const STRIDE: usize = 40;

/// The colours a figure is painted with: three groups of four slots.
pub type Slots = [V3; 12];

pub struct Figure {
    pub vertices: Vec<u8>,
    /// Index lists, finest first.
    pub lods: Vec<Vec<u32>>,
    pub maps: Maps,
}

/// The three maps, `size` texels a side, four bytes a texel.
pub struct Maps {
    pub size: usize,
    /// Colour (sRGB), roughness.
    pub colour: Vec<u8>,
    /// Normal x and y, ambient shade, metalness.
    pub surface: Vec<u8>,
    /// The share of each slot's colour.
    pub mask: Vec<u8>,
}

macro_rules! figure_files {
    ($name:literal) => {
        Files {
            mesh: include_bytes!(concat!("../../assets/figures/", $name, ".bin")),
            colour: include_bytes!(concat!("../../assets/figures/", $name, "-colour.jpg")),
            surface: include_bytes!(concat!("../../assets/figures/", $name, "-surface.jpg")),
            normal: include_bytes!(concat!("../../assets/figures/", $name, "-normal.jpg")),
            mask: include_bytes!(concat!("../../assets/figures/", $name, "-mask.png")),
        }
    };
}

pub struct Files {
    mesh: &'static [u8],
    colour: &'static [u8],
    surface: &'static [u8],
    normal: &'static [u8],
    mask: &'static [u8],
}

pub const HORSE: Files = figure_files!("horse");
pub const RIDER: Files = figure_files!("rider");

impl Files {
    pub fn load(&self) -> Result<Figure, String> {
        let (vertices, lods) = read_mesh(self.mesh)?;
        let (size, colour) = jpeg(self.colour)?;
        let (_, surface) = jpeg(self.surface)?;
        let (_, normal) = jpeg(self.normal)?;
        let mask = png_rgba(self.mask)?;
        let n = size * size;
        if [colour.len(), surface.len(), normal.len()] != [n * 3; 3] || mask.len() != n * 4 {
            return Err("a figure's maps differ in size".into());
        }
        let texels = |a: &[u8], b: &dyn Fn(usize) -> [u8; 2], k: usize| -> Vec<u8> {
            (0..n)
                .flat_map(|i| {
                    let e = b(i);
                    let c = if k == 3 { a[i * 3 + 2] } else { e[0] };
                    [a[i * 3], a[i * 3 + 1], c, e[1]]
                })
                .collect()
        };
        Ok(Figure {
            vertices,
            lods,
            maps: Maps {
                size,
                colour: texels(&colour, &|i| [0, surface[i * 3]], 3),
                surface: texels(&normal, &|i| [surface[i * 3 + 2], surface[i * 3 + 1]], 2),
                mask,
            },
        })
    }
}

/// The mesh file (`atlas.py`, `export`): deflated, each byte of a vertex
/// stored as its difference from the last vertex's, column by column.
fn read_mesh(raw: &[u8]) -> Result<(Vec<u8>, Vec<Vec<u32>>), String> {
    let word = |b: &[u8], at: usize| -> Option<usize> {
        Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize)
    };
    let bad = || "a figure's mesh is damaged".to_string();
    if raw.get(..4) != Some(b"VFFG") || word(raw, 4) != Some(2) {
        return Err(bad());
    }
    let mut body = Vec::with_capacity(word(raw, 8).ok_or_else(bad)?);
    flate2::read::ZlibDecoder::new(&raw[12..])
        .read_to_end(&mut body)
        .map_err(|e| e.to_string())?;
    let n = word(&body, 0).ok_or_else(bad)?;
    let lods = word(&body, 4).ok_or_else(bad)?;
    let counts: Vec<usize> = (0..lods)
        .map(|l| word(&body, 8 + 4 * l))
        .collect::<Option<_>>()
        .ok_or_else(bad)?;
    let mut at = 8 + 4 * lods;
    let columns = body.get(at..at + n * STRIDE).ok_or_else(bad)?;
    let mut vertices = vec![0u8; n * STRIDE];
    for (c, column) in columns.chunks_exact(n).enumerate() {
        let mut v = 0u8;
        for (i, d) in column.iter().enumerate() {
            v = v.wrapping_add(*d);
            vertices[i * STRIDE + c] = v;
        }
    }
    at += n * STRIDE;
    let mut out = Vec::new();
    for count in counts {
        let b = body.get(at..at + 4 * count).ok_or_else(bad)?;
        let mut last = 0i64;
        let list: Vec<u32> = (0..count)
            .map(|i| {
                let z = u32::from_le_bytes([0, 1, 2, 3].map(|k| b[k * count + i]));
                last += i64::from(z >> 1) ^ -i64::from(z & 1);
                last as u32
            })
            .collect();
        if list.iter().any(|&i| i as usize >= n) {
            return Err(bad());
        }
        out.push(list);
        at += 4 * count;
    }
    Ok((vertices, out))
}

/// A square JPEG's width, and its pixels (three bytes each).
fn jpeg(raw: &[u8]) -> Result<(usize, Vec<u8>), String> {
    let mut d = zune_jpeg::JpegDecoder::new(std::io::Cursor::new(raw));
    let px = d.decode().map_err(|e| e.to_string())?;
    let (w, _) = d.dimensions().ok_or("no size")?;
    Ok((w, px))
}

fn png_rgba(raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut r = png::Decoder::new(std::io::Cursor::new(raw))
        .read_info()
        .map_err(|e| e.to_string())?;
    let mut px = vec![0; r.output_buffer_size().ok_or("a mask too large")?];
    let info = r.next_frame(&mut px).map_err(|e| e.to_string())?;
    if info.color_type != png::ColorType::Rgba {
        return Err("a mask without four channels".into());
    }
    px.truncate(info.buffer_size());
    Ok(px)
}
