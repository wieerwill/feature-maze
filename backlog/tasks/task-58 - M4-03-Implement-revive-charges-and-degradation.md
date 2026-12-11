---
id: TASK-58
title: M4-03 - Implement revive charges and degradation
status: To Do
assignee: []
created_date: '2026-12-11T22:11:44Z'
labels:
  - seed-M4-03
  - priority-P1
  - owner-agent
  - S-04
  - S-06
milestone: m-4
dependencies:
  - TASK-57
documentation:
  - requirements.md
  - README.md
priority: medium
type: task
ordinal: 57000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M4-03
Priority: P1
Owner: Agent (human review/hardware where required)
Legacy parent: M4-01
Requirement references: S-04, S-06

Implementation steps:
- Consume one charge per successful paired restore.
- start and each checkpoint have three.
- display shrink/degradation.
- fourth death game over under provisional no-fallback policy.

Requirement context:
- `S-04` (P1/C): Three revivals per checkpoint; each use visibly shrinks/degrades it. When no checkpoint remains available, next death ends run.
- `S-06` (P1/D): No fallback to older checkpoints; charges outside rollback snapshot. Restore mana/cooldown and safe paired spawn positions; clear transient projectiles.

Verification / expected evidence: Four-death sequence and checkpoint transition tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Charges monotonically decrease outside rollback.
- [ ] #2 three restores then game over.
- [ ] #3 new checkpoint has own charges.
<!-- AC:END -->
