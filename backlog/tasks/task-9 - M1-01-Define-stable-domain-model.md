---
id: TASK-9
title: M1-01 - Define stable domain model
status: To Do
assignee: []
created_date: '2026-12-11T22:09:42Z'
labels:
  - seed-M1-01
  - priority-P0
  - owner-agent
  - I-01
  - W-02
  - A-01
  - E-05
  - E-06
milestone: m-1
dependencies:
  - TASK-8
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-01
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-01
Requirement references: I-01, W-02, A-01, E-05, E-06

Implementation steps:
- Define PlayerId, CharacterKind, LevelId, stable object IDs, typed mappings, ability slots and centralized tuning.
- separate immutable identity from mutable gameplay.

Requirement context:
- `I-01` (P0/C): Exactly two local players: Witch and Druid. Character identity remains stable in the world. Controller-to-character binding never swaps.
- `W-02` (P0/C): Witch can traverse chasm areas that Druid cannot; Druid can traverse tunnel areas that Witch cannot. These are intrinsic identity permissions, not swapped spell slots.
- `A-01` (P0/C): Witch starts with red fireball, Druid blue, unless level preset overrides. One active ability per character initially; architecture extensible to four.
- `E-05` (P0/C): Thin main, focused ECS plugins/systems; components for entity data, resources for shared state, explicit game states and event/message boundaries appropriate to pinned Bevy API. Prefer built-ins.
- `E-06` (P0/D): Separate input, player, abilities, features, world, checkpoint, camera, UI, state and debug. Raw device input becomes semantic intent before gameplay.

Verification / expected evidence: Unit tests for identity and typed defaults.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Two distinct stable identities.
- [ ] #2 ability slot changes cannot change traversal or binding.
- [ ] #3 defaults centralized.
<!-- AC:END -->
