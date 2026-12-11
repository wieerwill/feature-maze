---
id: TASK-32
title: M2-03 - Spawn and advance projectiles
status: To Do
assignee: []
created_date: '2026-12-11T22:10:40Z'
labels:
  - seed-M2-03
  - priority-P0
  - owner-agent
  - A-03
  - A-07
  - A-09
milestone: m-2
dependencies:
  - TASK-31
  - TASK-21
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 31000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-03
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-01
Requirement references: A-03, A-07, A-09

Implementation steps:
- Consume fresh Cast intent only after validation.
- spawn typed projectile in last facing.
- use configurable speed/range and gameplay lifetime.
- clear on level exit.

Requirement context:
- `A-03` (P0/C): Shoot in last movement direction. Projectiles do not hit the other player.
- `A-07` (P0/D): One wrong-color reflection, then despawn on next solid hit; bounded lifetime/range (initial range proposal 12 tiles), ordinary walls stop shots, no refund.
- `A-09` (P0/D): Facing defaults north; update from last nonzero mapped movement intent.

Verification / expected evidence: Direction, lifetime and cast integration tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Cast before moving goes north.
- [ ] #2 remapped facing correct.
- [ ] #3 bounded lifetime.
- [ ] #4 no auto-fire.
<!-- AC:END -->
