---
id: TASK-22
title: M1-14 - Resolve static collisions and world bounds
status: To Do
assignee: []
created_date: '2026-12-11T22:10:14Z'
labels:
  - seed-M1-14
  - priority-P0
  - owner-agent
  - W-01
  - W-03
  - W-09
milestone: m-1
dependencies:
  - TASK-21
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-14
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-06
Requirement references: W-01, W-03, W-09

Implementation steps:
- Implement simple swept or bounded-step AABB collision against authored solids and map bounds.
- allow sliding and southward backtracking.

Requirement context:
- `W-01` (P0/C): Equal movement speed; players collide with each other and solid obstacles.
- `W-03` (P0/C): Fixed world width, variable level height; left/right boundaries cannot be crossed. Backtracking south is always possible.
- `W-09` (P0/D): Frame-rate-independent movement, simple collision geometry, no tunneling or corner penetration; avoid player collision deadlocks.

Verification / expected evidence: Wall, corner, low-frame-rate and backtracking tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No tunneling at tested maximum speed.
- [ ] #2 no diagonal corner penetration.
- [ ] #3 walls and bounds block.
<!-- AC:END -->
