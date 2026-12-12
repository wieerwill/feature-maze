---
id: TASK-12
title: M1-04 - Parse level definitions and presets
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:49Z'
updated_date: '2026-12-12T07:28:39Z'
labels:
  - seed-M1-04
  - priority-P0
  - owner-agent
  - L-07
  - L-09
  - F-01
  - F-05
milestone: m-1
dependencies:
  - TASK-11
  - TASK-10
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/main.rs
  - src/world.rs
  - src/world/level.rs
  - assets/fixtures/level-schema.tmx
  - assets/fixtures/level-schema.tsx
priority: high
type: task
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-04
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-02
Requirement references: L-07, L-09, F-01, F-05

Implementation steps:
- Translate TMX data to typed runtime definition.
- load local dependencies and level registry.
- convert coordinates exactly once.
- parse feature references and initial preset.

Requirement context:
- `L-07` (P0/D): Finite orthogonal TMX, local TSX/PNG, fixed width, variable height, grid-aligned rectangles, relative asset paths.
- `L-09` (P0/D): One coordinate conversion boundary from Tiled Y-down to Bevy Y-up; no double conversion.
- `F-01` (P0/C): Features are predefined by level design, not random. Reproducibility enables puzzle design and testing.
- `F-05` (P0/C): Effects persist until replaced in same category or level end. Next level starts with explicit preset for controls and abilities.

Verification / expected evidence: Coordinate and preset parsing tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Known fixture corners and spawn coordinates match rendered map.
- [x] #2 no absolute paths or duplicate conversion.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add typed level/object/preset-reference structures and a relative-path TMX loader that uses the pinned Tiled parser and resolves local TSX dependencies.
2. Convert Tiled coordinates once at the world-definition boundary, matching the centered map anchor and preserving stable level-scoped object IDs.
3. Add a disposable schema fixture and focused tests for parsing, registry/preset references, object IDs, corners, and spawn positions.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented typed LevelDefinition/LevelObject parsing and relative-path LevelRegistry loading from the pinned Tiled parser. Preserves level-scoped StableObjectIds, typed feature and initial-preset references, object geometry, and centered Tiled-to-world coordinates. Added a 32x18 disposable schema fixture with local TSX/PNG dependencies. Tests cover typed object/reference parsing, known spawn and map-corner coordinates, absolute-path rejection, and duplicate registry IDs. Verified with cargo fmt, cargo check --locked, clippy -D warnings, cargo test --workspace --locked (10 passed), just context, and git diff --check.

Coordinate conversion now calls the pinned TilemapAnchor::Center.as_offset API, then applies the Tiled Y-down flip once. The known-corner/spawn test confirms parser coordinates against the centered renderer convention. Final required verification rerun passes: check, clippy, all 10 workspace tests, context refresh, and diff check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added typed level definitions and level registry loading from finite TMX paths with local TSX dependencies. Parsed level-scoped object IDs, classes, geometry, feature IDs, and initial preset IDs. Coordinate conversion uses the pinned TilemapAnchor::Center offset and flips Tiled Y once; fixture tests cover both corner bounds and both spawn coordinates. Absolute paths and duplicate level IDs are rejected. Formatting, check, clippy, all 10 workspace tests, context refresh, and diff check pass. Full schema validation remains in TASK-13; no production maps changed.
<!-- SECTION:FINAL_SUMMARY:END -->
