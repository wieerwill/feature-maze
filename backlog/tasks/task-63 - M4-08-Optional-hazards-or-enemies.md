---
id: TASK-63
title: M4-08 - Optional hazards or enemies
status: To Do
assignee: []
created_date: '2026-12-11T22:11:57Z'
labels:
  - seed-M4-08
  - priority-P1
  - owner-agent
  - G-05
milestone: m-4
dependencies:
  - TASK-58
documentation:
  - requirements.md
  - README.md
priority: medium
type: task
ordinal: 62000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M4-08
Priority: P1
Owner: Agent (human review/hardware where required)
Legacy parent: M4-05
Requirement references: G-05

Implementation steps:
- Obtain separate design approval and time budget.
- implement only approved hazard/enemy behavior.
- route death through common restore API.
- no countdown without separate approval.

Requirement context:
- `G-05` (P0/C): No enemies, countdown, final graphics or full death/restore required for MVP. Do not let optional work delay core testing.

Verification / expected evidence: Approval, hazard test and scope review.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No duplicate death logic.
- [ ] #2 approved behavior tested.
- [ ] #3 can omit without affecting MVP.
<!-- AC:END -->
