---
id: TASK-50
title: M3-02 - Register and load production level
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:11:25Z'
updated_date: '2026-12-12T20:29:34Z'
labels:
  - seed-M3-02
  - priority-P0
  - owner-agent
  - L-07
  - L-08
  - L-09
  - F-05
milestone: m-3
dependencies:
  - TASK-49
  - TASK-48
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 49000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M3-02
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M3-02
Requirement references: L-07, L-08, L-09, F-05

Implementation steps:
- Register actual human map and preset.
- run real loader and validation.
- report map defects to designers rather than editing their layout.

Requirement context:
- `L-07` (P0/D): Finite orthogonal TMX, local TSX/PNG, fixed width, variable height, grid-aligned rectangles, relative asset paths.
- `L-08` (P0/D): Validate schema, stable IDs, bounds, spawn count, feature references, trigger area and goal capacity; errors identify map and object.
- `L-09` (P0/D): One coordinate conversion boundary from Tiled Y-down to Bevy Y-up; no double conversion.
- `F-05` (P0/C): Effects persist until replaced in same category or level end. Next level starts with explicit preset for controls and abilities.

Verification / expected evidence: Native run and validation output.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Production map loads without fixture fallback.
- [x] #2 correct spawns, bounds and feature references.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect the default production asset path, startup preset, and validation entry point.
2. Load level-001 through the real level-definition validator and confirm all production maps, spawns, bounds, goals, barriers, checkpoints, and feature references.
3. Run the native game from the default startup path and check for map or asset load failures.
4. Record evidence and close the task through the Backlog CLI; make only a focused fix if verification finds a defect.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Started after TASK-49. TASK-49 promotes the existing numbered maps and points the default loader at assets/levels/level-001.tmx; this task verifies production registration, runtime startup and validation against that source.

Verification: default_gameplay_level_points_at_level_001 confirms the runtime default asset is levels/level-001.tmx. numbered_production_maps_validate_with_unique_ids validates all four production maps; level_001_has_safe_spawns_goal_checkpoint_and_reversed_gates covers starts, bounds, checkpoint, barriers and feature references. The full workspace suite passed (140 tests), and the native cargo run started with no TMX, TSX, tileset or map-validation errors. Tiled also parsed all four maps. The run logged a window-monitor selection warning in this environment; this is unrelated to production asset loading. No map layout defects were found and no Task-50 code edits were needed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Verified production registration and loading after Task-49: the default points to assets/levels/level-001.tmx; all four production maps validate, with level-001 starts, bounds and feature objects covered by tests. The native app launched without map or asset load errors. The full 140-test workspace suite and Tiled parsing passed. No code change was needed for this verification task.
<!-- SECTION:FINAL_SUMMARY:END -->
