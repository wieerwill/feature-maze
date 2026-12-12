---
id: TASK-11
title: M1-03 - Publish Tiled authoring contract
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:47Z'
updated_date: '2026-12-12T07:08:50Z'
labels:
  - seed-M1-03
  - priority-P0
  - owner-agent
  - L-01
  - L-07
  - L-08
  - L-09
  - L-10
milestone: m-1
dependencies:
  - TASK-8
  - TASK-9
documentation:
  - requirements.md
  - README.md
modified_files:
  - README.md
  - requirements.md
  - assets/fixtures/starter.tmx
priority: high
type: task
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-03
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-02
Requirement references: L-01, L-07, L-08, L-09, L-10

Implementation steps:
- Confirm README v1 layer/class/property schema against pinned plugin.
- specify units, object origins, map width, stable IDs, feature registry and export paths.
- give designers a minimal fixture and instructions.

Requirement context:
- `L-01` (P0/C): Humans manually author production maps in Tiled, raster-based obstacles. Agent implements loading and integration, not production level design.
- `L-07` (P0/D): Finite orthogonal TMX, local TSX/PNG, fixed width, variable height, grid-aligned rectangles, relative asset paths.
- `L-08` (P0/D): Validate schema, stable IDs, bounds, spawn count, feature references, trigger area and goal capacity; errors identify map and object.
- `L-09` (P0/D): One coordinate conversion boundary from Tiled Y-down to Bevy Y-up; no double conversion.
- `L-10` (P0/D): Agent may create tiny disposable integration fixture and schema documentation; never overwrite human production maps.

Verification / expected evidence: Open fixture in Tiled and record human handoff.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Exact accepted schema documented.
- [x] #2 designers can start without waiting for gameplay.
- [x] #3 any deviations from README flagged for review.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Confirm the proposed v1 schema and coordinate conventions against pinned bevy_ecs_tiled 0.16.0 and Tiled 1.12.2.
2. Replace the proposed authoring notes in README and requirements with a consistent exact schema, units, stable ID/reference rules, paths, and Tiled import/save workflow.
3. Open the disposable fixture in Tiled, capture the handoff and any unresolved deviations in the task record, then verify the documentation diff.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Confirmed bevy_ecs_tiled 0.16.0 and Tiled 1.12.2. README and requirements now share the explicit v1 authoring contract. Tiled was launched with the fixture before importing target/tiled-types.json and reported: Failed to create property for fixture_marker with type QVariantMap. Updated handoff workflow to import exported types in a Tiled project before opening fixture; visual reopen after import remains to be confirmed.

Verification: Tiled 1.12.2 is available in nix develop. Launching the fixture before importing target/tiled-types.json emitted the recorded fixture_marker warning; documented project/type import order and Tiled project open workflow. Restored only fixture_marker class/property type metadata after the workspace test exposed it missing; retained the fixture tile layout. cargo fmt, cargo check --locked, clippy with -D warnings, cargo test --workspace --locked (7 passed), just context, and git diff --check pass. No production maps changed. Visual reopen after following the new project/import steps remains unconfirmed.
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @codex
created: 2026-12-12T00:03:25Z

---

Human review before first production map: compared with the earlier proposed README schema, v1 now fixes 32 columns and 32-pixel tiles from current GameTuning defaults, adds map properties level_id/initial_preset_id, and makes paired Respawn markers explicit with checkpoint_id. These are schema refinements; no production map was changed.

---
<!-- COMMENTS:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Published a consistent Tiled v1 authoring contract in README and requirements: map dimensions/units, exact layers/classes/properties, IDs and registry references, coordinate origin/conversion, asset/type export paths, and editor workflow. Flagged schema refinements for human review before the first production map; no production level changed. Tiled 1.12.2 is available. The first fixture launch before importing custom types warned on fixture_marker; documented import order. Restored required fixture class/property metadata without changing its current tile layout. cargo fmt, cargo check --locked, clippy -D warnings, cargo test --workspace --locked (7 passed), just context, and git diff --check pass. Visual reopen after project/type import remains unconfirmed.
<!-- SECTION:FINAL_SUMMARY:END -->
