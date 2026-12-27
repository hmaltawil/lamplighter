//! Lamplighter: a game in VeloForge's 3D world, for a web page. The page
//! (`page/`) holds one [`Play`] and draws with it; web workers running this
//! same code build the land ([`Builder`]) and make the sound ([`Listener`]).

// (Written as VeloForge writes it.)
#![allow(clippy::chunks_exact_to_as_chunks, clippy::needless_range_loop)]
// (A page has one thread.)
#![allow(clippy::arc_with_non_send_sync)]

// (Copied from VeloForge: some of what it works out for its rider is not
// used here.)
#[allow(dead_code, unused_imports, unused_variables, unused_assignments)]
#[allow(private_interfaces, clippy::arc_with_non_send_sync)]
mod gfx;
#[allow(dead_code)]
mod route;
#[allow(dead_code)]
mod routegen;
#[allow(dead_code)]
mod scenery;

#[allow(dead_code)]
mod fit;
mod folk;
mod game;
mod horse;
mod lands;
mod outfit;
mod parts;
mod solid;
#[allow(dead_code)]
mod sound;
mod world;

use eframe::egui::{PaintCallbackInfo, Painter, Pos2, Rect, Vec2};
use eframe::{egui_glow, glow};
use game::{Game, Saved, Wish};
use gfx::roam::{self, bridge, survey};
use lamplighter_rules as rules;
use std::sync::Arc;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn complain(what: &str);
}

#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|e| complain(&e.to_string())));
}

/// The six lands and what there is to find in them, as JSON.
#[wasm_bindgen]
pub fn lands() -> String {
    let all: Vec<_> = lands::LANDS
        .iter()
        .map(|l| {
            let notes: Vec<_> = l.notes.iter().map(|n| (n.name, n.says)).collect();
            serde_json::json!({ "name": l.name, "notes": notes })
        })
        .collect();
    serde_json::Value::from(all).to_string()
}

/// Everything that can be carried and made better, the ranks and what opens
/// each land, as JSON.
#[wasm_bindgen]
pub fn catalogue() -> String {
    use serde_json::json;
    let items: serde_json::Map<_, _> = rules::goods::all()
        .map(|i| {
            let sort = format!("{:?}", i.sort).to_lowercase();
            let v = json!({
                "name": i.name, "says": i.says, "sort": sort, "worth": i.worth, "land": i.land, "rare": i.rare,
            });
            (i.id.to_string(), v)
        })
        .collect();
    let step = |s: &rules::works::Step| json!({ "glims": s.glims, "needs": s.needs, "rank": s.rank, "says": s.says });
    let works: Vec<_> = rules::works::WORKS
        .iter()
        .map(|w| {
            let steps: Vec<_> = w.steps.iter().map(step).collect();
            json!({ "id": w.id, "name": w.name, "says": w.says, "steps": steps })
        })
        .collect();
    let makings: Vec<_> = rules::making::MAKINGS
        .iter()
        .map(|m| json!({ "id": m.id, "needs": m.needs, "makes": m.makes, "once": m.once(), "rank": m.rank() }))
        .collect();
    let finds = json!({
        "makings": makings, "materials": rules::making::MATERIAL,
        "treasures": rules::making::TREASURE, "keepsakes": rules::making::KEEPSAKES,
        "tools": rules::making::TOOLS.map(|t| t.0),
    });
    let (ranks, opens) = (rules::pack::RANKS, rules::pack::OPENS);
    json!({ "items": items, "works": works, "ranks": ranks, "opens": opens, "finds": finds })
        .to_string()
}

/// Unpack the figure (0) or the horse (1), a moment each.
#[wasm_bindgen]
pub fn unpack(which: u32) {
    roam::unpack(which);
}

#[wasm_bindgen]
pub struct Play {
    game: Game,
    brush: egui_glow::Painter,
    painter: Painter,
    blind: bool,
    /// Frames still drawn though blind, for land that has just come.
    taking: u32,
}

#[wasm_bindgen]
impl Play {
    #[wasm_bindgen(constructor)]
    pub fn new(
        gl: web_sys::WebGl2RenderingContext,
        land: usize,
        saved: &str,
        pack: &str,
        before: &str,
    ) -> Play {
        let pack = rules::Pack::load(pack, before);
        let gl = Arc::new(glow::Context::from_webgl2_context(gl));
        Play {
            game: Game::new(land, serde_json::from_str(saved).unwrap_or_default(), pack),
            brush: egui_glow::Painter::new(gl),
            painter: Painter::default(),
            blind: false,
            taking: 0,
        }
    }

    pub fn go_to(&mut self, land: usize, saved: &str) {
        let saved: Saved = serde_json::from_str(saved).unwrap_or_default();
        self.game.go_to(land, saved);
    }

    pub fn saved(&self) -> String {
        serde_json::to_string(&self.game.saved).unwrap_or_default()
    }

    /// The pack, to be kept: see `rules::Pack`.
    pub fn pack(&mut self) -> String {
        self.game.packed()
    }

    /// Something asked for on the page: see `Game::does`.
    pub fn does(&mut self, part: &str, what: &str) -> String {
        self.game.does(part, what)
    }

    /// Whether a land may be travelled to.
    pub fn is_open(&self, land: usize) -> bool {
        self.game.pack.is_open(land)
    }

    /// Why the next step of a work cannot be had, if it cannot.
    pub fn lacks(&self, work: &str) -> Option<String> {
        self.game.pack.lacks(work)
    }

    /// What a trader asks for one of something.
    pub fn asks(&self, item: &str) -> Option<u32> {
        self.game.pack.asks(item)
    }

    pub fn plan(&mut self, plan: &str) {
        if let Ok(p) = serde_json::from_str(plan) {
            self.game.set_plan(p);
        }
    }

    /// 0 to 2, and the share of the page's pixels the world is drawn at.
    pub fn quality(&mut self, level: u32, scale: f32) {
        self.game.quality(level, scale);
    }

    /// Land the world wants built: where, and whether in a hurry.
    pub fn asked(&self) -> Option<Vec<f64>> {
        bridge::asked().map(|(x, z, h)| vec![x, z, if h { 1.0 } else { 0.0 }])
    }

    pub fn deliver(&mut self, data: &[u8]) {
        self.taking = 3;
        bridge::deliver(data);
    }

    /// Move on by `dt` seconds and draw. `wish` is right, forward, the
    /// view's turn and tilt, then jump, fast, act, ride and tool (1 while
    /// held).
    pub fn frame(&mut self, dt: f64, w: u32, h: u32, wish: &[f64]) -> String {
        let on = |k: usize| wish.get(k).is_some_and(|v| *v > 0.5);
        let v = |k: usize| wish.get(k).copied().unwrap_or(0.0);
        let wish = Wish {
            go: [v(0), v(1)],
            look: [v(2), v(3)],
            jump: on(4),
            fast: on(5),
            act: on(6),
            ride: on(7),
            tool: on(8),
        };
        let size = [w as f32, h as f32];
        let rect = Rect::from_min_size(
            Pos2::new(0.0, 0.0),
            Vec2 {
                x: size[0],
                y: size[1],
            },
        );
        self.painter.clip = rect;
        let told = self.game.frame(&self.painter, size, wish, dt);
        // (As egui leaves things for what is painted with it.)
        unsafe {
            use glow::HasContext;
            let gl = self.brush.gl();
            gl.viewport(0, 0, w as i32, h as i32);
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(0, 0, w as i32, h as i32);
        }
        let painted = self.painter.painted.take();
        if self.blind && self.taking == 0 {
            return told;
        }
        self.taking = self.taking.saturating_sub(1);
        for p in painted {
            if let Some(f) = p.callback.downcast_ref::<egui_glow::CallbackFn>() {
                let info = PaintCallbackInfo {
                    viewport: p.rect,
                    clip_rect: rect,
                    pixels_per_point: 1.0,
                    screen_size_px: [w, h],
                };
                f.paint(info, &self.brush);
            }
        }
        told
    }

    /// How the player likes to see: how many times as far off, and whether
    /// the view comes round behind them by itself.
    pub fn sight(&mut self, far: f64, follow: bool) {
        self.game.sight = (far.clamp(0.5, 2.0), follow);
    }

    /// The player's own mark on the map, or none.
    pub fn pin(&mut self, x: Option<f64>, z: Option<f64>) {
        self.game.saved.pin = x.zip(z).map(|(x, z)| [x, z]);
    }

    /// Bring the view round behind the figure.
    pub fn behind(&mut self) {
        self.game.behind();
    }

    pub fn heard(&self) -> Vec<f32> {
        self.game.heard().to_vec()
    }

    /// Where the nearest thing of each note is, east and north, and how far
    /// off: nought by nought where there is none about.
    pub fn sights(&self) -> Vec<f64> {
        (0..5)
            .flat_map(|n| {
                self.game
                    .nearest_of(n)
                    .map_or([0.0, 0.0, -1.0], |(d, [x, z])| [x, z, d.max(0.0)])
            })
            .collect()
    }

    pub fn road(&self) -> Vec<f32> {
        self.game.road_line()
    }

    pub fn error(&self) -> Option<String> {
        self.game.error()
    }

    /// Frighten the horse under them (for looking at it).
    pub fn startle(&mut self) {
        self.game.startle();
    }

    /// No flashes of lightning, for whoever asks for less motion.
    pub fn gentle(&mut self, on: bool) {
        self.game.skies.gentle = on;
    }

    /// For looking at the game while building it: this weather, and no
    /// other, until told again ("" lets it come and go).
    pub fn weather(&mut self, name: &str) {
        use world::Weather::*;
        let all = [
            Clear, Cloudy, Fog, Rain, Mist, Shower, Storm, Gale, Blossom, Snow, Glitter,
        ];
        self.game.skies.held = all
            .into_iter()
            .find(|w| format!("{w:?}").eq_ignore_ascii_case(name));
    }

    /// The same: light as for a find, coins, a win ("sound:medal") or
    /// whatever else happens in the game.
    pub fn happens(&mut self, what: &str) {
        self.game.happens(what);
    }

    /// The same: be at (x, z).
    pub fn put(&mut self, x: f64, z: f64) {
        self.game.put(x, z);
    }

    /// The same: play on without drawing.
    pub fn blind(&mut self, on: bool) {
        self.blind = on;
    }

    /// The same: look from (x, z), `up` over the ground; nothing goes back
    /// to playing.
    pub fn pose(&mut self, at: Option<Vec<f64>>) {
        self.game.posed = at.and_then(|v| v.try_into().ok());
    }
}

/// Builds one land, in a web worker.
#[wasm_bindgen]
pub struct Builder {
    route: route::Route,
    from: f64,
    yard: bridge::Yard,
}

#[wasm_bindgen]
impl Builder {
    #[wasm_bindgen(constructor)]
    pub fn new(land: usize) -> Builder {
        Builder {
            route: lands::route(land),
            from: lands::LANDS[land].from,
            yard: bridge::Yard::default(),
        }
    }

    /// Where the beacons stand, as JSON.
    pub fn plan(&self) -> String {
        serde_json::to_string(&survey::plan(&self.route, self.from)).unwrap_or_default()
    }

    /// The map: see `survey::map`.
    pub fn map(&self) -> Vec<f32> {
        survey::map(&self.route, self.from)
    }

    /// The land round (x, z), each piece handed to `send` as it is ready.
    pub fn build(&mut self, x: f64, z: f64, hurry: bool, send: &js_sys::Function) {
        self.yard.build(&self.route, (x, z), hurry, |data| {
            let data = js_sys::Uint8Array::from(&data[..]);
            let _ = send.call1(&JsValue::NULL, &data);
        });
    }
}

/// Makes the sound of a land, in a web worker.
#[wasm_bindgen]
pub struct Listener {
    ears: sound::Ears,
    band: sound::Band,
}

#[wasm_bindgen]
impl Listener {
    #[wasm_bindgen(constructor)]
    pub fn new(land: usize) -> Listener {
        Listener {
            ears: sound::Ears::new(land, &lands::route(land).scenery.spec().sounds),
            band: sound::Band::new(land, sound::Mood::default()),
        }
    }

    pub fn hear(&mut self, now: &[f32]) {
        self.ears.hear(now);
    }

    /// The next `blocks` hundredths of a second (48 kHz, left and right by
    /// turns).
    pub fn mix(&mut self, blocks: usize) -> Vec<f32> {
        self.ears.mix(blocks)
    }

    /// The same of the music: `mood` is how many beacons burn, the hour,
    /// how far into a village, how near the dark is (0 to 2), whether there
    /// is a hurry, how high they fly and whether at a gallop.
    pub fn play(&mut self, mood: &[f32], blocks: usize) -> Vec<f32> {
        if let &[lit, hour, village, dread, hurry, soar, gallop] = mood {
            self.band.feel(sound::Mood {
                lit: lit as usize,
                hour: hour as usize,
                village,
                dread: dread as usize,
                hurry: hurry > 0.0,
                soar,
                gallop,
            });
        }
        sound::fill(blocks, |out| self.band.block(out))
    }

    /// What is heard when the `nth` beacon is lit, all of it.
    pub fn beacon(&mut self, nth: usize) -> Vec<f32> {
        self.band.beacon(nth)
    }

    /// One note of an instrument (24,000 samples a second), for the page's
    /// own chimes: 0 celesta, 1 glass, 2 harp, 3 choir, 4 bowl, 5 drum.
    pub fn note(which: usize, pitch: i32) -> Vec<f32> {
        use sound::Voice;
        let all = [
            Voice::Celesta,
            Voice::Glass,
            Voice::Harp,
            Voice::Choir,
            Voice::Bowl,
            Voice::Taiko,
        ];
        all[which.min(5)].make(pitch).wave
    }
}
