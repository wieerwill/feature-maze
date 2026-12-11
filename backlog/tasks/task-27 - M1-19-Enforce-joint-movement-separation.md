---
id: TASK-27
title: M1-19 - Enforce joint movement separation
status: To Do
assignee: []
created_date: '2026-12-11T22:10:26Z'
labels:
  - seed-M1-19
  - priority-P0
  - owner-agent
  - W-06
  - W-04
  - W-09
milestone: m-1
dependencies:
  - TASK-26
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 26000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-19
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-07
Requirement references: W-06, W-04, W-09

Implementation steps:
- Constrain both collision-resolved movement proposals jointly to visibility limits.
- reject only outward excess.
- recheck collision after constraint.
- update camera from accepted positions.

Requirement context:
- `W-06` (P0/C): At maximum vertical separation, block movement farther apart but allow movement toward each other. Do not drag or teleport either player.
- `W-04` (P0/C): Shared camera scrolls vertically in both directions; both characters remain visible with margin. No horizontal scrolling or split-screen.
- `W-09` (P0/D): Frame-rate-independent movement, simple collision geometry, no tunneling or corner penetration; avoid player collision deadlocks.

Verification / expected evidence: Maximum separation tests including walls and opposite directions.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Simultaneous outward movement never hides either player.
- [ ] #2 reunion and backtracking possible.
- [ ] #3 no drag or teleport.
<!-- AC:END -->
