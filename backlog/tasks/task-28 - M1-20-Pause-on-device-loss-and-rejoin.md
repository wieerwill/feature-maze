---
id: TASK-28
title: M1-20 - Pause on device loss and rejoin
status: To Do
assignee: []
created_date: '2026-12-11T22:10:29Z'
labels:
  - seed-M1-20
  - priority-P0
  - owner-agent
  - I-06
  - I-08
  - U-03
  - U-09
milestone: m-1
dependencies:
  - TASK-15
  - TASK-19
  - TASK-10
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 27000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-20
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-08
Requirement references: I-06, I-08, U-03, U-09

Implementation steps:
- Detect disconnect, freeze gameplay and clear intents.
- show overlay.
- explicit rejoin same slot and neutral controls before resume.
- Escape pause default.

Requirement context:
- `I-06` (P0/C): Disconnect pauses the entire game and displays a pause overlay.
- `I-08` (P0/D): Deadzone, normalized diagonals, no doubled stick/D-pad input; explicit rejoin to same slot and neutral input before resuming. Never silently reassign devices.
- `U-03` (P0/C): Pause overlay on controller loss.
- `U-09` (P0/D): Escape during gameplay opens pause; Space starts when both slots ready.

Verification / expected evidence: Simulated lifecycle and physical reconnect when available.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Unplug while moving/casting pauses.
- [ ] #2 no silent reassignment.
- [ ] #3 resume without stale input.
- [ ] #4 timers frozen.
<!-- AC:END -->
