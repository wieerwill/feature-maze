---
id: TASK-39
title: M2-10 - Implement visible one-shot traps
status: To Do
assignee: []
created_date: '2026-12-11T22:10:58Z'
labels:
  - seed-M2-10
  - priority-P0
  - owner-agent
  - F-06
  - F-01
milestone: m-2
dependencies:
  - TASK-38
  - TASK-22
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 38000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-10
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-04
Requirement references: F-06, F-01

Implementation steps:
- Spawn visible nonzero trigger area.
- detect entry along movement path.
- enqueue feature for either player.
- mark consumed only on successful activation.

Requirement context:
- `F-06` (P0/C): Visible traps activate once when either player enters. Simultaneous entry must not activate twice.
- `F-01` (P0/C): Features are predefined by level design, not random. Reproducibility enables puzzle design and testing.

Verification / expected evidence: Crossing, re-entry and arrival order tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Either player triggers once.
- [ ] #2 simultaneous crossing deduplicated.
- [ ] #3 re-entry does nothing.
- [ ] #4 no tunneling through trigger.
<!-- AC:END -->
