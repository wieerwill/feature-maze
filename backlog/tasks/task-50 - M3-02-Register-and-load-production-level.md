---
id: TASK-50
title: M3-02 - Register and load production level
status: To Do
assignee: []
created_date: '2026-12-11T22:11:25Z'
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
- [ ] #1 Production map loads without fixture fallback.
- [ ] #2 correct spawns, bounds and feature references.
<!-- AC:END -->
