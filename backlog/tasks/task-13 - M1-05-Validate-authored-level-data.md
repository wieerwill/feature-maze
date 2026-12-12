---
id: TASK-13
title: M1-05 - Validate authored level data
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:52Z'
updated_date: '2026-12-12T07:39:49Z'
labels:
  - seed-M1-05
  - priority-P0
  - owner-agent
  - L-08
  - L-07
milestone: m-1
dependencies:
  - TASK-12
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/world/level.rs
  - assets/fixtures/level-schema.tmx
  - assets/fixtures/level-schema.tsx
  - assets/fixtures/invalid/duplicate-spawn.tmx
  - assets/fixtures/invalid/unknown-feature.tmx
  - assets/fixtures/invalid/invalid-bounds.tmx
  - assets/fixtures/invalid/missing-asset.tmx
priority: high
type: task
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-05
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-02
Requirement references: L-08, L-07

Implementation steps:
- Validate bounds, width, spawn count, classes/properties, nonzero trigger areas, feature references, spawn geometry and goal capacity.
- report map and object ID.

Requirement context:
- `L-08` (P0/D): Validate schema, stable IDs, bounds, spawn count, feature references, trigger area and goal capacity; errors identify map and object.
- `L-07` (P0/D): Finite orthogonal TMX, local TSX/PNG, fixed width, variable height, grid-aligned rectangles, relative asset paths.

Verification / expected evidence: Negative fixtures for missing asset, duplicate spawn, unknown feature and invalid bounds.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Malformed maps fail before Playing.
- [x] #2 valid fixture accepted.
- [x] #3 diagnostics actionable.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Enforce the documented finite 32-column, 32-pixel Tiled schema and actionable map/object diagnostics during parsing.
2. Validate stable IDs, spawn/respawn counts, bounds, geometry, feature and preset references, and goal capacity before exposing a validated level.
3. Add disposable valid/invalid TMX fixtures and focused tests, then run the required Nix verification sequence.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verification: cargo fmt, cargo check, clippy with -D warnings, workspace tests (11 passed), just context, and git diff --check all passed in Nix. The valid fixture passes; duplicate spawn, unknown feature, invalid bounds, and missing external tileset fixtures return actionable errors containing map path and object ID. Runtime Loading-to-Playing integration belongs to TASK-14; its loader must call load_validated before declaring readiness.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added schema validation and a validated load preflight for finite 32-column, 32-pixel Tiled maps, expected layers and properties, stable IDs, bounds, spawn/respawn geometry and pairing, registry references, trigger areas, and goal capacity. Added one valid and four malformed fixtures. All 11 workspace tests and required Nix checks passed. TASK-14 must wire load_validated into runtime readiness before Loading-to-Playing.
<!-- SECTION:FINAL_SUMMARY:END -->
