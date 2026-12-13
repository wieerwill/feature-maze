---
id: TASK-75
title: 'TERRAIN-06: Configure ground texture loading and sampling'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:32:23Z'
updated_date: '2026-12-13T05:54:01Z'
labels:
  - terrain
  - rendering
  - assets
dependencies: []
modified_files:
  - src/world/terrain.rs
  - assets/fixtures/terrain-orientation.png
  - README.md
  - assets/tiles/README.md
priority: high
ordinal: 74000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Configure efficient loading and continuous sampling of seamless ground textures using the actual pinned Bevy version and existing asset architecture.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each required texture is loaded once and reused.
- [x] #2 Repeated texture sampling produces continuous surfaces.
- [x] #3 Texture orientation is correct.
- [x] #4 Texture filtering and color interpretation are appropriate for the supplied assets.
- [x] #5 Missing textures use the defined fallback.
- [x] #6 Texture loading works on the supported rendering backend.
- [x] #7 Any platform-specific limitations are documented.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add one retained Bevy image handle per registered TerrainId, resolving missing source files through the existing grass fallback.
2. Load those PNGs with a per-image repeat sampler, linear filtering, and explicit sRGB interpretation without changing the global nearest sampler used by sprites.
3. Test handle reuse, fallback, sampler, sRGB and source-row orientation using the pinned Bevy 0.20.1 asset loader.
4. Document the native platform and mipmap limits, then run the required Nix, Rust, asset and release checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verification evidence: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo build --release --no-default-features --locked, and nix develop .#assets -c just terrain-tiles-check passed. Focused terrain tests passed 8/8: unique and repeated handles, grass fallback identity, repeat addressing, linear filters, sRGB format, and source row orientation. Task-71 records visual inspection of 2x2 source repeats with no hard horizontal or vertical seams. Native smoke run selected Apple M5 Max Metal and launched the app with its default level preview; no terrain texture loading errors were observed. README documents the native target, unverified other backends, and the PNG loader single-mip limitation. The combined terrain-brush Wang tileset from Task-74 remains referenced by level-001.tmx and passed the asset/Tiled compatibility check. Limitation: textures are configured and loaded but are not yet drawn by gameplay; rendered appearance will be verified with the later terrain rendering task. Full workspace tests: 152 passed; one unrelated existing lifecycle test failed because it expects level-004.tmx while runtime returns assets/levels/level-004.tmx.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added retained shared Bevy image handles for all registered terrains, per-image repeat addressing with linear filtering and sRGB interpretation, and grass fallback for missing texture sources. Added unit coverage for reuse, fallback, sampling configuration, format, and source-row orientation, plus platform and mipmap documentation. Focused tests, check, clippy, locked release build, terrain asset validation, and native Metal startup smoke passed. The full workspace test suite has one unrelated existing lifecycle path assertion failure; in-game terrain drawing remains for the next rendering task.
<!-- SECTION:FINAL_SUMMARY:END -->
