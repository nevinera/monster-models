# How the models are laid out

Every model is a binary glTF 2.0 file (`.glb`) that follows the spec, so any glTF tool reads it.
A few conventions on top of the spec carry what a game needs to repaint and reshape a creature.
A tool that doesn't know them still shows the model correctly in its first coloration.

## Units and rest pose

- Meters, +y up, the creature facing +z.
- Each creature is at its size in WanderDelve, before the game draws small ones bigger so they
  read from afar. Its `height` is in the `.json`.
- Bone `i` is node `i`, and the skin lists the bones in node order. Bones keep the game's names.
- Bones rest unturned, each at its place against its parent's. A creature with wings rests with
  them spread straight out. Its idle clip stands it as it's meant to look.
- The `humanoid` family is built on a person's skeleton. Each is one fixed look, in its first
  coloration with every face on the `fixed` material, with no sliders or options, carrying the
  people's clips. The game builds these itself and doesn't read them back.

## Paint

- **A material per area.** An area is a part of the coloring, such as `coat`, `belly`, `eyes`
  or `scales`. A material's extras hold its `area` and its brightest `tone` on the model.
- **Tones in the vertex colors.** `COLOR_0` is a grey: each corner's tone as a share of its
  material's tone, in linear light. A face's color is its material's color times that grey.
- **The `fixed` material** is white. Faces built in a color of their own use it, with their
  color in `COLOR_0`.
- A material's extras can also hold:
  - `marks`: the frame's own marks by area and tone, in the frame's units, which WanderDelve
    repaints them from. To draw a model's marks, read its `WDELVE_skin_marks` instead.
  - `only`: `true` where those marks replace the coloration's own.
  - `plain`: an area to paint the faces in instead, when the coloration patches that area.
  - `lift`: what a near-black iris becomes, `brown` or `yellow`, so the pupil shows.
  - `tint`: shares of the area's color, for faces colored that way rather than by tone. Their
    `COLOR_0` holds the shares instead of a grey.

## Marks

A material with spots, stripes, patches, seams or cracks lists them in its `WDELVE_skin_marks`
extension, which a shader draws at the model's rest position. Its spec, schema and reference
shader are in [extensions/WDELVE_skin_marks](extensions/WDELVE_skin_marks). A viewer without it
shows the marks' colors mixed into the material's own. The viewer here draws them.

## Colorations

- Each coloration is a variant in `KHR_materials_variants`. The first is the materials' own.
- A variant's extras hold the coloration's record and its pattern's `rules`: the colors,
  tones and marks of each area.

## Serpents

A serpent's corners also carry where each would sit with the body laid out straight along its
spine, so its rings and bands follow the body:

- `TEXCOORD_0` is across and along the spine, in meters.
- `TEXCOORD_1` is up from it, in meters, and 0.

## Shading

Normals are the game's: smooth where faces meet at under 60°, hard at sharper edges. The game
can also draw creatures faceted, every face flat; a tool's flat shading shows that look.

## Shapes and options

- Sliders are morph targets named `<slider>_lo` and `<slider>_hi`: the move from the middle
  setting to 0 and to 1. Each mesh names its targets in its extras under `targetNames`.
- An option is a mesh named `<part>|<key>=<value>`, left out of the scene.

## Clips

Each model carries its own clips as glTF animations, sampled 30 times a second.
The `.json`'s `roles` name the clip a game plays for each thing a creature does: `idle`, `walk`,
`run`, `hit`, `death`, `cast`, `battleCry`, `attack` and `bigAttack`.

## Presets

The `.json`'s `presets` hold each creature drawn from the model, by name: its `look`, a range
`[least, most]` for each slider it sets and the values of its options, and the `colorations`
and `patterns` that paint it, as WanderDelve's body files have them
([body.schema.json](https://github.com/wanderdelve/wander_delve/blob/main/schema/body.schema.json)).

## The `.json` beside each model

```json
{
  "name": "wolf",
  "family": "canine",
  "file": "wolf.glb",
  "license": "CC0-1.0",
  "credits": [{"what": "shape, paint and clips", "by": "WanderDelve's creature builder"}],
  "height": 0.84,
  "colorations": ["grey", "timber", "arctic", "black"],
  "roles": {"idle": "Idle_Loop", "walk": "Walk_Loop", "attack": "Bite"},
  "presets": {"wolf": {"look": {"build": [0.4, 0.6]}, "colorations": [], "patterns": {}}},
  "game": {}
}
```

- `height` is in meters.
- `game` holds what WanderDelve needs besides: each slider's plain setting, how sliders move
  the bones (`joints`, in meters), the size of the body's frame (`scale`, feet to a unit of
  it) and how sliders change it, how its frame is painted, its options, and each clip's ground
  speed (`speed`, in units of the frame a second: times `scale` it's feet a second).
