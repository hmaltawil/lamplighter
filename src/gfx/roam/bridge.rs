//! Land built away from the page's own thread. The 3D world asks for land as
//! it does in the app; the page passes each request to a web worker running
//! this same code (`build`), and hands what comes back to `deliver`.

use super::super::{impostor, picture_trees, terrain, wonders, Picture, CARDS, TREE_COUNT};
use crate::route::Route;
use std::cell::RefCell;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use terrain::{Built, FarData, Group, Request, TerrainData, Tile, KINDS};

type Ends = (Receiver<Request>, Sender<Built>);

thread_local! {
    static OPEN: RefCell<Option<Ends>> = const { RefCell::new(None) };
    static CLEAR: RefCell<Vec<(f64, f64)>> = const { RefCell::new(Vec::new()) };
}

/// Places (east, north) that trees, bushes and rocks are cleared from in the
/// land that comes back from now on.
pub fn keep_clear(places: Vec<(f64, f64)>) {
    CLEAR.with(|c| *c.borrow_mut() = places);
}

/// Take out what grows too close to a place kept clear.
fn clear(t: &mut TerrainData) {
    CLEAR.with(|places| {
        let places = places.borrow();
        let near = |x: f32, z: f32, room: f64| {
            let (x, z) = (t.ox + x as f64, t.oz - z as f64);
            places.iter().any(|p| (x - p.0).hypot(z - p.1) < room)
        };
        for (k, list) in t.instances.iter_mut().enumerate() {
            let wild = matches!(terrain::OBJECTS[k].group, Group::Tree | Group::Bush);
            if !(wild || k == terrain::ROCK) || list.is_empty() {
                continue;
            }
            let all = std::mem::take(list);
            for i in all.chunks_exact(terrain::INSTANCE_STRIDE) {
                if !near(i[0], i[2], 5.5 + 0.35 * i[5] as f64) {
                    list.extend_from_slice(i);
                }
            }
        }
    });
}

/// The 3D world's ends of the bridge. (The page has one world, its first: any
/// made after it only stand in for a moment while it is moved.)
pub fn open(asked: Receiver<Request>, done: Sender<Built>) {
    OPEN.with(|o| {
        o.borrow_mut().get_or_insert((asked, done));
    });
}

/// The newest land asked for since the last call: round where, and whether
/// nothing is shown yet.
pub fn asked() -> Option<(f64, f64, bool)> {
    OPEN.with(|o| {
        let o = o.borrow();
        let mut newest = None;
        while let Ok(r) = o.as_ref()?.0.try_recv() {
            newest = Some((r.cx, r.cz, r.hurry));
        }
        newest
    })
}

/// Land that came back from the worker.
pub fn deliver(data: &[u8]) {
    let mut r = Reader { data, at: 0 };
    let built = match r.byte() {
        0 => {
            let mut t = read_window(&mut r);
            clear(&mut t);
            Built::Window(Box::new(t))
        }
        1 => Built::Far(read_far(&mut r)),
        _ => {
            read_cards(&mut r);
            return;
        }
    };
    OPEN.with(|o| {
        if let Some((_, done)) = o.borrow().as_ref() {
            let _ = done.send(built);
        }
    });
}

/// The worker's side: builds land and writes it out.
#[derive(Default)]
pub struct Yard {
    builder: terrain::Builder,
}

impl Yard {
    /// The land round (`cx`, `cz`), each part handed to `send` as it is
    /// ready: the pictures of trees not sent before, the land, then the
    /// distant land when it is due.
    pub fn build(
        &mut self,
        route: &Route,
        at: (f64, f64),
        hurry: bool,
        mut send: impl FnMut(Vec<u8>),
    ) {
        self.builder.build(route, at, hurry, |b| {
            if let Built::Window(w) = &b {
                picture_trees(&w.instances, 1);
                write_cards(&mut send);
            }
            send(write(&b));
            true
        });
    }
}

#[derive(Default)]
struct Writer(Vec<u8>);

impl Writer {
    fn count(&mut self, n: usize) {
        self.0.extend((n as u32).to_le_bytes());
    }
    fn f64(&mut self, v: f64) {
        self.0.extend(v.to_le_bytes());
    }
    fn bytes(&mut self, v: &[u8]) {
        self.count(v.len());
        self.0.extend_from_slice(v);
    }
    fn floats(&mut self, v: &[f32]) {
        self.count(v.len());
        self.0.extend(v.iter().flat_map(|x| x.to_le_bytes()));
    }
    fn whole(&mut self, v: &[u32]) {
        self.count(v.len());
        self.0.extend(v.iter().flat_map(|x| x.to_le_bytes()));
    }
    fn tiles(&mut self, v: &[Tile]) {
        self.count(v.len());
        for t in v {
            self.0.extend(t.first.to_le_bytes());
            self.0.extend(t.count.to_le_bytes());
            for x in t.lo.iter().chain(&t.hi) {
                self.0.extend(x.to_le_bytes());
            }
        }
    }
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let b = self.data[self.at..self.at + N].try_into().unwrap();
        self.at += N;
        b
    }
    fn byte(&mut self) -> u8 {
        self.take::<1>()[0]
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take())
    }
    fn f32(&mut self) -> f32 {
        f32::from_le_bytes(self.take())
    }
    fn f64(&mut self) -> f64 {
        f64::from_le_bytes(self.take())
    }
    fn bytes(&mut self) -> Vec<u8> {
        let n = self.u32() as usize;
        let v = self.data[self.at..self.at + n].to_vec();
        self.at += n;
        v
    }
    fn floats(&mut self) -> Vec<f32> {
        (0..self.u32()).map(|_| self.f32()).collect()
    }
    fn whole(&mut self) -> Vec<u32> {
        (0..self.u32()).map(|_| self.u32()).collect()
    }
    fn tiles(&mut self) -> Vec<Tile> {
        (0..self.u32())
            .map(|_| Tile {
                first: self.u32(),
                count: self.u32(),
                lo: std::array::from_fn(|_| self.f32()),
                hi: std::array::from_fn(|_| self.f32()),
            })
            .collect()
    }
}

fn write(b: &Built) -> Vec<u8> {
    let mut w = Writer::default();
    match b {
        Built::Window(t) => {
            w.0.push(0);
            w.bytes(t.route_id.as_bytes());
            for v in [
                t.ox,
                t.oz,
                t.size,
                t.water_level.unwrap_or(f64::NAN),
                t.snow_level,
            ] {
                w.f64(v);
            }
            w.0.push(t.sea as u8);
            w.tiles(&t.tiles);
            w.floats(&t.verts);
            w.whole(&t.indices);
            for i in &t.instances {
                w.floats(i);
            }
            w.floats(&t.shadows);
        }
        Built::Far(f) => {
            w.0.push(1);
            w.bytes(f.route_id.as_bytes());
            w.f64(f.ox);
            w.f64(f.oz);
            w.floats(&f.volcano);
            w.tiles(&f.tiles);
            w.floats(&f.verts);
            w.whole(&f.indices);
            w.floats(&f.mountains);
            w.0.push(f.lattice.is_some() as u8);
            if let Some((i, t)) = &f.lattice {
                w.whole(i);
                w.tiles(t);
            }
            w.count(f.wonders.len());
            for o in f.wonders.iter() {
                w.count(o.model);
                for v in o.at {
                    w.f64(v);
                }
                w.floats(&[o.rot, o.scale[0], o.scale[1], o.reach, o.keep]);
            }
        }
    }
    w.0
}

fn read_window(r: &mut Reader) -> TerrainData {
    let route_id = String::from_utf8(r.bytes()).unwrap_or_default();
    let (ox, oz, size, water, snow_level) = (r.f64(), r.f64(), r.f64(), r.f64(), r.f64());
    let sea = r.byte() == 1;
    let tiles = r.tiles();
    let verts = r.floats();
    let indices = r.whole();
    let instances: [Vec<f32>; KINDS] = std::array::from_fn(|_| r.floats());
    TerrainData {
        tiles,
        ox,
        oz,
        size,
        verts,
        indices,
        instances,
        shadows: r.floats(),
        route_id,
        water_level: (!water.is_nan()).then_some(water),
        snow_level,
        sea,
    }
}

fn read_far(r: &mut Reader) -> FarData {
    let route_id = String::from_utf8(r.bytes()).unwrap_or_default();
    let (ox, oz) = (r.f64(), r.f64());
    let volcano = r.floats().try_into().unwrap_or([0.0; 3]);
    let tiles = r.tiles();
    let verts = r.floats();
    let indices = r.whole();
    let mountains = r.floats();
    let lattice = (r.byte() == 1).then(|| (r.whole(), r.tiles()));
    let wonders = (0..r.u32())
        .map(|_| {
            let model = r.u32() as usize;
            let at = std::array::from_fn(|_| r.f64());
            let v = r.floats();
            wonders::Wonder {
                model,
                at,
                rot: v[0],
                scale: [v[1], v[2]],
                reach: v[3],
                keep: v[4],
            }
        })
        .collect();
    FarData {
        ox,
        oz,
        verts,
        indices,
        tiles,
        mountains,
        lattice,
        wonders: Arc::new(wonders),
        volcano,
        route_id,
    }
}

/// The trees' pictures made since the last call, one message each.
fn write_cards(send: &mut impl FnMut(Vec<u8>)) {
    for tree in 0..TREE_COUNT {
        let made = {
            let mut cards = CARDS.lock().unwrap();
            if !matches!(cards[tree], Picture::Made(_)) {
                continue;
            }
            std::mem::replace(&mut cards[tree], Picture::Sent)
        };
        if let Picture::Made(atlas) = made {
            let mut w = Writer::default();
            w.0.push(2);
            w.count(tree);
            w.count(atlas.levels.len());
            for l in &atlas.levels {
                w.count(l.size);
                w.bytes(&l.albedo);
                w.bytes(&l.normal);
                w.bytes(&l.depth);
            }
            send(w.0);
        }
    }
}

fn read_cards(r: &mut Reader) {
    let tree = r.u32() as usize;
    let levels = (0..r.u32())
        .map(|_| impostor::Level {
            size: r.u32() as usize,
            albedo: r.bytes(),
            normal: r.bytes(),
            depth: r.bytes(),
        })
        .collect();
    CARDS.lock().unwrap()[tree] = Picture::Made(Box::new(impostor::Atlas { levels }));
}
