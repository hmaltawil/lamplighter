# How the game fits together

Lamplighter is a round: you walk a dark land, do what it asks, and it pays you
in light. This note is for whoever adds to it: the shape of the game, its
numbers, its look, and which files are whose.

## The round

Do something (a beacon, an errand, a find, a dare) → **glims** to spend,
**things** to make with, **renown** that raises your **rank** → better works
(boots, sail, saddle, lantern...) and the next land.

- **Glims** are the one money. Shown with the four-pointed star.
- **Renown** is never spent. It makes your rank (1 to 10), and rank opens lands
  and better works. No other gates on lands.
- **Light** is what the lantern holds: 100 to begin with. It is the game's only
  hurt. Dark things take from it; a lit beacon fills it; at nought a flask of
  oil is used by itself, or you wake by the last fire you lit with a tenth of
  your glims gone (150 at most). Nobody is killed and nothing is fought.
- Nothing already done is ever taken away. Nothing needs waiting for by the
  clock, and nothing is sold for real money.

## The numbers

All in `rules/` and tested there in seconds: `cargo test -p lamplighter-rules`.

Rewards are written as they are in the Vale; `give` makes glims worth ×1, 1.15,
1.3, 1.45, 1.6 and 1.8 in the six lands. Renown is the same everywhere.

What a whole land should give, before that:

| | Glims | Renown |
|---|---|---|
| Six beacons and the land lit | 510 | 160 |
| Notes, rings, wisps | 130 | 30 |
| Quests (4 to 6; 30 to 120 glims, 10 to 30 renown each) | 350 | 100 |
| Dares (first win; again pays a fifth of the glims and no renown) | 300 | 80 |
| Finds: treasures, chests, a full set | 150 | 50 |
| Along the lanes: lamps, four places | 200 | 40 |
| A land | about 1,640 | 460 |

So about 13,500 glims in all. The works in `works.rs` cost 7,000; outfits, tack
and other wants should come to about 5,000 more, so everything can be had, but
not at once. A small job pays about 20 glims, a good one 100. A first work is
affordable within ten minutes, and about one more each quarter of an hour after.

| Rank | Renown | Opens |
|---|---|---|
| 1 Wick | 0 | The Vale |
| 2 Tinder | 50 | |
| 3 Lamplighter | 110 | Stillwater |
| 4 Wayfarer | 200 | |
| 5 Keeper | 300 | The High Pass |
| 6 Night warden | 520 | Saltmarsh Coast |
| 7 Beacon master | 770 | Sakura Lake |
| 8 Dawnbringer | 1,050 | Midwinter |
| 9 Light of the lands | 1,400 | |
| 10 Morning star | 1,800 | |

Beacons and notes alone reach the Coast; the last two lands want some of the
rest as well.

Each land has three things to gather (`goods.rs`): one that lies about (worth 2
to 4), one to look for (5 to 9) and one that is a find (14 to 26). A trader
asks three times what they give. A work never needs something from a land its
rank does not open (tested).

Every trader has an order (`orders.rs`): the first two of their land's things,
for twice what the counter gives, and always another after it. The first three
in a land give 8 renown each and bring out a lantern of that land's own
(`orders` in `wants.rs`). Buying for an order loses glims (tested).

## The look and the words

New things must look and sound as if they had always been there.

- **Mood**: a quiet, dark land that is glad to see you. Warm light against cold
  blue. Wonder before danger; the dark is lonely and restless, never gory.
- **World**: this one, long ago; nothing from space or science fiction.
  Before engines. Lanterns, cloth, straw, wood, brass, stone. No plastic,
  neon, asphalt, guns, coins with faces, or skulls.
- **Colours**: night `#0b1029`, ink `#1c2145`, paper `#f2e5c6`, flame `#ff9d3f`,
  ember `#c8501a`, cold `#a8d8ef`, cream `#fbf1da` (as variables in
  `style.css`). Flame colours mean lit, warm, yours; cold blue means not yet.
  Each land keeps its own palette: a stall in Sakura Lake is not the Vale's
  repainted.
- **Models**: shapes from `Mesh` (tubes, discs, quads) with matt colours a
  little uneven, as in `props.rs` and `src/gfx/riviera.rs`; bright things use
  `MAT_LAMP`, and fire, glows and sparks `sparks.rs` (`props::flame`,
  `sparks::halo`, `sparks::spark`: into any `Mesh`, all drawn in one call). Real sizes: a person is 1.75 m. No flat signs with text.
- **Page**: serif text; paper sheets with plain rules between things, not cards
  in boxes; line icons on a 24 grid; no emoji. Text 13 px or more, buttons 44 px.
  Everything works by keyboard, touch and gamepad, and stands still for those
  who ask for less motion. No `alert`, `confirm` or `prompt`.
- **Words**: short, dry, kind. "Stones on the roof keep the roof on the
  chalet." Say what happens, not how exciting it is; no exclamation marks, no
  "epic", no "XP". Things are *made better*, not "upgraded to level 2".
- **Sounds**: made in `sound.js` from harp, glass, voices and wood, in the
  land's own key (`note(k)` goes up it, so any two sounds agree). Small things
  are plucked, good ones sung as well; only a beacon is given the whole band.
  Nothing recorded, and nothing that beeps.
- **Music**: every land's tunes grow from the same four notes, the fifth
  below, then one, two, three. By night one plays alone, with long rests; at
  dusk others join; by day the tune goes from hand to hand. The beacons' own
  tune gains a note with each, and the sixth ends it.

## Adding a part

A part is a folder in `src/parts/` that implements `Part` (`src/parts/mod.rs`),
and a file in `page/parts/` for its pages. `Here` (`src/game/here.rs`) is
all it is given of the game; add a method there when one is missing.

```rust
fn step(&mut self, here: &mut Here) {
    for s in &here.plan().places.folk {
        if here.near(s.at, 3.0) && here.offer("[E] Talk to Ansel") {
            here.say(Some("Ansel"), "Evening. The dark has been restless.");
            let r = Reward { glims: 30, renown: 10, items: &[("oil", 1)] };
            here.give_once("quests:ansel:met", &r, "Ansel's thanks");
        }
    }
}
fn draw(&mut self, here: &mut Here, set: &mut Set) {
    for s in &here.plan().places.folk {
        let moves = Moves { heading: s.facing as f32, time: set.t, ..Default::default() };
        let at = here.grounded(s.at);
        set.person(&Person { at, moves, dress: &self.dress, worn: Worn::default(), hat: true });
    }
}
```

- **Everything earned goes through `give`** (or `give_once`, with a key that
  starts with the part's id; keys are kept for ever). Glims, renown, items, the
  note on the screen, new ranks and saving follow from it. `gather` is for
  picking up; `pack_mut().spend` and `take` for paying.
- **`load` and `save`** keep the part's own memory, for the whole game (keep
  what belongs to a land by its number). Read it so that missing or odd values
  mean "as new": old saves must always open.
- **`offer`** is the one line at the bottom ("[E] ..."); the first to ask has
  it. **`tool`** is the same for [Q].
- **`heard`** gets every event: `lit:<beacon>:<how many>`, `free`,
  `note:<n>`, `ring:<n>:<of>`, `wisp:<n>:<of>`, `got:<item>:<n>`,
  `given:<json>`, `bought:`, `sold:`, `improved:<work>:<step>`, `snuffed:<glims>`,
  and any a part sends (`here.event("dares:won:2")`: start with the part's id).
  That is how parts know of each other; they do not call each other.
- **Places** come from `Plan::places` (`survey.rs`), worked out from the land:
  `market` for shops, `folk` for quests, `camps` for dares, `wild`, `heights`,
  `shore` and `deep` for finds and dares. A part that needs others adds its own
  field there. Heights may be a little out: use `here.grounded`. What must be
  reached by water goes through `Plan::out_of_current`.
- **Numbers that works change** are read with `here.stat(Stat::Reach)`. Add new
  ones to `Stat` and `BASE`, never a second copy elsewhere.
- **Cost**: a model kept in an `Arc` and set with `Set::stand` lies on the
  graphics card and costs next to nothing; all else in `draw` is sent each
  frame. Draw only what is within 250 m or so, and stay under 20,000 corners
  a part in the usual view.

On the page:

```js
Parts.add("shops", game => ({
  icons: { trader: "M4 10 6 4h12l2 6z" },               // for signs and goals
  leaves: [{ id: "stall", name: "Stall", nav: false, key: "KeyK", button: 14, draw(node) { ... } }],
  book: { id: "wild", name: "Creatures", draw(node) { ... } }, // pages in the notebook, added to `node`
  tell(mine, told) {},                                   // each frame; `mine` is the part's own `tell`
  happened(what, rest, whole) {},                        // each event
}));
```

`game.ask("shops", { buy: "oil" })` calls the part's `does` and gives
`{ said, no }`, `no` being why not. `game.ask("pack", ...)` does what is common:
`{ improve: "boots" }`, `{ buy: "oil", n: 1 }`, `{ sell: "reed", n: 5 }`,
`{ use: "oil" }`. `game.pack()` is what is carried, `game.items`, `game.works`
and `game.ranks` what there is, `game.lacks(work)` why not yet,
`game.asks(item)` a price; `game.open(leaf)`, `game.again()` (draw it afresh),
`game.glance()` (draw the world once more), `game.say`, `game.banner`, `game.el`, `game.glims(n)`. Styles in the part's own
`.css`, every rule under its own id or a class that starts with it. Use
`.shelf`, `.do` and `.meter` from `style.css` where they fit. The world stands
still while a leaf is open; one with `live: true` lies beside a view that goes
on, with the figure as `Here::show` sets it.

**Hands** (`page/hands.js`): never listen for a key or read a gamepad in a
part, for players change them. Write a key as it is to begin with, "[E] Trade",
and `lettered`, `say`, `tip` and prompts put in what the player has in hand (a
key, a gamepad's button, or nothing by touch). A leaf's `key` and `button` open
and shut it; a key for anything else goes in the `ACTS` table there. Every button, slider and list in a leaf is reached by the arrow
keys and the gamepad without more work, if it is a real `button`, `input` or
`select`. `game.hands.of(e.code)` says what a key does, for the few that must.

**To be read**: words over the view stand on a dark label (`#0b1029b3` or
darker), never on the sky itself. `node tools/play/reads.js` (and `reads.js
phone`) goes through every page for faint words, small buttons and rings that
cannot be seen; run it after changing how something looks.

**Over the view** (`page/over.js`): `tip(key, text, done)` teaches a thing once;
tips wait for each other, and one goes when `done(told)` is true. In CSS,
`--mid` is where things in the middle begin under the compass, and `--low`
where they end above the thumbs: use them, not figures of your own, and phones
work. What is always counted goes in `game.side`, under the purse, one below the
other. `.tabs` is the row for pages within a leaf. `node tools/play/hands.js`
plays with keys, touch and gamepad and finds what lies over what.

## Finds

- What is found is **set out on a shelf** (`finds/shelf.rs`) by the street of
  each land's first village, `stands[2]`: leave that place clear. The village
  gives something for two and for four, and the land's keepsake for all six.
- One treasure in each land **does something** (`TOOLS` in `making.rs`, what it
  does in `finds/tools.rs`) and is used from what is at hand, with a rest
  between. Nothing in the game may need one of them.
- Chests 4, 5, 6 and 8 of a land have a lock to work out (`finds/keepers.rs`):
  a script that opens every chest must do so too.
- Every treasure has a sound, `touch-<id>` (`TOUCH` in `sound.js`).

## Dares and the dark

- **Trials** (`courses.rs` lays them out, `trials.rs` times them): in each
  land one by glider, one on horseback along a lane, and one by boat, or on
  foot where there is no water. Gold is meant for a clean run with nothing made
  better, the **flame** after it for a better horse, boat, glider or boots.
  Pim Ferrow (`rival.rs`, his way through the gates in `pace.rs`) goes along at
  the pace of the next medal. **Today's round** ([Q] at the post) is one of the
  land's trials a day with a `Twist`: the wrong way round, through narrow
  gates, or with none missed; it pays once a day.
- **Shades** keep every beacon but the first dark after nightfall until the
  lantern's light lets them go, and find you on the way at dusk and by night.
  None come within 75 m of a village's middle or 55 m of a lit beacon. Those let
  go stay gone, and each time they put the light out near a beacon one more of
  its keepers does not come back: nobody is shut out for good.
- Each land has **one shade of its own** (`Kind::of`, drawn in `haunts.rs`):
  the Vale's scarecrow only walks unseen, Stillwater's drowned one goes along
  under the ground, High Pass's ram charges and runs itself giddy, the Coast's
  false light throws the dark from afar, Sakura Lake's paper lantern comes
  apart in moths, and near Midwinter's cold one your light runs low.
- **Caught**: a burst of light in the moment a shade's eyes flash stuns it,
  costs nothing, and light tells twice on it for a while.
- **[Q]**: a tap bursts the light round you, holding it throws a beam. Both
  spend light. What the lantern is made better with (`Stat::Light`, `Shine`)
  makes both stronger.
- **The great ones**: once six beacons burn, one stands on its own ground
  (`Dares::arena`). It never puts the light out for good: near nothing, it lets
  you be. Each has one way of fighting that no other has (`Attack` in
  `night.rs`): crows, a dive under the ground, a dark flock, a light swung
  round low, a flight overhead, the dark closing in. Each is explained the
  first time. With the lantern a player can afford by then each takes about a
  minute; with nothing bought the last one wins.
- `Here` has for this: `using`, `keep_dark`, `throw_light`, `benight`,
  `stand_back`, `press`, `set_off`, `havens`.
- `node tools/play/dares.js 0 3` runs the trials, drives off shades and meets
  the great one by itself, and says how each went (`WORKS='{"lantern":2}'`
  with what is made better, `ONLY=trials` for a part of it, `MEEK=1` for one
  who never throws light).

## Creatures

Three kinds a land (`LANDS` in `src/parts/wild/mod.rs`), drawn by
`src/gfx/roam/wild.rs`. Land is looked over in squares of 128 m and a band is
settled where its kind would live, away from roads, villages and beacons.
Moving near them wears on their nerves: heads up at a third, gone when it is
full. Whoever stands still close by is come up to. Each kind is got to know
once, for 10 glims and 4 renown (20 and 8 more for a land's three), and then
does not mind walking. Foxes lead to what is hidden (`Here::scent`), air goes
up under an eagle (`warm_air`), dolphins speed a boat, otters bring things.

They call as `sound:<name>`, with `-left` or `-right`: deer, hooves, marmot,
fox, wings, swan, heron, flamingo, crane, gull, owl, eagle, dolphin, whale,
splash, plop, friend. `node tools/play/wild.js 0:Hare 4:Sika` walks up to some.

## Weather

Each land has two or three kinds of its own, listed in `src/game/skies.rs`:
clear for two and a half minutes, then a minute and a half of one of them. It
is for looking at and listening to: nothing waits for it, and nothing is taken
by it. It clears for trials, great ones, talk and a carried flame. A part can
ask `here.weather()` and `here.blows()`, and hears `weather:<kind>` when one
comes. How each looks is in `look` in `src/gfx/mod.rs`.

`node tools/play/skies.js 0 3` runs a quarter of an hour of it in lands 0 and 3
and says what came; `stage.play.weather("storm")` holds one, for pictures.

## Along the lanes

The branch roads have lamps, four places to stop at, and people going by.
`src/gfx/roam/wayside.rs` says where it all stands (laid last, so nothing else
moves for it), `rests.rs` has the models, `src/parts/wayside/` what they do,
`ways.rs` the trodden path to each place and the light on the road.

- **Lamps**, one about every ninety metres of a lane between villages. They
  catch from the lantern of whoever passes within 6 m on foot or horse, and
  burn for good. A whole lane lit pays 6 glims and 2 a lamp, and shades keep
  off it (`Here::lamplight`); all of a land's pay 40 and 8 renown.
- **A view** with a spyglass that marks places on the map, **a rest** whose
  fire once lit fills the lantern and keeps shades away, **five that sing** a
  tune to be played back three times (30 glims, 8 renown), and **a bell**
  answered by sparks from where something is hidden. Finding one pays 5 and 2.
- **Travellers** walk from village to village and tell of places not yet found.

`node tools/play/wayside.js 0 3` does all of it in lands 0 and 3.

## Whose files

One owner each, so branches merge cleanly. Others may add a line or two where
a list asks for it (a `Stat`, an item, a method in `here.rs`).

| Part | Files |
|---|---|
| Core: moving on foot, gliding, boats, saves, pace and balance, merging, the link | `src/game.rs`, `src/game/here.rs`, `ways.rs`, `src/parts/mod.rs`, `rules/src/pack.rs`, `page/parts.js`, `page/worker.js`, loading, saving and the frame loop in `page/game.js`, `tools/play/`, `DESIGN.md` |
| Screens and controls | `page/index.html`, `page/style.css`, and in `page/game.js` the hands (keys, mouse, touch, gamepad), what is over the view, the map, bag, notebook, travel page and settings. A part's own leaves stay its thread's: tell them, or change a line or two |
| Sound, music, atmosphere | `page/sound.js`, `src/sound/`, `tools/listen/`, `tools/play/hear.js`, `src/gfx/roam/sparks.rs`, `src/game/glow.rs` (bursts of light, and what glimmers after dark) |
| Horse and clothes | `src/parts/horse.rs`, `page/parts/horse.*`, `src/game/ride.rs`, `src/horse.rs`, `src/outfit.rs`, `src/gfx/figure.rs`, `src/folk.rs` (what each person looks like in themselves), `src/gfx/roam/hair.rs`, `src/gfx/roam/character.rs` (`Dress`), the riding parts of `step`, `pose`, `figures` and `heard` in `game.rs` |
| Villagers | `src/parts/villagers/` (`day.rs` what there is to do and where, `lines.rs` names, clothes and what is said), `Doing` in `character.rs`; `tools/play/village.js` watches them |
| Roads and villages | `src/game/ground.rs`, `src/gfx/roam/survey.rs`, `src/lands.rs`, `src/gfx/terrain*`, the road's shaders, `src/gfx/roam/ways*.rs`, `crafts.rs`, `greens.rs`, `wayside.rs`, `rests.rs`, `src/parts/wayside/`, `page/parts/wayside.js` |
| Midwinter, and what makes each land its own | the weather and how it is drawn (`src/game/skies.rs`, `look` in `src/gfx/mod.rs`, the sky's shaders), the creatures (`src/parts/wild/`, `page/parts/wild.*`, `src/gfx/roam/wild.rs`), its entries in `src/lands.rs` and `src/scenery.rs`, its route in `src/route.rs`, its own model and shader files in `src/gfx/`, its colour in `TINT` in `game.js`, its three things in `COMMON` (tell finds) |
| Shops and upgrades | `src/parts/shops/`, `page/parts/shops.*`, `rules/src/works.rs`, `SHOPS` in `goods.rs` |
| Quests and characters | `src/parts/quests/`, `page/parts/quests.*`, `QUESTS` in `goods.rs` |
| Finds and crafting | `src/parts/finds/`, `page/parts/finds.*`, `src/gfx/roam/finds.rs`, `hoard.rs`, `COMMON` and `FINDS` in `goods.rs` |
| Dares and the dark | `src/parts/dares/`, `page/parts/dares.*`, `DARES` in `goods.rs` |

Work goes in rounds. Send small branches often: one improvement or a few, each
tried in the game, with `main` merged in first. Say what changed for the
player, what was checked, and what is not known. Tell the core thread before
changing a number in `rules/`, or how the player moves. A branch that is being
waited for by others goes first.

Merging goes horse, roads, the sixth land, finds, shops, quests, dares. Merge `main` into your
branch before handing it over, and never rewrite what is pushed.

## Trying it

`QUICK=1 ./build.sh`, then `node tools/play/round.js 0 3` plays lands 0 and 3 by
itself and says how it went; `node tools/play/story.js` plays the whole story
from an empty save, going only where the game says, and tells where it is stuck; `tools/play/lib.js` is for tests of a part's own
(`stage` on the page steps the game by hand: `?still`). Before handing over:
`cargo fmt --all --check`, `cargo clippy --release --target
wasm32-unknown-unknown -- -D warnings`, `cargo test -p lamplighter-rules`, a
save from before the part still opens, and pictures looked at in more than one
land, by night and by day.
