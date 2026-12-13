---
id: TASK-86
title: 'TERRAIN-17: Optimize terrain rendering and verify platform compatibility'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:33:58Z'
updated_date: '2026-12-13T19:17:48Z'
labels:
  - terrain
  - rendering
  - performance
  - wasm
  - testing
dependencies: []
modified_files:
  - README.md
  - src/abilities.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
  - src/world/terrain.rs
  - src/world/terrain_blending.rs
priority: high
ordinal: 85000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Measure and optimize textured terrain rendering to avoid unnecessary GPU memory consumption, draw calls and per-frame processing. Verify the supported native release target and WASM when it is an active project target.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Static terrain is not regenerated every frame.
- [x] #2 Texture handles and materials are reused where appropriate.
- [x] #3 Baseline and textured rendering performance are measured and documented.
- [x] #4 GPU texture memory usage is estimated or measured.
- [x] #5 No significant gameplay performance regression remains unexplained.
- [x] #6 Native rendering is verified.
- [x] #7 WASM is verified when required or explicitly recorded as untested or out of scope.
- [x] #8 All required compilation, linting and automated tests pass.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect the active native/WASM target context and measure the same representative terrain fixture in flat-color and textured modes on the current GPU.
2. Inventory texture sizes, blend-weight images, generated meshes/materials, and per-level reuse; estimate GPU memory and count expected draw resources from actual assets and map dimensions.
3. Apply only optimizations supported by those measurements; add regression tests for any changed caching or generation behavior.
4. Run native rendering verification and the required format, check, strict Clippy, workspace tests, release build, and terrain Tiled check; record WASM scope from requirements.md.
5. Document measurements, platform, commands, limitations, and verify each acceptance criterion before finalizing.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Inventory: all four production maps have no terrain_id paint, but startup currently loads ten 1024x1024 RGBA textures (40 MiB source data) and combines a second 40 MiB texture array. Terrain is present in fixtures only. Estimate current GPU texture allocation at 80 MiB before the map weight image; active terrain-shoreline adds 7.5 MiB of R8 weights and 78 KiB of ground mesh buffers. Native target is Apple M5 Max with Metal. E-14 makes WASM a required platform, so it remains in scope.

Optimization: terrain meshes and blend fields/materials are created during level loading and retained; update systems do not regenerate them each frame. Source texture handles are requested once only when a validated level has painted terrain, and the combined texture array is reused. All four production maps have no terrain_id paint, so they avoid uploading 40 MiB of source textures and the additional 40 MiB array. The terrain-shoreline fixture estimate is 40 MiB source textures + 40 MiB array + 7.5 MiB R8 weights + about 78 KiB mesh data, or about 87.5 MiB excluding GPU alignment and overhead.

Performance evidence: Apple M5 Max, native Metal offscreen comparison at 1280x720 on terrain-shoreline, six terrain meshes, five batches of 120 frames after 30 warmup frames per mode. Flat median 2.014 ms/frame; textured median 2.053 ms/frame (+1.9%). Batch ranges overlap: flat 1.945-2.203 ms, textured 2.016-2.193 ms. This is an offscreen workload measurement, not full-window gameplay or GPU timestamp data.

Verification on 2026-12-13: nix develop -c cargo fmt --all, cargo check --locked, strict workspace Clippy, and cargo test --workspace --locked passed (207 passed, 1 ignored). The ignored offscreen Metal test passed. nix develop -c just release-native passed. nix develop -c just release passed; archive 38,575,507 bytes, 33 files, 125,490,991 extracted bytes. The packaged archive was served at the root and initialized in headless Chrome 158: canvas created, loading status hidden, and WASM, JS, level, shader, and tileset requests returned HTTP 200. nix develop .#assets -c just terrain-tiles-check passed repeatability and Tiled painting for all 10 registered terrains. just context and git diff --check passed.

Limitation: native verification used the actual offscreen Metal renderer; an interactive full-window native playthrough was unavailable in this run. The browser check was a headless packaged-root startup smoke test and did not verify gamepad, fullscreen, audio interaction, two-player play, nested hosting, or itch.io iframe behavior.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Optimized terrain asset residency with lazy texture loading, shared handles and texture arrays, and level-scoped static terrain rendering. Documented fixture memory estimates and measured flat versus textured Metal rendering; the 1.9% median difference fell within overlapping batch ranges. Native formatting, checks, Clippy, tests, release build, Metal offscreen rendering, Tiled terrain generation, WASM release packaging, and a packaged Chrome startup smoke passed. Full-window native and browser input/audio/fullscreen gameplay were not verified in this run.
<!-- SECTION:FINAL_SUMMARY:END -->
