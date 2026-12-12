# Upstream demo reference assets

The maps, tileset, and shader in this directory are from `bevy_ecs_tiled`
0.16.1, commit `ac3ab002702c573d03ccbadac8c51f6e25f5a953`:
https://github.com/adrien-bon/bevy_ecs_tiled/tree/ac3ab002702c573d03ccbadac8c51f6e25f5a953/assets/demo_topdown

The upstream code and shader use the MIT license (see `LICENSE-MIT`). The
Kenney Sokoban artwork uses CC0; see
`kenney_sokoban-pack/License.txt`.

The original demo maps, tileset, and shader remain reference files. The co-op
game does not load their demo-specific navigation or interaction properties,
and does not include the upstream navigation, picking, interaction, or
highlight modules.

The co-op disposable gameplay fixture uses a 32px nearest-neighbor derivative
of the Kenney atlas. The derivative, co-op tileset, and a copy of the CC0
license are in `assets/tilesets/`.
