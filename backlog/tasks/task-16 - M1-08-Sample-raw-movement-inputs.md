---
id: TASK-16
title: M1-08 - Sample raw movement inputs
status: To Do
assignee: []
created_date: '2026-12-11T22:09:59Z'
labels:
  - seed-M1-08
  - priority-P0
  - owner-agent
  - I-04
  - I-08
milestone: m-1
dependencies:
  - TASK-15
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-08
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-04
Requirement references: I-04, I-08

Implementation steps:
- Read left stick, D-pad and WASD/arrows.
- apply deadzone and deterministic stick/D-pad arbitration.
- preserve analog magnitude and normalize diagonals.

Requirement context:
- `I-04` (P0/C): Movement via left analog stick or D-pad, whichever is available; keyboard WASD and arrow keys. Diagonal movement allowed.
- `I-08` (P0/D): Deadzone, normalized diagonals, no doubled stick/D-pad input; explicit rejoin to same slot and neutral input before resuming. Never silently reassign devices.

Verification / expected evidence: Table-driven raw input tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No doubled input.
- [ ] #2 cardinal and diagonal maximum speed equal.
- [ ] #3 independent slots.
<!-- AC:END -->
