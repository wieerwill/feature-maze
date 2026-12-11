---
id: TASK-46
title: M2-17 - Implement clean level reset
status: To Do
assignee: []
created_date: '2026-12-11T22:11:16Z'
labels:
  - seed-M2-17
  - priority-P0
  - owner-agent
  - S-08
  - U-04
milestone: m-2
dependencies:
  - TASK-45
  - TASK-41
  - TASK-43
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 45000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-17
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-08
Requirement references: S-08, U-04

Implementation steps:
- Reload authored preset and all level-owned state.
- clear projectiles, feedback, pending intents, timers and consumed triggers.
- retain joined devices and gate held controls.

Requirement context:
- `S-08` (P0/D): Debug reset reloads level preset, positions, barriers, triggers, mana and camera while retaining device bindings.
- `U-04` (P0/D): Minimal completion overlay for first level; debug reset available in development.

Verification / expected evidence: Three reset cycles with mutated state and entity counts.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Repeated reset restores initial positions, barriers, mana, mappings, checkpoints and camera.
- [ ] #2 no duplicate entities.
<!-- AC:END -->
