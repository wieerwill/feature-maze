---
id: TASK-57
title: M4-02 - Implement paired restore
status: To Do
assignee: []
created_date: '2026-12-11T22:11:42Z'
labels:
  - seed-M4-02
  - priority-P1
  - owner-agent
  - S-03
  - S-05
  - S-06
milestone: m-4
dependencies:
  - TASK-56
documentation:
  - requirements.md
  - README.md
priority: medium
type: task
ordinal: 56000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M4-02
Priority: P1
Owner: Agent (human review/hardware where required)
Legacy parent: M4-01
Requirement references: S-03, S-05, S-06

Implementation steps:
- Restore both characters and world state from snapshot.
- clear projectiles and stale intents.
- restore camera.
- never call feature activation on restore.

Requirement context:
- `S-03` (P1/C): Death of either player restores both at current checkpoint. Restore mappings and abilities from after activation, plus destroyed barriers and trap states from checkpoint.
- `S-05` (P1/C): Restore does not trigger feature again.
- `S-06` (P1/D): No fallback to older checkpoints; charges outside rollback snapshot. Restore mana/cooldown and safe paired spawn positions; clear transient projectiles.

Verification / expected evidence: Mutate state then restore for each death source.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Death of either restores both.
- [ ] #2 barriers/traps match snapshot.
- [ ] #3 no extra swap.
- [ ] #4 bindings preserved.
<!-- AC:END -->
