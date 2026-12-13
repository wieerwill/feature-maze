---
id: TASK-83
title: 'TERRAIN-14: Implement natural water and shoreline transitions'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:33:38Z'
updated_date: '2026-12-13T11:01:19Z'
labels:
  - terrain
  - rendering
  - water
  - environment
dependencies: []
modified_files:
  - README.md
  - src/world/terrain.rs
  - src/world/terrain_blending.rs
  - assets/fixtures/terrain-shoreline.tmx
priority: medium
ordinal: 82000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Create convincing visual transitions between shallow water, bog mud, mossy bog surfaces and surrounding woodland vegetation. Keep visual shoreline effects independent of gameplay traversal boundaries.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Water boundaries appear organic rather than rectangular.
- [x] #2 Mud and vegetation blend naturally into shoreline regions.
- [x] #3 Water remains visually distinguishable from ordinary ground.
- [x] #4 Shoreline blend parameters are configurable.
- [x] #5 Existing collision and traversal rules remain unchanged.
- [x] #6 No unrelated water animation or fluid simulation is introduced.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Give Water, Mud, and Bog distinct shoreline transition widths through the existing configurable terrain registry.
2. Reuse the current world-space edge noise and Bog-to-Lichen profile for irregular wetland edges and vegetation overlap.
3. Add a test-only Tiled shoreline fixture with shallow water, exposed mud, mossy bog, woodland, and representative collision/traversal objects.
4. Add focused tests for texture mappings, supported neighboring terrain pairs, shoreline width configuration, organic water-edge weights, readable water interiors, vegetation overlap, and unchanged gameplay geometry.
5. Document the fixture and tuning fields; run format, check, clippy, focused and workspace tests, release build, terrain check, context refresh, and diff checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Configured Water, Mud, and Bog shoreline widths as 0.45, 0.6, and 0.55 tiles. Existing coarse/fine world-space edge noise and the Bog-to-Lichen profile supply irregular banks and wetland vegetation; the underlying terrain textures are the registered shallow-water, bog-mud, and mossy-bog assets.

Added the test-only 32x24 terrain-shoreline.tmx fixture with a broad shallow-water basin, Mud and Bog banks, woodland cells, one Solid, and one WitchOnly traversal region. Focused tests (3/3) loaded this fixture, verified normalized and continuous Water/Mud/Bog edges, varying edge weights, full-weight water interior, Bog-to-Lichen overlap, configurable pair widths, and unchanged collision/traversal geometry. Full workspace tests passed (185/185). cargo fmt --all, cargo check, strict clippy, locked release build, just terrain-tiles-check, just context, and git diff --check passed.

Limitations: the native GPU shoreline appearance was not captured in this headless host; the automated terrain-weight fixture exercises the visual blend field without claiming native rendering verification. The asset check emitted the existing nonfatal warning `TilesetManager: There are still 2 tilesets loaded at exit!`. The first fixture-generator attempt returned `SyntaxError: f-string expression part cannot include a backslash`; the CSV rows were prebuilt and the corrected fixture loaded successfully.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added configurable Water, Mud, and Bog blend widths and a Tiled shoreline test fixture. The existing stable edge noise and Bog-to-Lichen profile create irregular wetland edges while collision and traversal geometry remain unchanged.

Focused shoreline tests (3/3), all 185 workspace tests, format, check, strict clippy, locked release build, terrain asset check, context refresh, and diff check passed. The fixture verifies full-weight water, Water/Mud/Bog blends, shoreline variation, vegetation overlap, and unchanged gameplay geometry. Native GPU appearance remains unverified on this headless host.
<!-- SECTION:FINAL_SUMMARY:END -->
