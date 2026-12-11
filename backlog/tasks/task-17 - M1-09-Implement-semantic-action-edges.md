---
id: TASK-17
title: M1-09 - Implement semantic action edges
status: To Do
assignee: []
created_date: '2026-12-11T22:10:02Z'
labels:
  - seed-M1-09
  - priority-P0
  - owner-agent
  - I-05
  - I-07
  - I-08
milestone: m-1
dependencies:
  - TASK-15
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-09
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-04
Requirement references: I-05, I-07, I-08

Implementation steps:
- Define Cast and Interact intent.
- use proposed F/G, K/L and South/East defaults.
- preserve fresh press across simulation ticks.
- consume each edge once.

Requirement context:
- `I-05` (P0/C): Cast and interact are separate semantic actions; their physical button positions may change. Players only execute their own character's actions.
- `I-07` (P0/D): Explicit lobby mode selection; mixed mode gamepad Witch, keyboard Druid. Keyboard F/G and K/L for cast/interact; gamepad South/East (Xbox A/B).
- `I-08` (P0/D): Deadzone, normalized diagonals, no doubled stick/D-pad input; explicit rejoin to same slot and neutral input before resuming. Never silently reassign devices.

Verification / expected evidence: Tests for press/hold/release and multiple fixed ticks.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Held button does not auto-fire or repeat interact.
- [ ] #2 no partner routing.
- [ ] #3 both actions independent.
<!-- AC:END -->
