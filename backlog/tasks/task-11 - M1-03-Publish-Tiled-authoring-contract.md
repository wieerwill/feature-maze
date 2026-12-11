---
id: TASK-11
title: M1-03 - Publish Tiled authoring contract
status: To Do
assignee: []
created_date: '2026-12-11T22:09:47Z'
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
- [ ] #1 Exact accepted schema documented.
- [ ] #2 designers can start without waiting for gameplay.
- [ ] #3 any deviations from README flagged for review.
<!-- AC:END -->
