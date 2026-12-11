---
id: TASK-64
title: M4-09 - Post-MVP scope review
status: To Do
assignee: []
created_date: '2026-12-11T22:11:59Z'
labels:
  - seed-M4-09
  - priority-P1
  - owner-agent
  - S-03
  - S-04
  - S-05
  - S-07
milestone: m-4
dependencies:
  - TASK-58
  - TASK-59
  - TASK-60
documentation:
  - requirements.md
  - README.md
priority: medium
type: task
ordinal: 63000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M4-09
Priority: P1
Owner: Agent (human review/hardware where required)
Legacy parent: M4-05
Requirement references: S-03, S-04, S-05, S-07

Implementation steps:
- Review approved game-loop scope.
- test restore, progression and menus.
- include scoring/hazards only if approved and completed.

Requirement context:
- `S-03` (P1/C): Death of either player restores both at current checkpoint. Restore mappings and abilities from after activation, plus destroyed barriers and trap states from checkpoint.
- `S-04` (P1/C): Three revivals per checkpoint; each use visibly shrinks/degrades it. When no checkpoint remains available, next death ends run.
- `S-05` (P1/C): Restore does not trigger feature again.
- `S-07` (P1/C): Level transition applies next level's predefined ability and input preset; show short level-number overlay.

Verification / expected evidence: Human review and selected release scope.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.

## M5 - Presentation and delivery

**Exit gate:** M5-05. Selected release scope packaged and verified on actual target.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Selected scope verified.
- [ ] #2 optional work not silently required.
- [ ] #3 defects tracked.
<!-- AC:END -->
