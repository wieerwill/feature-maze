# Co-op tileset

## Art brief

- Logical view: 1024x576 pixels at 16:9.
- Map and collision grid: 32x32 world units per tile; player bodies are 32x32 units.
- Pixel density: the licensed 64px atlas is reduced by 2x with nearest-neighbor filtering.
- Terrain sheets remain at 1024x1024 and are exposed as 32px atlas cells without resampling.
- The supplied ancient-courtyard atlas is exposed as regular 32px cells and stays outside terrain blending.
- The Sokoban atlas retains its Kenney palette; terrain sheets retain their supplied colors and shading without processing.
- Layer order: `Ground`, `Decoration`, `Collision`, `Traversal`, `Gameplay`.
- Camera: fixed 32-tile width and 18-tile view height; the default level is taller so it can scroll north.

`sokoban-32.png` is a 50% nearest-neighbor derivative of
the 64px Kenney Sokoban atlas from
[`bevy_ecs_tiled` 0.16.1](https://github.com/adrien-bon/bevy_ecs_tiled/blob/ac3ab002702c573d03ccbadac8c51f6e25f5a953/assets/demo_topdown/kenney_sokoban-pack/Tilesheet/sokoban_tilesheet.png).
The source atlas is no longer stored in this repository. Its CC0 license is
copied as `LICENSE-CC0.txt` beside the derivative.

`sokoban-32.tsx` intentionally omits the original demo's tile properties. The
co-op game takes collision and traversal rules from its own map object layers.
The production progression maps that use this tileset are under
`assets/levels/`, starting with `level-001.tmx`.

`ancient-courtyard-001.tsx` exposes the supplied 1024x1024 courtyard wall
atlas as a regular 32x32-cell tileset. Every production level loads it next to
the paths and other environment tiles. Paint it on `Decoration` to keep its
hard edges; it is not part of the `Ground Terrain` Wang set and will not blend
with neighboring terrain. Painted tiles are visual only: add matching objects
on `Collision` wherever the wall should block players.

## Existing map and tile workflow

There is no standalone tile-processing executable or image-conversion
pipeline. The checked-in `sokoban-32.png` is already the 32-pixel
nearest-neighbor derivative; its generation command and source image are not
part of this repository. Supplied ground sheets are exposed to Tiled through
generated TSX metadata using the existing `just` command interface:

```sh
nix develop .#assets -c just terrain-tiles
nix develop .#assets -c just terrain-tiles-check
```

The shared mapping is `assets/tiles/terrain-registry.tsv`. Each generated
`assets/tilesets/terrain/terrain-<id>.tsx` keeps the stable semantic ID and
points to the original 1024x1024 PNG as a 32x32 atlas. The generation command
does not create another executable, resample source art, or modify levels. It
also creates separate 256x256 inventory previews with the existing ImageMagick
tool. The full atlas is the Tiled preview. Tiles laid from adjacent source
cells retain the original image continuity; arbitrary cells can have visible
joins.

Open the existing editor with `nix develop -c tiled`, or enter `nix develop`
and run `tiled`. Tiled edits the finite orthogonal TMX maps directly. A TMX
references a TSX by a relative path, and the TSX maps tile IDs to regions in a
local PNG. The authored TMX, TSX, and PNG files are the runtime inputs; there is
no additional export or build step for ground tiles.

Run `nix develop .#assets -c just courtyard-tiles-check` to check the atlas
dimensions, verify every production map's tileset reference and global ID
range, and open the TSX and production maps with Tiled.

`Ground` and `Decoration` are visual tile layers. Their tile IDs do not create
gameplay collision. `Collision`, `Traversal`, and `Gameplay` are separate
object layers parsed by `LevelDefinition::from_tiled_map` in
`src/world/level.rs`. `WorldPlugin` installs `TiledPlugin` and loads the map
with `TilemapAnchor::Center`; the plugin renders the tile layers through its
tilemap integration. The level adapter validates gameplay objects and uses
`centered_world_position` to center and convert their Tiled Y-down positions
to Bevy Y-up world coordinates once. `LevelLifecycle` applies that validated
geometry and spawns the gameplay entities after map dependencies load.

The logical tile size is 32 by 32 Tiled pixels and 32 by 32 world units. Maps
are 32 tiles wide and may vary in height; the logical camera view is 32 by 18
tiles (1024 by 576 world units). The generated terrain TSX files reference the
PNGs under `assets/tiles/`, but no production TMX map uses them yet. The
runtime renderer and production maps remain unchanged by atlas generation.
Asset validation and licensing are tracked separately.

Terrain work should extend the existing Tiled asset and level lifecycle rather
than add a second editor, map parser, or standalone CLI wrapper. The present
renderer handles discrete tileset cells; continuous ground texture rendering
is not implemented by this pipeline and remains a separate terrain feature
decision.
