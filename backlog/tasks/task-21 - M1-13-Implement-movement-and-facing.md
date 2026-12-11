---
id: TASK-21
title: M1-13 - Implement movement and facing
status: To Do
assignee: []
created_date: '2026-12-11T22:10:11Z'
labels:
  - seed-M1-13
  - priority-P0
  - owner-agent
  - W-01
  - W-09
  - A-03
  - A-09
milestone: m-1
dependencies:
  - TASK-20
  - TASK-19
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-13
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-05
Requirement references: W-01, W-09, A-03, A-09

Implementation steps:
- Integrate semantic movement using gameplay delta.
- equal speed.
- default facing north, update from last nonzero mapped intent.
- retain facing when stationary.

Requirement context:
- `W-01` (P0/C): Equal movement speed; players collide with each other and solid obstacles.
- `W-09` (P0/D): Frame-rate-independent movement, simple collision geometry, no tunneling or corner penetration; avoid player collision deadlocks.
- `A-03` (P0/C): Shoot in last movement direction. Projectiles do not hit the other player.
- `A-09` (P0/D): Facing defaults north; update from last nonzero mapped movement intent.

Verification / expected evidence: Movement and facing tests with multiple delta sequences.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Independent simultaneous movement.
- [ ] #2 normalized diagonal speed.
- [ ] #3 consistent travel across frame rates.
<!-- AC:END -->
