# The lamplighter and the horse

What `src/gfx/figure.rs` reads and draws. Made by the scripts in
`tools/figures` (nothing here is edited by hand):

- `horse.*` by `tools/figures/horse.py`: our own design, modelled and
  painted from nothing.
- `rider.*` by `tools/figures/lamplighter.py`: MakeHuman's body, face, hands
  and skin (see below) in clothes of our own. The travellers on the roads
  and everyone in the villages are the same figure in other colours.
- `faces.bin` by `tools/figures/faces.py`: how far the rider's points move
  to make a woman, an old woman and man, a stout man and a youth of it
  (MakeHuman's shapes, CC0 as well). `src/folk.rs` says who has which.

The first two are five files each:

- `.bin`: the vertices and three index lists (near, middle, far), deflated;
  the format is `export` in `tools/figures/atlas.py` and `read_mesh` in
  `figure.rs`.
- `-colour.jpg`: colour, for what isn't painted in a chosen colour, and how
  dark the chosen ones are.
- `-normal.jpg`: the fine relief (x and y, as signed square roots).
- `-surface.jpg`: roughness, metalness, and the shade in folds and corners.
- `-mask.png`: how much of each of four chosen colours shows at a point.

## Making them again

See `tools/figures/README.md`.

## Licence

The horse and the clothes are the game's own, with the rest of its code.

The body, its skeleton and skin weights are MakeHuman's, from commit
`a8bc2d54ff0ac92e78ff71431b1023eda42bf482` of
https://github.com/makehumancommunity/makehuman, released under CC0 1.0
Universal by the project in September 2020 (`LICENSE.md`, section C, and
`LICENSE.ASSETS.md`). The skin, brows and fine relief come from MakeHuman's
"Skins 02" pack (`skins02_cc0.zip`,
https://static.makehumancommunity.org/assets/assetpacks/skins02.html), CC0
as well; they are kept here as VeloForge's rider wore them
(`tools/figures/skin-colour.jpg`, `skin.npz`). No attribution is required;
this note records where they come from.
