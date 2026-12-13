---
id: TASK-74
title: 'TERRAIN-05: Integrate textured terrain definitions with Tiled'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:32:06Z'
updated_date: '2026-12-13T01:28:35Z'
labels:
  - terrain
  - tiled
  - level-design
dependencies: []
modified_files:
  - README.md
  - assets/fixtures/level-schema.tmx
  - assets/levels/level-001.tmx
  - assets/tilesets/terrain/terrain-brush-32.png
  - assets/tilesets/terrain/terrain-brush.tsx
  - justfile
  - src/world.rs
  - src/world/level.rs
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
1. Add a reusable Tiled terrain atlas with a Wang terrain set for every registered TerrainId, retaining each stable terrain_id as tile metadata.
2. Link the terrain tileset from level-001.tmx without changing existing authored layers or gameplay objects.
3. Extract terrain metadata from Ground tiles into LevelDefinition and add a compact technical fixture that verifies round-trip metadata.
4. Document how to use the terrain brush and run Tiled validation plus required Rust checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Generated a single reusable 32px terrain atlas and Tiled corner Wang set from all ten registered terrain sources. Each tile has a stable terrain_id property; level-001.tmx references the tileset at firstgid 105 without changing authored layer data or gameplay objects. LevelDefinition retains terrain IDs and tile coordinates from Ground; untagged legacy tiles remain accepted. The parser fixture paints all ten IDs and verifies their saved coordinates.

Verification: cargo fmt, cargo check, strict clippy, Tiled terrain-tiles-check, and locked release build passed. The terrain fixture test passed and Tiled CLI loaded level-001 with one Wang set, 10 colors, and 10 Wang tiles. Workspace tests: 151 passed; one unrelated pre-existing failure remains at src/world/lifecycle.rs:567 because the test expects level-004.tmx while the loader returns assets/levels/level-004.tmx.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added a generated 10-terrain Wang brush tileset and linked it to level-001.tmx. Ground tile terrain_id values and positions now load into LevelDefinition, with a fixture covering every registered terrain ID. Existing production map contents and collision/traversal behavior are preserved. Formatting, check, strict clippy, Tiled asset/map validation, release build, and the terrain fixture test pass. The workspace suite has one unrelated existing failure: world::lifecycle::tests::entering_complete_resets_the_lifecycle_to_the_first_level expects level-004.tmx while the loader returns assets/levels/level-004.tmx.
<!-- SECTION:FINAL_SUMMARY:END -->
