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
    /// The same vertices with other people's faces and builds
    /// (`tools/figures/faces.py`), if it has any.
    pub others: Vec<Vec<u8>>,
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
            faces: None,
        }
    };
}

pub struct Files {
    mesh: &'static [u8],
    colour: &'static [u8],
    surface: &'static [u8],
    normal: &'static [u8],
    mask: &'static [u8],
    faces: Option<&'static [u8]>,
}

pub const HORSE: Files = figure_files!("horse");
pub const RIDER: Files = Files {
    faces: Some(include_bytes!("../../assets/figures/faces.bin")),
    ..figure_files!("rider")
};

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
        let others = match self.faces {
            Some(raw) => read_faces(raw, &vertices, &lods[0])?,
            None => Vec::new(),
        };
        Ok(Figure {
            vertices,
            lods,
            others,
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

/// How far apart two of the places in `faces.bin` are (m).
const FACE_STEP: f32 = 0.00004;

/// Which way each corner of `tri` faces, corners in one place together.
fn facing(at: &[V3], same: &[u32], tri: &[u32]) -> Vec<V3> {
    let mut n = vec![[0.0; 3]; at.len()];
    for t in tri.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| at[i as usize]);
        let f = cross(sub(b, a), sub(c, a));
        for i in t {
            let k = same[*i as usize] as usize;
            n[k] = add(n[k], f);
        }
    }
    same.iter().map(|k| norm(n[*k as usize])).collect()
}

/// Everyone in `raw` (`faces.py`): `base`'s vertices, each moved as far as
/// theirs is, and turned as the skin about it turns.
fn read_faces(raw: &[u8], base: &[u8], tri: &[u32]) -> Result<Vec<Vec<u8>>, String> {
    let bad = || "the faces are damaged".to_string();
    if raw.get(..4) != Some(b"VFFF") || raw.len() < 12 {
        return Err(bad());
    }
    let mut body = Vec::new();
    flate2::read::ZlibDecoder::new(&raw[12..])
        .read_to_end(&mut body)
        .map_err(|e| e.to_string())?;
    let n = base.len() / STRIDE;
    let word = |k: usize| u32::from_le_bytes([0, 1, 2, 3].map(|i| body[4 * k + i])) as usize;
    if body.len() < 8 || word(0) != n || body.len() != 8 + 6 * n * word(1) {
        return Err(bad());
    }
    let float = |v: &[u8], at: usize| f32::from_le_bytes([0, 1, 2, 3].map(|i| v[at + i]));
    let short = |v: &[u8], at: usize| i16::from_le_bytes([v[at], v[at + 1]]);
    let at: Vec<V3> = (base.chunks_exact(STRIDE))
        .map(|v| [0, 4, 8].map(|k| float(v, k)))
        .collect();
    // (Corners in one place, apart only in their texture, are one.)
    let mut first = std::collections::HashMap::new();
    let same: Vec<u32> = (at.iter().enumerate())
        .map(|(i, p)| *first.entry(p.map(f32::to_bits)).or_insert(i as u32))
        .collect();
    let was = facing(&at, &same, tri);
    let mut all = Vec::new();
    for b in body[8..].chunks_exact(6 * n) {
        let mut to = at.clone();
        for k in 0..3 {
            let mut d = 0i16;
            for (i, p) in to.iter_mut().enumerate() {
                let j = k * n + i;
                d = d.wrapping_add(i16::from_le_bytes([b[j], b[3 * n + j]]));
                p[k] += f32::from(d) * FACE_STEP;
            }
        }
        let now = facing(&to, &same, tri);
        let mut out = base.to_vec();
        for (i, v) in out.chunks_exact_mut(STRIDE).enumerate() {
            for k in 0..3 {
                v[4 * k..4 * k + 4].copy_from_slice(&to[i][k].to_le_bytes());
            }
            let own = [12, 14, 16].map(|k| f32::from(short(v, k)) / 32767.0);
            let turned = norm(add(own, sub(now[i], was[i])));
            for k in 0..3 {
                let x = (turned[k] * 32767.0).round() as i16;
                v[12 + 2 * k..14 + 2 * k].copy_from_slice(&x.to_le_bytes());
            }
        }
        all.push(out);
    }
    Ok(all)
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
