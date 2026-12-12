# Co-op tileset

## Art brief

- Logical view: 1024x576 pixels at 16:9.
- Map and collision grid: 32x32 world units per tile; player bodies are 32x32 units.
- Pixel density: the licensed 64px atlas is reduced by 2x with nearest-neighbor filtering.
- Palette and lighting: retain the Kenney atlas palette; add no lighting or smoothing.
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

## Existing map and tile workflow

There is no repository-owned tile-processing program, tileset generator,
image-conversion command, or tile-specific `just` recipe. The checked-in
`sokoban-32.png` is already the 32-pixel nearest-neighbor derivative; its
generation command and source image are not part of this repository.

Open the existing editor with `nix develop -c tiled`, or enter `nix develop`
and run `tiled`. Tiled edits the finite orthogonal TMX maps directly. A TMX
references a TSX by a relative path, and the TSX maps tile IDs to regions in a
local PNG. The authored TMX, TSX, and PNG files are the runtime inputs; there is
no additional export or build step for ground tiles.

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
tiles (1024 by 576 world units). The current PNG files under `assets/tiles/`
are not referenced by a TSX or production TMX map, so they are not part of the
existing renderer pipeline yet. Their asset validation and licensing are
tracked separately.

Terrain work should extend the existing Tiled asset and level lifecycle rather
than add a second editor, map parser, or CLI wrapper. The present renderer
handles discrete tileset cells; continuous ground texture rendering is not
implemented by this pipeline and remains a separate terrain feature decision.
