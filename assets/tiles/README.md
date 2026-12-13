# Ground texture asset validation

The ten supplied textures are stored unchanged in this directory. Generated Tiled tilesets reference these high-resolution source images directly; production maps do not yet use them.

## Inventory

ImageMagick decoded all ten as 1024x1024, 8-bit PNG in sRGB. Nine use RGB channels. `clear-shallow-water-001.png` has an RGBA channel layout, but every pixel is opaque.

| File | Channels | Use and repeat inspection | SHA-256 |
|---|---|---|---|
| `bog-mud-001.png` | RGB | Dark bog ground; no hard join visible in the 2x2 horizontal and vertical repeat. | `dba51b6fa3b926c42155456d34e15efc271637b847ca263eb7bf21fb96c0669b` |
| `brown-leaf-litter-001.png` | RGB | Leaf litter ground; no hard join, though the tile motif repeats visibly at this scale. | `30463338f842d15fd1b7647ad6dc7338894c532b5fd4a16fb305c11475d6fad4` |
| `clear-shallow-water-001.png` | RGBA, opaque | Water surface; no hard join, but the painterly water pattern repeats visibly. | `6076c3535727be9906f4a383af096dd4e456cf7eb912650f2c991d19c1d2b55b` |
| `clover-ground-001.png` | RGB | Clover ground; no hard join, though the tile motif repeats visibly at this scale. | `ecbed165311f3859fb0199c64d703c7e6665d66afe59f3a9171ca42e93189e32` |
| `damp-emerald-lichen-001.png` | RGB | Lichen and moss ground; no hard join, though the tile motif repeats visibly at this scale. | `5b19dca1a1044f2f7f04b263f7e025e2ade633232a9e3a04cbf0ac5e006eb422` |
| `grass-to-dirt-001.png` | RGB | Ground transition image, not a uniform base texture; no hard join in either direction. | `737d5e16c30c04ca392c7c91852d144f502b1646f1ec3720f782d751188d1028` |
| `loamy-garden-earth-001.png` | RGB | Loamy ground; no hard join, though the tile motif repeats visibly at this scale. | `d7927dccc16ba94afc26da3711bb2c05dcfe2d4e55fc0ffa42a5157c0ee1397c` |
| `mossy-bog-mat-001.png` | RGB | Mossy wetland ground; no hard join, though the tile motif repeats visibly at this scale. | `49a7e060e04b7780998a5d050649c3fd41ee031343c1a6d3ea78615935834c07` |
| `mossy-meadow-grass-001.png` | RGB | Meadow grass; no hard join, though the tile motif repeats visibly at this scale. | `19704a48c0dc75d1b03d9303a77330024273490e795ef9dae3a6200a843f8270` |
| `shadowed-grass-001.png` | RGB | Dark grass; no hard join, though the tile motif repeats visibly at this scale. | `6b7e7eb7810bbf6d9be90ba746835655e57b4e31721c8add1d06c1abeff38d17` |

Horizontal and vertical joins were inspected from temporary 2x2 repeats outside the repository. No texture showed a visible hard seam. Repeated broad shapes remain noticeable, so large continuous surfaces will need scale or patch variation to avoid an obvious repeated pattern.

## Source and distribution

All ten names appear in Free Game Assets' [Painterly Fantasy Textures catalog](https://www.freegameassets.com/painterly-fantasy-textures): `Bog Mud`, `Clear Shallow Water`, `Loamy Garden Earth`, and `Mossy Bog Mat` on [page 1](https://www.freegameassets.com/painterly-fantasy-textures); `Clover Ground`, `Mossy Meadow Grass`, `Shadowed Grass`, and `Brown Leaf Litter` on [page 2](https://www.freegameassets.com/painterly-fantasy-textures?page=2); `Damp Emerald Lichen` on [page 3](https://www.freegameassets.com/painterly-fantasy-textures?page=3); and `Grass To Dirt` on [page 5](https://www.freegameassets.com/painterly-fantasy-textures?page=5). The collection labels its textures as CC0. The site's [terms](https://www.freegameassets.com/legal/terms) state that each downloadable asset's displayed license governs use.

The collection listing does not expose a per-file license artifact or specify a CC0 version. The site's CC0 collection label is recorded as the available license evidence; the precise per-file legal text/version remains unresolved. No required attribution text is displayed. This project retains the source link for traceability.

## Tiled ground atlases

Each 1024x1024 source image is registered in `terrain-registry.tsv` by its stable semantic ID. The generated TSX treats each source as a 32-column atlas of 32x32 cells (1024 tile IDs), matching the existing map grid. It does not resample or rewrite the high-resolution PNGs. Tiled shows the source atlas, and the generator creates separate 256x256 inventory previews under `assets/tilesets/terrain/previews/`.

Generate or verify the editor metadata from the repository root:

```sh
nix develop .#assets -c just terrain-tiles
nix develop .#assets -c just terrain-tiles-check
```

The TSX files are written to `assets/tilesets/terrain/` and contain the matching `terrain_id` property. A contiguous placement of atlas cells preserves the source image layout; arbitrary isolated cells are not guaranteed to join seamlessly. The previews are not used at runtime. The individual per-terrain TSX atlases are not referenced by production levels; the combined `terrain-brush.tsx` uses its own sheet of 32x32 source crops and is linked by `assets/levels/level-001.tmx` for Tiled terrain painting.

## Suitability

The textures are valid and visually depict the intended woodland, soil, wetland, leaf-litter, water, and transition surfaces. They are painterly and high-detail at 1024x1024, while the existing world art is a 32-pixel nearest-neighbor Kenney atlas. This style and scale mismatch makes them unsuitable as visual drop-ins without a later scale/filter/blend review. The assets are not used in production maps by this validation task.

The visual registry is a Bevy `Resource` in `src/world/terrain.rs`, separate from `model::TerrainKind`, which controls character traversal. Stable identifiers, asset paths, repeat scale, brightness, transition width, and compatible secondary terrains live in `TerrainTextureRegistry`. It defaults to `grass` as the fallback. Add a visual terrain in this registry without changing collision or movement systems.

## Automated check

Run the inventory and PNG metadata check in the existing Nix assets shell:

```sh
nix develop .#assets -c bash ai/scripts/validate-terrain-assets.sh
```

The check verifies the exact ten filenames and fully decodes each PNG while checking dimensions, bit depth, color space, channel layout, and opacity. The 2x2 seam and art-direction review is visual and is not claimed by the automated check.

Registry validation and tests run with the normal Rust workflow in `nix develop`; missing files and unknown identifiers report the requested terrain, path or valid IDs, and the fallback used.

Run the focused automated checks with `nix develop -c cargo test world::terrain::tests`. For a startup smoke check, run `nix develop -c cargo run` and confirm the console has no `Terrain texture registry` warnings with the supplied assets present. This registry task does not change current map rendering.
