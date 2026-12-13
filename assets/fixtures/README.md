# Disposable Tiled fixtures

`level-schema.tmx` and `level-schema.tsx` are retained only for schema and
parser tests. The tileset references `starter.png`, which remains as its test
image. The schema fixture includes a blue destructible stone (object ID 15).
The production map `../levels/level-001.tmx` contains a red stone (object ID 42).
`level-schema.tmx` sets `time_limit_seconds` to 90 for parser coverage; `invalid/invalid-time-limit.tmx` uses an invalid value of 0.
Malformed map fixtures are under `invalid/`.

`terrain-junctions.tmx` is a disposable 32-tile-wide visual fixture for terrain
blending tests. It includes a diagonal boundary, a four-terrain crossing, a
three-terrain corner, an isolated patch, a concave notch, and a seam crossing
a virtual 16-tile chunk boundary. It is not a production level.

The loader pattern follows the `demo_topdown` example from
`bevy_ecs_tiled` 0.16.0 by Adrien Bon and contributors, distributed under MIT:
https://github.com/adrien-bon/bevy_ecs_tiled/tree/main/examples/demo_topdown.
