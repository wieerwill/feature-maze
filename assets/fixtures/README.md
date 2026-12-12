# Disposable Tiled fixtures

`starter.tmx`, `starter.tsx`, and `starter.png` are original loader and lobby
preview assets. They are not production levels.

`level-schema.tmx` is a small schema and parser test fixture. `level-scroll.tmx`
is the disposable gameplay fixture loaded after both players join. It has a
32-column, 40-row map with south-side starts, northward routes, solid and
character-only traversal objects, and a goal. It uses the licensed derivative
documented in `assets/tilesets/README.md`.

The loader pattern follows the `demo_topdown` example from
`bevy_ecs_tiled` 0.16.0 by Adrien Bon and contributors, distributed under MIT:
https://github.com/adrien-bon/bevy_ecs_tiled/tree/main/examples/demo_topdown.
Production levels remain human-authored under `assets/levels/`.
