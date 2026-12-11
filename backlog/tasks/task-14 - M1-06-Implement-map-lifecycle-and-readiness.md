---
id: TASK-14
title: M1-06 - Implement map lifecycle and readiness
status: To Do
assignee: []
created_date: '2026-12-11T22:09:55Z'
labels:
  - seed-M1-06
  - priority-P0
  - owner-agent
  - L-08
  - S-08
  - E-05
milestone: m-1
dependencies:
  - TASK-13
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-06
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-02
Requirement references: L-08, S-08, E-05

Implementation steps:
- Wait for assets and validated definition.
- spawn level-owned entities once.
- handle loading failure and cleanup on exit.
- separate authored data from runtime state.

Requirement context:
- `L-08` (P0/D): Validate schema, stable IDs, bounds, spawn count, feature references, trigger area and goal capacity; errors identify map and object.
- `S-08` (P0/D): Debug reset reloads level preset, positions, barriers, triggers, mana and camera while retaining device bindings.
- `E-05` (P0/C): Thin main, focused ECS plugins/systems; components for entity data, resources for shared state, explicit game states and event/message boundaries appropriate to pinned Bevy API. Prefer built-ins.

Verification / expected evidence: Lifecycle integration test and entity counts.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Repeated load/unload has no duplicates.
- [ ] #2 invalid map cannot start.
- [ ] #3 errors visible.
<!-- AC:END -->
