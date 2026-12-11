---
id: TASK-43
title: M2-14 - Render expanding feature ring
status: To Do
assignee: []
created_date: '2026-12-11T22:11:08Z'
labels:
  - seed-M2-14
  - priority-P0
  - owner-agent
  - F-08
milestone: m-2
dependencies:
  - TASK-39
  - TASK-41
  - TASK-26
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-14
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-06
Requirement references: F-08

Implementation steps:
- Consume committed feature notification with world origin.
- render ring expanding to farthest viewport edge.
- account for camera motion.
- use primitive visual and bounded lifetime.

Requirement context:
- `F-08` (P0/C): Feature activation visibly emits expanding light ring from trigger to screen edges; both players see it.

Verification / expected evidence: Manual screenshots and cleanup assertions.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Both players see ring from trap/checkpoint.
- [ ] #2 off-center trigger reaches edges.
- [ ] #3 no persistent effect entities.
<!-- AC:END -->
