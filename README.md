# Monster models

Animals and monsters as plain glTF 2.0 models, free for anyone to use for anything. They're
the creatures of [WanderDelve](https://github.com/wanderdelve/wander_delve), and this is where
they're made from.

- 180 creatures in 21 families, low-poly and flat-colored, each rigged with its own clips.
- Each comes in several colorations, as glTF material variants, but those of the `humanoid`
  family: goblins, trolls, the undead and the rest built on a person's skeleton. Each of those
  is one fixed look in its first coloration, carrying the people's clips.
- Units are meters, +y up, facing +z, each creature at its size in the game: a 0.15 m
  squirrel, a 0.84 m wolf, a 4.4 m dragon.
- All of it is CC0: no rights reserved. See [LICENSE](LICENSE) and [CREDITS.md](CREDITS.md).

## Looking at them

Open the viewer at <https://nevinera.github.io/monster-models/>, or serve this folder and open
`index.html`:

```sh
python3 -m http.server
```

It needs a server, since it reads `manifest.json`. Pick a coloration and a clip at the top.

## What's here

- `manifest.json` lists every model, with its family, its files and its colorations.
- `models/<family>/<body>.glb` is the model, and `models/<family>/<body>.json` beside it holds
  what glTF has no place for. [FORMAT.md](FORMAT.md) says how both are laid out.
- `index.html` is the viewer.

Any tool that reads glTF opens the models: Blender, three.js, Babylon.js, Godot and others.
Tools that know `KHR_materials_variants` switch colorations.

## Changing them

The models are the authority. Edit one in any tool, keeping the conventions in
[FORMAT.md](FORMAT.md), and the game's import reads it back. WanderDelve builds its packages
from these files with `wanderdelve-render import <this folder> --out <assets folder>`. The import
leaves out the `humanoid` family: the game builds those on its people's bodies, which live in
[character-models](https://github.com/nevinera/character-models).
