---
id: TASK-24
title: M1-16 - Resolve player-player collisions
status: To Do
assignee: []
created_date: '2026-12-11T22:10:19Z'
labels:
  - seed-M1-16
  - priority-P0
  - owner-agent
  - W-01
  - W-09
milestone: m-1
dependencies:
  - TASK-23
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 23000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-16
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-06
Requirement references: W-01, W-09

Implementation steps:
- Resolve simultaneous movement proposals deterministically.
- prevent overlap, allow separation and sliding.
- avoid ECS iteration order advantage.

Requirement context:
- `W-01` (P0/C): Equal movement speed; players collide with each other and solid obstacles.
- `W-09` (P0/D): Frame-rate-independent movement, simple collision geometry, no tunneling or corner penetration; avoid player collision deadlocks.

Verification / expected evidence: Symmetric collision tests with reversed iteration order.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Head-on contact blocks both.
- [ ] #2 retreat possible.
- [ ] #3 no persistent overlap or narrow-passage deadlock.
<!-- AC:END -->
