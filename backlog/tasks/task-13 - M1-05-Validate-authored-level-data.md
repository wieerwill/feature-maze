---
id: TASK-13
title: M1-05 - Validate authored level data
status: To Do
assignee: []
created_date: '2026-12-11T22:09:52Z'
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
- [ ] #1 Malformed maps fail before Playing.
- [ ] #2 valid fixture accepted.
- [ ] #3 diagnostics actionable.
<!-- AC:END -->
