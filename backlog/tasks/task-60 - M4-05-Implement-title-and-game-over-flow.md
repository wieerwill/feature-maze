---
id: TASK-60
title: M4-05 - Implement title and game-over flow
status: To Do
assignee: []
created_date: '2026-12-11T22:11:50Z'
labels:
  - seed-M4-05
  - priority-P1
  - owner-agent
  - U-05
  - U-06
milestone: m-4
dependencies:
  - TASK-58
  - TASK-59
documentation:
  - requirements.md
  - README.md
priority: medium
type: task
ordinal: 59000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M4-05
Priority: P1
Owner: Agent (human review/hardware where required)
Legacy parent: M4-03
Requirement references: U-05, U-06

Implementation steps:
- Add title, credits, Space start, Escape quit, English death screen, restart and quit.
- restart resets run state.
- integrate lobby and pause.

Requirement context:
- `U-05` (P1/C): Title screen: Space starts, Escape quits, credits.
- `U-06` (P1/C): Death screen with English equivalent of 'Ihr seid Tod' (proposed 'You are dead'), restart gameplay and quit.

Verification / expected evidence: Manual full-flow tests in supported input modes.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 All menu actions work.
- [ ] #2 restart clears prior run.
- [ ] #3 no accidental quit during gameplay.
<!-- AC:END -->
