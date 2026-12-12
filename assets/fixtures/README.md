# Disposable Tiled fixtures

`first-level.tmx` is the default playable map, shown in the lobby and loaded
for gameplay after both players join. It is the starting point for future map
work. The 32-column, 40-row map has south-side starts, northward routes, solid
and character-only traversal objects, and a goal. It uses the licensed
derivative documented in `assets/tilesets/README.md`.

`level-scroll.tmx` is kept for fixture-based camera and collision tests.

`level-schema.tmx` and `level-schema.tsx` are retained only for schema and
parser tests. The tileset references `starter.png`, which remains as its test
image.

The loader pattern follows the `demo_topdown` example from
`bevy_ecs_tiled` 0.16.0 by Adrien Bon and contributors, distributed under MIT:
https://github.com/adrien-bon/bevy_ecs_tiled/tree/main/examples/demo_topdown.
Production levels remain human-authored under `assets/levels/`.
