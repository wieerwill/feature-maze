---
id: TASK-74
title: 'TERRAIN-05: Integrate textured terrain definitions with Tiled'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:32:06Z'
updated_date: '2026-12-13T06:51:15Z'
labels:
  - terrain
  - tiled
  - level-design
dependencies: []
modified_files:
  - README.md
  - justfile
  - assets/tilesets/terrain/terrain-brush.tsx
  - ai/scripts/verify-tiled-terrain.js
priority: high
ordinal: 73000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Allow human level designers to paint semantic terrain types using the existing Tiled workflow without changing Rust code. Preserve all existing gameplay properties and production maps.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Level designers can select and paint registered terrain types in Tiled.
- [x] #2 Terrain identifiers survive saving and loading a map.
- [x] #3 Existing maps remain loadable.
- [x] #4 Painting a different visual terrain requires no Rust changes.
- [x] #5 Existing collision and character traversal properties remain unchanged.
- [x] #6 Human-authored production maps are not overwritten.
- [x] #7 A technical fixture verifies the terrain metadata contract.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Give the combined Wang set and each terrain color a valid swatch tile so Tiled displays an identifiable, selectable terrain palette.
2. Keep the existing level-001 external tileset reference and verify Tiled resolves the set and all ten registered terrain IDs from the map.
3. Clarify the Tiled workflow in the README without editing production map content.
4. Regenerate/check terrain assets and verify the exported tileset and map with Tiled.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Generated a single reusable 32px terrain atlas and Tiled corner Wang set from all ten registered terrain sources. Each tile has a stable terrain_id property; level-001.tmx references the tileset at firstgid 105 without changing authored layer data or gameplay objects. LevelDefinition retains terrain IDs and tile coordinates from Ground; untagged legacy tiles remain accepted. The parser fixture paints all ten IDs and verifies their saved coordinates.

Verification: cargo fmt, cargo check, strict clippy, Tiled terrain-tiles-check, and locked release build passed. The terrain fixture test passed and Tiled CLI loaded level-001 with one Wang set, 10 colors, and 10 Wang tiles. Workspace tests: 151 passed; one unrelated pre-existing failure remains at src/world/lifecycle.rs:567 because the test expects level-004.tmx while the loader returns assets/levels/level-004.tmx.

Tiled usability correction: renamed the combined Wang set to Ground Terrain and assigned the set and each terrain color a valid swatch tile. Updated the Tiled quickstart and added ai/scripts/verify-tiled-terrain.js. `nix develop .#assets -c just terrain-tiles-check` passed generation repeatability, Tiled map/tileset loading, and actual Tiled Wang painting of all 10 registry terrains on generated unsaved layers; every result retained its expected terrain_id. `cargo fmt --all`, `cargo check`, strict clippy, and all 10 world::level tests passed. `just context` and git diff --check passed. No production maps were modified. The workspace suite remains at 160 passed, 1 unrelated failure in world::lifecycle::tests::entering_complete_resets_the_lifecycle_to_the_first_level, expecting level-004.tmx but receiving assets/levels/level-004.tmx.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Made the generated terrain set clear and paintable from level-001.tmx in Tiled. The Ground Terrain Wang set and each registered terrain now have real swatch icons. A Tiled scripting test loads the production map and paints all 10 terrain IDs through the Wang painter on generated unsaved layers, confirming each resulting tile keeps its terrain_id; no human-authored map is modified. Tiled validation, focused parser tests, formatting, check, strict clippy, context refresh, and diff check passed. The full workspace suite retains one unrelated lifecycle path assertion failure.
<!-- SECTION:FINAL_SUMMARY:END -->
