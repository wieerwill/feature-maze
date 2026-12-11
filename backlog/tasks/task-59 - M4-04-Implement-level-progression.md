---
id: TASK-59
title: M4-04 - Implement level progression
status: To Do
assignee: []
created_date: '2026-12-11T22:11:48Z'
labels:
  - seed-M4-04
  - priority-P1
  - owner-agent
  - G-07
  - S-07
milestone: m-4
dependencies:
  - TASK-55
  - TASK-46
documentation:
  - requirements.md
  - README.md
priority: medium
type: task
ordinal: 58000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M4-04
Priority: P1
Owner: Agent (human review/hardware where required)
Legacy parent: M4-02
Requirement references: G-07, S-07

Implementation steps:
- Load next human-authored map after simultaneous goal.
- apply explicit next preset.
- reset level-local state.
- retain devices.
- show level-number overlay and final victory.

Requirement context:
- `G-07` (P1/C): Progress through multiple levels; both players cooperate throughout.
- `S-07` (P1/C): Level transition applies next level's predefined ability and input preset; show short level-number overlay.

Verification / expected evidence: Two-map fixture progression and failure test.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Two distinct presets load correctly.
- [ ] #2 final goal ends run.
- [ ] #3 asset failure handled.
- [ ] #4 no stale entities.
<!-- AC:END -->
