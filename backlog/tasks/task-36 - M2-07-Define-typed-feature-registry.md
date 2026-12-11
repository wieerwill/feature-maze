---
id: TASK-36
title: M2-07 - Define typed feature registry
status: To Do
assignee: []
created_date: '2026-12-11T22:10:50Z'
labels:
  - seed-M2-07
  - priority-P0
  - owner-agent
  - F-01
  - F-02
  - F-03
  - F-05
  - F-10
milestone: m-2
dependencies:
  - TASK-30
  - TASK-18
  - TASK-12
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 35000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-07
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-03
Requirement references: F-01, F-02, F-03, F-05, F-10

Implementation steps:
- Define per-player absolute movement/action replacements and shared ability exchange.
- validate authored feature IDs and presets.
- omitted category preserves current state.

Requirement context:
- `F-01` (P0/C): Features are predefined by level design, not random. Reproducibility enables puzzle design and testing.
- `F-02` (P0/C): Every feature affects both players; mappings may differ per player. Ability exchange changes character-owned abilities, not identities or controller routing.
- `F-03` (P0/C): Multiple independent categories can coexist: movement mapping, action-button mapping, ability assignment.
- `F-05` (P0/C): Effects persist until replaced in same category or level end. Next level starts with explicit preset for controls and abilities.
- `F-10` (P0/D): Initial transformations: identity, invert X/Y, rotations 90/180/270; cast/interact exchange; current ability-slot exchange.

Verification / expected evidence: Registry validation and serialization tests if applicable.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No randomness.
- [ ] #2 invalid IDs rejected.
- [ ] #3 combined categories representable.
- [ ] #4 both player states included.
<!-- AC:END -->
