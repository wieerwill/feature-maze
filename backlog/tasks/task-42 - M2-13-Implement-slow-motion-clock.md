---
id: TASK-42
title: M2-13 - Implement slow-motion clock
status: To Do
assignee: []
created_date: '2026-12-11T22:11:05Z'
labels:
  - seed-M2-13
  - priority-P0
  - owner-agent
  - F-09
  - F-12
  - A-08
milestone: m-2
dependencies:
  - TASK-37
  - TASK-28
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-13
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-06
Requirement references: F-09, F-12, A-08

Implementation steps:
- Use provisional 0.35 scale for 0.6 real seconds.
- scale gameplay movement, projectiles, mana and cooldown.
- pause overrides.
- document overlap policy.

Requirement context:
- `F-09` (P0/C): Slow-motion movement during exchange, not a full stop.
- `F-12` (P0/D): Initial slow-motion duration 0.6 real seconds, scale 0.35; pause takes precedence.
- `A-08` (P0/D): Mana starts full, regeneration and cooldown use gameplay time; pause freezes them, slow motion scales them. Swap does not reset or exchange mana/cooldown. No auto-fire; interaction costs no mana.

Verification / expected evidence: Clock tests with pause, overlap and variable delta.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Movement continues slower.
- [ ] #2 normal speed restored.
- [ ] #3 pause never advances gameplay.
- [ ] #4 repeated effects cannot stick.
<!-- AC:END -->
