# Lamplighter

An open world to roam in a browser. Six lands have gone dark; you walk,
glide, ride and sail about them with a lantern, light the six beacons of
each, and the night turns to dusk and then to day.

The world is that of [VeloForge](https://github.com/hmaltawil/veloforge-1),
an indoor cycling app: its renderer, land, models and sounds are copied here,
compiled to WebAssembly and drawn with WebGL 2.

## Play

| | Keyboard and mouse | Touch | Gamepad |
|---|---|---|---|
| Move | W A S D or arrows; X keeps going | thumb on the ring | left stick |
| Look | mouse (click the view, or drag); V looks ahead, the wheel goes nearer | drag on the other side | right stick, pressed to look ahead |
| Jump; again in the air opens the glider | Space | Jump | A |
| Run, sprint, spend a gust of wind | Shift | Fast | B or right trigger |
| Light, take, write down | E, or click | Act | X |
| Throw light, use what is in hand | Q, or right click | the button that comes up | right shoulder |
| Bring out the next thing | R | in Finds | left shoulder |
| Horse, on and off | F | the horseshoe | Y |
| Map, quests, bag, finds | M, J, B, C | top right | the cross |
| Trials, notebook, what you wear, travel, settings | L, N, O, T, P or Escape | top right | Menu, then the shoulders |
| Full screen | G | top right | |

All keys and buttons can be changed in Settings, where there are also larger
words, slower messages, darker backing and less movement.
A boat comes by itself in deep water. Progress is kept in the browser.

## Build

```bash
cargo install wasm-bindgen-cli --version 0.2.131   # as in Cargo.lock
./build.sh                                         # QUICK=1 skips wasm-opt
python3 -m http.server -d dist 8000                # http://localhost:8000
```

`wasm-opt` (binaryen) is used if it is installed, for a smaller and faster
file. `dist/` can be put on any web server as it is.

`?land=0` to `?land=5` starts in that land. `?still` starts without running,
with `window.stage` to step the game by hand: that is how it is tested
without a graphics card. `?watch` has the same `stage` with the game running.

How the game fits together, its numbers and its look: [DESIGN.md](DESIGN.md).

## Where things are

- `src/game.rs`: the rules: how you get about, the beacons, rings, wisps and
  notes, the camera, and what the page is told each frame
- `src/game/`: getting about (`ways.rs`, `ride.rs`), the ground, and
  `here.rs`, what the parts of the game are handed
- `src/parts/` and `page/parts/`: shops, quests, finds and dares
- `rules/`: money, what is carried, works and ranks, with their tests
  (`cargo test -p lamplighter-rules`)
- `src/solid.rs`: what stands in the way, made from the models themselves
- `src/folk.rs`: the face, skin, eyes and hair of everyone you meet, by name.
- `src/horse.rs`, `src/outfit.rs`: the coats a horse can have, and the sets
  of clothes there are to wear
- `src/lands.rs`: the six lands, their routes and notes
- `src/lib.rs`: what the page calls
- `src/gfx/roam/ways.rs`: the branch roads and villages. `ways_table.rs` says
  where they run; `lay` levels the land for them and sets out houses, lamps
  and signposts (`style` says what each land builds with, `crafts.rs` has the
  small things; `OWN` in the table gives each village its layout, its heart
  and its trade, modelled in `greens.rs`), and the land's plan carries them to the rest of the game.
  `src/gfx/way_shaders.rs` paints what every road is made of, land by land.
  `wayside.rs` puts lamps and places to stop at along the lanes, modelled in
  `rests.rs`; `src/parts/wayside/` is what there is to do there.
- `src/gfx/roam/`: the game's part of the 3D world: `character.rs` (the
  lamplighter's poses, dress, cape, hat, glider and boat), `horse.rs` (how
  the horse moves), `props.rs` (beacons, flames, rings), `sparks.rs` (fire,
  glows and sparks, all drawn at once), `survey.rs` (where a land's beacons stand, worked out from
  the land; and the map), `bridge.rs` (land built in a web worker and handed
  over)
- `page/`: the page: `game.js` (loading, saving, frames, what events say),
  `hands.js` (keys, mouse, touch, gamepad), `over.js` (what is written over
  the view, and the tips), `sheet.js` (the pages, and settings), `map.js`,
  `sound.js` (footsteps, chimes and what you do), `worker.js`
- `src/sound/`: what a worker makes of the land's sounds and its music.
  `scores.rs` is the music written out, a tune for each land's night and one
  for its day; `music.rs` the band that plays it by what is going on;
  `voices.rs` its instruments, none of them recorded; `near.rs` fires and
  villages. All of it was made for the game: there is no recording in it.
  `cargo run --release -p lamplighter-listen -- <folder>` writes it all as
  `.wav` files, and `node tools/play/hear.js 0 <file.wav>` what `sound.js`
  makes; both say how loud each is.

### Copied from VeloForge

`src/gfx/` (but for `roam/`), `src/route.rs`, `src/routegen.rs`,
`src/scenery.rs`, `src/kit.rs`, `calls.rs` and `mix.rs` in `src/sound/`, and
`assets/`, as of its commit
`3f9ca27`. They are kept as close to the originals as can be, their tests
too (which run in VeloForge, not here), so that a later version can be
brought across. What is changed for the web is marked
`target_arch = "wasm32"`, nearly all of it in `src/gfx/mod.rs`: the camera
and figure come from `Scene::roam`, the road is drawn all round rather than
ahead only, and the sky blends between two hours. `src/gfx/portable.rs`
stands in for the threads and clock a page does not have, and
`src/gfx/terrain.rs` builds land through `Builder`, for the worker.

`src/world.rs`, `src/fit.rs` and `eframe/` stand in for the
parts of the app that the copied code expects.
