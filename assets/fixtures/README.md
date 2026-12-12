# Disposable Tiled fixtures

`level-001.tmx` is the default playable map, shown in the lobby and loaded for
gameplay after both players join. The additional numbered fixtures are
`level-002.tmx`, `level-003.tmx`, and `level-004.tmx`. Together, these maps use
stable `level_id` values 8 through 11 and the shared `intro_default` preset.
Only `level-001.tmx` is currently loaded by the game; level progression is a
later feature. The first map has south-side starts, northward routes, solid
and character-only traversal objects, a trap, and a goal. All maps use the
licensed derivative documented in `assets/tilesets/README.md`.

`level-schema.tmx` and `level-schema.tsx` are retained only for schema and
parser tests. The tileset references `starter.png`, which remains as its test
image.

The loader pattern follows the `demo_topdown` example from
`bevy_ecs_tiled` 0.16.0 by Adrien Bon and contributors, distributed under MIT:
https://github.com/adrien-bon/bevy_ecs_tiled/tree/main/examples/demo_topdown.
Production levels remain human-authored under `assets/levels/` and use the
same numbered naming convention, starting after these fixtures at
`level-005.tmx`.
