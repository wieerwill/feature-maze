---
id: TASK-76
title: 'TERRAIN-07: Implement continuous world-space ground rendering'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:32:30Z'
updated_date: '2026-12-13T06:18:16Z'
labels:
  - terrain
  - rendering
  - bevy
dependencies: []
modified_files:
  - src/world/terrain_rendering.rs
  - src/world/terrain.rs
  - src/world/lifecycle.rs
  - src/world.rs
  - README.md
priority: high
ordinal: 75000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace plain-color ground rendering with continuous seamless textures sampled in world space. Prevent visible square tile boundaries within uniform terrain regions.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Registered textures replace plain-color ground surfaces.
- [x] #2 Adjacent tiles of identical terrain have no artificial texture seams.
- [x] #3 Textures remain stationary relative to the world while the camera scrolls.
- [x] #4 Texture scale is configurable and consistent.
- [x] #5 Ground rendering does not obscure gameplay entities.
- [x] #6 No rendering entity is created for each individual texture pixel.
- [x] #7 Gameplay collision and traversal behavior remain unchanged.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Build ground quads from validated Tiled GroundTerrain cells, grouped into one mesh per populated TerrainId. Derive mesh positions from centered map coordinates and UVs from fixed world coordinates.
2. Render those meshes with the retained terrain image handles and per-terrain repetition scale, between the Tiled Ground and Decoration layers, with level-owned cleanup.
3. Set the default repeat interval to six logical tiles and test scale, orientation, adjacent-cell UV continuity, entity batching, and unchanged gameplay geometry.
4. Run formatting, check, clippy, focused and workspace tests, locked release build, terrain asset validation, and refresh generated context.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verification evidence: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo build --release --no-default-features --locked, nix develop .#assets -c just terrain-tiles-check, just context, and git diff --check passed. Focused terrain rendering tests passed 3/3: same-terrain neighbors share exact world UV edges, repeat scale and top/bottom orientation are correct, geometry is centered and batched one mesh per terrain, and Tiled level-schema fixture terrain stamps produce all ten meshes. Full workspace tests: 155 passed; one unrelated existing lifecycle path assertion fails because it expects level-004.tmx while runtime returns assets/levels/level-004.tmx. Native app ran with a temporary config pointing to the test-only terrain fixture and reported no map or texture load errors; the existing winit monitor-selection warning appeared. Screenshot capture was attempted but unavailable in this environment (screencapture: could not create image from display), so final visual appearance was not inspected. level-001.tmx and all production levels were left unchanged.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added world-space ground meshes for Tiled Ground cells carrying terrain_id metadata. Each used terrain is batched into one mesh using the retained texture handle; world-derived UVs repeat continuously across tile edges and remain fixed during camera movement. All terrains default to a configurable six-tile repeat period. Terrain mesh z-order sits between the five-layer Tiled Ground and Decoration layers. Tiled fixture and mesh tests pass; the native test-fixture run loaded without map or texture errors. Production maps remain untouched. Limitations: screenshot capture was unavailable, so appearance was not visually inspected; full workspace tests retain one unrelated lifecycle path assertion failure.
<!-- SECTION:FINAL_SUMMARY:END -->
