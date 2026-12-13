---
id: TASK-85
title: 'TERRAIN-16: Extend terrain previews and rendering diagnostics'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:33:51Z'
updated_date: '2026-12-13T11:54:06Z'
labels:
  - terrain
  - tiles
  - debug
  - tooling
dependencies: []
modified_files:
  - src/debug.rs
  - src/world/terrain_blending.rs
  - assets/shaders/terrain_blend.wesl
  - justfile
  - README.md
priority: medium
ordinal: 84000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Provide practical terrain preview and diagnostic functionality through the existing tiles program and game debug tools. Allow developers to inspect terrain identifiers, transition masks and rendering parameters.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Developers can inspect semantic terrain identifiers.
- [x] #2 Terrain blend masks or weights can be visualized.
- [x] #3 Representative terrain combinations can be previewed.
- [x] #4 Texture scale and transition strength can be evaluated.
- [x] #5 Plain-color and textured rendering can be compared.
- [x] #6 No separate preview application is introduced.
- [x] #7 Release gameplay is not affected by disabled diagnostics.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reuse the existing terrain-junction and shoreline fixtures plus the current Tiled brush; do not touch production maps or add a preview application.
2. Add a debug-only fixture-map selector so the existing game can load representative terrain maps for inspection.
3. Add F4 diagnostic views for textured terrain, semantic IDs, one selected blend-weight channel, and flat semantic colors; use F5 to select the weight channel. Keep Textured as the default and omit controls/systems in release builds.
4. Test view cycling, weight-channel selection, default rendering, and fixture path validation; document hotkeys, fixture commands, registry values, and the numeric brief (1024x576, 32-unit tiles, ten semantic colors, existing layer order).
5. Run formatting, check, strict clippy, focused/workspace tests, locked release build, existing Tiled terrain checks, context refresh, and git diff validation.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
F4 cycles textured, semantic ID, selected weight, and flat-color views. F5 cycles the selected terrain layer and logs its stable TerrainId. The shader palette follows the ten TerrainId layers and the Tiled Wang swatch colors. View state defaults to Textured; controls and material update systems are compiled only in debug builds.

FEATURE_LABYRINTH_LEVEL is restricted to existing .tmx files under assets/fixtures. The just terrain-preview recipe selects level-schema.tmx, which exercises all terrain IDs. Existing junction and shoreline fixtures remain available in Tiled. No production maps, separate preview application, Nix dependency, or release gameplay code was added. README documents commands, hotkeys, parameter locations, and the 1024x576 / 32-unit visual brief.

Verification passed: cargo fmt --all; cargo check; cargo clippy --workspace --all-targets --all-features -- -D warnings; focused diagnostic and fixture tests (4/4); cargo test --workspace (191/191); cargo build --release --no-default-features --locked; nix develop .#assets -c just terrain-tiles-check; just context; git diff --check. The terrain check emitted the known nonfatal Tiled shutdown notice about two loaded tilesets. The preview launcher selected the fixture on native Metal; the run remained in the lobby and was stopped before interactive gameplay, so visual comparison remains for Task 88 review. Startup also emitted the existing monitor-selection and gamepad UUID mapping warnings.

Initial focused compilation errors were fixed: cannot move out of asset_path because it is borrowed, and cannot borrow material as mutable without a mutable binding. The focused tests passed after correction.

Clarification: the shader remains shared with release builds, but its diagnostic mode is initialized to zero and preserves the existing textured output; debug input controls and material-update systems are compiled out. Initial compile errors were exactly: `error[E0505]: cannot move out of asset_path because it is borrowed` and `error[E0596]: cannot borrow material as mutable, as it is not declared as mutable`; both were fixed before the passing runs.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added debug-only terrain inspection views and a fixture preview command using the existing game and Tiled maps. Developers can inspect semantic terrain IDs and selected blend weights, compare textured terrain with flat palette colors, and tune existing repeat and transition settings using disposable fixtures. All acceptance criteria passed; full interactive visual review remains at the Task 88 gate.
<!-- SECTION:FINAL_SUMMARY:END -->
