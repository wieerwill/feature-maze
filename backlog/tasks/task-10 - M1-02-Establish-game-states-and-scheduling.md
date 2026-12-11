---
id: TASK-10
title: M1-02 - Establish game states and scheduling
status: To Do
assignee: []
created_date: '2026-12-11T22:09:44Z'
labels:
  - seed-M1-02
  - priority-P0
  - owner-agent
  - E-05
  - E-06
  - I-06
milestone: m-1
dependencies:
  - TASK-9
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-02
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-01
Requirement references: E-05, E-06, I-06

Implementation steps:
- Implement lobby/loading/playing/paused/complete states and explicit ordered system sets from AGENTS.
- define gameplay versus real-time clock boundary.

Requirement context:
- `E-05` (P0/C): Thin main, focused ECS plugins/systems; components for entity data, resources for shared state, explicit game states and event/message boundaries appropriate to pinned Bevy API. Prefer built-ins.
- `E-06` (P0/D): Separate input, player, abilities, features, world, checkpoint, camera, UI, state and debug. Raw device input becomes semantic intent before gameplay.
- `I-06` (P0/C): Disconnect pauses the entire game and displays a pause overlay.

Verification / expected evidence: Headless state transition and ordering tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No gameplay outside Playing.
- [ ] #2 state transitions explicit.
- [ ] #3 schedule order documented.
- [ ] #4 no giant system.
<!-- AC:END -->
