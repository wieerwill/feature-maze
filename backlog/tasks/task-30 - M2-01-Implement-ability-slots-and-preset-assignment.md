---
id: TASK-30
title: M2-01 - Implement ability slots and preset assignment
status: To Do
assignee: []
created_date: '2026-12-11T22:10:35Z'
labels:
  - seed-M2-01
  - priority-P0
  - owner-agent
  - A-01
  - F-05
milestone: m-2
dependencies:
  - TASK-29
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 29000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-01
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-01
Requirement references: A-01, F-05

Implementation steps:
- Represent typed red/blue spell in one active slot with straightforward extension to four.
- initialize from level preset.
- keep mana and identity separate.

Requirement context:
- `A-01` (P0/C): Witch starts with red fireball, Druid blue, unless level preset overrides. One active ability per character initially; architecture extensible to four.
- `F-05` (P0/C): Effects persist until replaced in same category or level end. Next level starts with explicit preset for controls and abilities.

Verification / expected evidence: Preset and slot unit tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Default Witch red/Druid blue.
- [ ] #2 alternate preset works.
- [ ] #3 no duplicate character state.
<!-- AC:END -->
