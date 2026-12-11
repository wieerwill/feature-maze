---
id: TASK-45
title: M2-16 - Implement simultaneous goal detection
status: To Do
assignee: []
created_date: '2026-12-11T22:11:13Z'
labels:
  - seed-M2-16
  - priority-P0
  - owner-agent
  - L-06
  - U-04
milestone: m-2
dependencies:
  - TASK-34
  - TASK-27
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-16
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-08
Requirement references: L-06, U-04

Implementation steps:
- Evaluate goal after gameplay updates.
- require both bodies in authored goal simultaneously.
- allow either to leave before completion.
- transition once to completion overlay.

Requirement context:
- `L-06` (P0/C): Goal completes only while both players simultaneously occupy goal field/gate. Either may leave before completion.
- `U-04` (P0/D): Minimal completion overlay for first level; debug reset available in development.

Verification / expected evidence: Goal entry/exit and repeated update tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Single entry or sequential nonoverlap never completes.
- [ ] #2 simultaneous occupancy completes once.
<!-- AC:END -->
