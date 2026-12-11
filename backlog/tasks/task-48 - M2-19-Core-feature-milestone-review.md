---
id: TASK-48
title: M2-19 - Core feature milestone review
status: To Do
assignee: []
created_date: '2026-12-11T22:11:20Z'
labels:
  - seed-M2-19
  - priority-P0
  - owner-agent
  - G-04
  - F-13
  - A-04
  - F-08
  - F-09
milestone: m-2
dependencies:
  - TASK-42
  - TASK-43
  - TASK-44
  - TASK-46
  - TASK-47
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 47000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-19
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-09
Requirement references: G-04, F-13, A-04, F-08, F-09

Implementation steps:
- Run disposable fixture through cast, barriers, trap, checkpoint, combined swap, HUD, goal and reset.
- verify no stale input or timing regression.

Requirement context:
- `G-04` (P0/C): MVP contains one complete manually authored level, two players, movement, collision, camera, abilities, mana, feature triggers, checkpoint activation, HUD and goal.
- `F-13` (P0/C): At least one feature must be necessary to progress, not simply cosmetic or avoidable.
- `A-04` (P0/C): Separate mana pools, maximum 100%; each successful shot costs 10 percentage points, regeneration 3 points per second; cannot cast below 10.
- `F-08` (P0/C): Feature activation visibly emits expanding light ring from trigger to screen edges; both players see it.
- `F-09` (P0/C): Slow-motion movement during exchange, not a full stop.

Verification / expected evidence: Fixture run evidence and automated regression results.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.

## M3 - Human-authored first level and MVP validation

**Exit gate:** M3-07. Human-authored level completed without debug; mandatory swap and P0 evidence reviewed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 M2 gate demonstrates complete feature loop.
- [ ] #2 failures recorded before production integration.
<!-- AC:END -->
