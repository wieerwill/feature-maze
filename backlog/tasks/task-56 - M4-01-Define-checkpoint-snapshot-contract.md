---
id: TASK-56
title: M4-01 - Define checkpoint snapshot contract
status: To Do
assignee: []
created_date: '2026-12-11T22:11:39Z'
labels:
  - seed-M4-01
  - priority-P1
  - owner-agent
  - S-03
  - S-06
milestone: m-4
dependencies:
  - TASK-55
documentation:
  - requirements.md
  - README.md
priority: medium
type: task
ordinal: 55000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M4-01
Priority: P1
Owner: Agent (human review/hardware where required)
Legacy parent: M4-01
Requirement references: S-03, S-06

Implementation steps:
- After approval, define stable-ID snapshot of post-feature mappings, slots, barriers, traps, checkpoint states, mana/cooldown and safe paired spawn positions.
- keep charges outside snapshot.

Requirement context:
- `S-03` (P1/C): Death of either player restores both at current checkpoint. Restore mappings and abilities from after activation, plus destroyed barriers and trap states from checkpoint.
- `S-06` (P1/D): No fallback to older checkpoints; charges outside rollback snapshot. Restore mana/cooldown and safe paired spawn positions; clear transient projectiles.

Verification / expected evidence: Snapshot schema and round-trip tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Snapshot captures post-activation state.
- [ ] #2 safe positions validated.
- [ ] #3 older checkpoint policy explicitly recorded.
<!-- AC:END -->
