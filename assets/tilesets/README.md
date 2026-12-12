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
