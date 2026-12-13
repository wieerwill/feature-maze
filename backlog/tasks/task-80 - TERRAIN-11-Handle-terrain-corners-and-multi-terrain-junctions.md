---
id: TASK-80
title: 'TERRAIN-11: Handle terrain corners and multi-terrain junctions'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:33:11Z'
updated_date: '2026-12-13T09:17:53Z'
labels:
  - terrain
  - rendering
  - blending
  - testing
dependencies: []
modified_files:
  - assets/fixtures/README.md
  - assets/fixtures/terrain-junctions.tmx
  - justfile
  - src/world/terrain_blending.rs
priority: high
ordinal: 79000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ensure terrain blending remains visually continuous at corners, diagonal boundaries, isolated patches and junctions involving multiple terrain types.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Convex and concave terrain corners contain no unintended square artifacts.
- [x] #2 Diagonal boundaries blend continuously.
- [x] #3 Three-terrain and four-terrain junctions contain no visible gaps.
- [x] #4 Small isolated terrain patches remain visible.
- [x] #5 Rendering chunk boundaries are visually continuous.
- [x] #6 Map boundaries are handled safely.
- [x] #7 A technical fixture and automated tests cover representative junctions.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect the existing global terrain blend field and map-edge sampling, then identify the current corner and junction coverage.
2. Add a disposable 32-tile-wide Tiled fixture with diagonal boundaries, convex/concave shapes, three/four-terrain junctions, and an isolated patch; leave production maps untouched.
3. Load that fixture in automated tests and verify normalized continuous weights, visible patch centers, safe map-edge samples, and continuity at a representative rendering chunk boundary.
4. Change the blend algorithm only if the fixture exposes a real corner or junction artifact; keep collision and traversal definitions unchanged.
5. Run formatting, check, strict clippy, focused/workspace tests, release build, terrain fixture checks, and refresh context.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added assets/fixtures/terrain-junctions.tmx with diagonal terrain, convex and concave contours, three- and four-terrain crossings, a one-tile isolated patch, and a virtual 16-tile seam. The fixture loads through the level parser and Tiled CLI. The runtime keeps one global weight field, so the virtual seam does not create separate chunk-local noise.

The fixture exposed a negative-coordinate noise discontinuity: Vector::fract was not a safe basis for floor-cell interpolation across the map origin. Value noise now derives its fraction as position minus floor(position), preserving continuity for negative world coordinates. No production maps or collision/traversal geometry changed.

Acceptance evidence: (1) corner tests sample convex and concave fixture corners and verify normalized weights with per-terrain changes below 0.08 across 0.25-pixel offsets; (2) diagonal fixture samples both contributing terrains and checks continuity; (3) the three-way and four-way crossings each retain their terrain contributions, and every encoded fixture pixel has normalized nonzero weights; (4) the isolated moss patch has full weight at its center; (5) samples remain continuous at the virtual 16-tile seam; (6) an outside-map sample equals the clamped map-corner sample; (7) terrain-junctions.tmx is loaded by the Rust tests and assets-shell Tiled check.

Verification: cargo fmt --all, cargo check, strict clippy, focused terrain tests 16/16, locked release build, assets-shell terrain check, just context, and git diff --check passed. cargo test --workspace: 174 passed, with one pre-existing unrelated failure in world::lifecycle::tests::entering_complete_resets_the_lifecycle_to_the_first_level (assets/levels/level-004.tmx vs level-004.tmx).,
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added a disposable Tiled junction fixture and automated coverage for diagonals, convex/concave corners, three/four-terrain crossings, isolated patches, map bounds, and a virtual chunk seam. Fixed negative-coordinate value-noise interpolation to remove a visible weight discontinuity. Focused tests (16/16), check, strict clippy, release build, Tiled terrain check, and context refresh passed; workspace tests have one unrelated pre-existing level-path assertion failure.
<!-- SECTION:FINAL_SUMMARY:END -->
