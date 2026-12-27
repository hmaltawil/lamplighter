# The lamplighter and the horse: how they are made

Python scripts that model the two, paint them, and write `assets/figures`
(see its README for the files and licences). The game doesn't need any of
this to build.

```bash
python3 -m venv /opt/figures && /opt/figures/bin/pip install -r tools/figures/requirements.txt
/opt/figures/bin/python tools/figures/horse.py       [--fast] [OUT_DIR]
/opt/figures/bin/python tools/figures/lamplighter.py [--fast] [OUT_DIR]
/opt/figures/bin/python tools/figures/faces.py
/opt/figures/bin/python tools/figures/preview.py DIR OUT-%.png --view three,side --size 1100x740
```

`--fast` paints at a lower resolution, for looking; at full quality each
takes a few minutes. The first run fetches MakeHuman's body (CC0) into
`.cache`. `preview.py` renders a finished pair in Blender, in any of the
poses and colours.

- `shapes.py`: solids, tubes and sheets, as distance fields made into
  meshes, or swept.
- `brushes.py`: noise and edges.
- `atlas.py`: unwraps the parts onto one texture, paints them, works out
  the shade in folds and corners, thins the far models, writes the files.
- `horse.py`: the horse with its saddle, cloth, bags, bedroll and bridle.
  It writes its bones for the game too, into `src/gfx/roam/bones.rs`;
  `src/gfx/roam/horse.rs` moves them.
- `human.py`: MakeHuman's body, bent into the riding pose that the bones are
  at rest in (`poses.json`), its hands closed (`grips.json`).
- `figure.py`: what fits a body like that: finding a place on it, cloth
  hung off it, skin that bends with it, hands and gloves.
- `lamplighter.py`: the lamplighter's clothes, head and hair. The skirt of
  the tunic, the belt, the cape and the hat move, so the game makes those
  (`src/gfx/roam/character.rs`).
- `faces.py`: the other people the same figure can be: a woman, an old
  woman and man, a stout man and a youth. How far each of its points moves
  for each, from MakeHuman's own shapes; run it again after `lamplighter.py`.

The colours of clothes and coats are not in the textures: a mask says how
much of each of four slots shows at a point. `Dress::slots`
(`character.rs`) and `HorseLook` (`src/horse.rs`) fill them; the sets there
are to wear are in `src/outfit.rs`.
