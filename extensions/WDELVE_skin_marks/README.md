# WDELVE_skin_marks

## Contributors

- Eric Mueller, WanderDelve

## Status

Vendor extension, complete. Its prefix isn't registered with Khronos yet.

## Dependencies

Written against the glTF 2.0 spec.

## Overview

A creature's spots, stripes, patches, seams and cracks are drawn by its shader, not painted into
a texture. Each mark is a pattern at the model's rest position, so it stays on the body as it
moves, at any size, without seams or a texture to load.

This extension lists, on a material, the marks drawn over its faces: each one's pattern, color,
size and settings. A viewer that draws them gets the creature as the game shows it. A viewer
that doesn't still shows it well: the material's `baseColorFactor` has the marks' colors mixed
in by how much they cover, and the extension keeps the color under them in `base`.

The patterns are pseudorandom, so two implementations draw the same kind of mark, at the same
size and coverage, but not each spot in the same place. [`marks.glsl`](marks.glsl) is the
reference implementation, in GLSL ES 3.00. It's what WanderDelve's own shader draws.

A model using it lists it in `extensionsUsed`, never in `extensionsRequired`.

## Extending materials

```json
{
  "materials": [
    {
      "name": "coat",
      "pbrMetallicRoughness": {"baseColorFactor": [0.31, 0.25, 0.15, 1.0]},
      "extensions": {
        "WDELVE_skin_marks": {
          "base": [0.434, 0.352, 0.216],
          "marks": [
            {"style": "stripes-tiger", "color": [0.013, 0.010, 0.007], "scale": 0.084, "a": 0.4, "b": 10.2, "seed": 18}
          ]
        }
      }
    }
  ]
}
```

| Property | Type | Description |
| --- | --- | --- |
| `base` | number[3] | The material's color under its marks, linear RGB. Use it in place of `baseColorFactor`'s RGB when drawing the marks. |
| `marks` | object[] | The marks, drawn in order, each over the last. WanderDelve draws at most two. |

Each mark:

| Property | Type | Description |
| --- | --- | --- |
| `style` | string | The pattern, from the list below. |
| `color` | number[3] | The mark's color, linear RGB. |
| `scale` | number | The pattern's size, in meters: about a spot's spacing, or a stripe's period. |
| `a` | number | The style's first setting, from 0 to 32: mostly its coverage or width. |
| `b` | number | The style's second setting, from 0 to 32: for stripes, its way and breaks. |
| `seed` | number | A whole number that moves the pattern. A game drawing many of one creature adds a number of its own per creature, so each wears it differently. |

The schema is [`schema/material.WDELVE_skin_marks.schema.json`](schema/material.WDELVE_skin_marks.schema.json).

### Styles

| Style | What it draws | `a` | `b` |
| --- | --- | --- | --- |
| `spots-round` | Round spots | Share of cells with a spot | |
| `spots-rosette` | Broken dark rings round tinted middles | Share of cells with a spot | |
| `spots-dapple` | Soft pale spots of many sizes | Share of cells with a spot | |
| `spots-reticulated` | Patches packed close, parted by narrow lines | | |
| `patches-piebald` | Large irregular patches | Coverage | |
| `patches-mottled` | Fine mottling | Coverage | |
| `patches-splash` | Patches sweeping down the sides | Coverage | |
| `stripes-tiger` | Warped bands, thick and thin, forking, thinning toward the belly | Width | Way and breaks |
| `stripes-mackerel` | Fine close stripes, gently waving | Width | Way and breaks |
| `stripes-bands` | Straight bands | Width | Way and breaks |
| `stripes-brindle` | Many fine faint streaks | Width | Way and breaks |
| `stripes-dorsal` | One stripe down the middle of the back | Width | |
| `stripes-angular` | Bands of sharp chevrons in straight-edged pieces | Width | Way and breaks |
| `stripes-tattoo` | One of eight tattoo motifs, picked by the seed | Width, plus 2 for each tenth of creatures wearing only a few patches | Way and breaks |
| `seams` | Skin sewn from pieces, with stitches across the seams | Width | |
| `cracks` | Skin split along warped edges, shining by themselves | Width | Share of edges left whole |

For stripes, `b`'s tens are the way they run: 0 along the body, 1 up it, 2 slanting. Its units
are the share of bands broken off, from 0 to 1. So `10.2` runs up the body with a fifth broken.

## Drawing them

For each fragment:

1. Find its pattern point `p`, in meters. It's the corner's `POSITION` in the rest pose, before
   morph targets and skinning. A serpent's corners have `TEXCOORD_0` and `TEXCOORD_1` too, its
   body laid out straight: then `p` is (`TEXCOORD_0.x`, `TEXCOORD_1.x`, `TEXCOORD_0.y`).
2. Find `up`, the y of its rest normal, normalized.
3. Start from `base` times the vertex color, as glTF multiplies `baseColorFactor` by `COLOR_0`.
4. For each mark, mix its `color` over that by `skin_mark(p, scale, style, a, b, seed, up)` from
   `marks.glsl`, which gives 0 to 1. Where the pattern is smaller than a pixel, it gives the
   mark's average cover instead, so it doesn't shimmer.
5. Light the result as usual.
6. Cracks shine by themselves: after lighting, mix `color * 1.6` over the lit color by the same
   amount.

Style numbers in `marks.glsl` follow the table above, from 1 for `spots-round` to 16 for
`cracks`. `skin_mark_style(name)` in the viewer turns a name into its number.

## Known implementations

- WanderDelve, in its character shader.
- This repo's viewer, [`index.html`](../../index.html), which draws them with `marks.glsl` in
  three.js.

## License

This spec, its schema and `marks.glsl` are CC0: no rights reserved.
