---
id: TASK-37
title: M2-08 - Apply atomic feature transaction
status: To Do
assignee: []
created_date: '2026-12-11T22:10:53Z'
labels:
  - seed-M2-08
  - priority-P0
  - owner-agent
  - F-02
  - F-03
  - F-04
  - F-05
  - F-11
  - I-09
  - I-10
  - A-08
milestone: m-2
dependencies:
  - TASK-36
  - TASK-31
  - TASK-19
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 36000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-08
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-03
Requirement references: F-02, F-03, F-04, F-05, F-11, I-09, I-10, A-08

Implementation steps:
- Compute both new states before committing.
- swap current slots once.
- preserve mana/cooldown, identity, traversal and bindings.
- invalidate pending intents.
- emit feedback notification after commit.

Requirement context:
- `F-02` (P0/C): Every feature affects both players; mappings may differ per player. Ability exchange changes character-owned abilities, not identities or controller routing.
- `F-03` (P0/C): Multiple independent categories can coexist: movement mapping, action-button mapping, ability assignment.
- `F-04` (P0/C): Movement mappings are absolute relative to standard controls, not accumulated. Standard controls can be restored.
- `F-05` (P0/C): Effects persist until replaced in same category or level end. Next level starts with explicit preset for controls and abilities.
- `F-11` (P0/D): Atomic both-player transaction; stable trigger-ID order for simultaneous distinct features; deduplicate same trigger.
- `I-09` (P0/C): Movement and actions held during a feature change must be released before reinterpretation; analog controls must return to neutral.
- `I-10` (P0/D): Conservatively gate all gameplay controls on both devices at exchange; clear stale intents and require fresh action edges.
- `A-08` (P0/D): Mana starts full, regeneration and cooldown use gameplay time; pause freezes them, slow motion scales them. Swap does not reset or exchange mana/cooldown. No auto-fire; interaction costs no mana.

Verification / expected evidence: Transaction regression tests including held input and depleted mana.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Double swap restores slots.
- [ ] #2 repeated absolute rotation unchanged.
- [ ] #3 independent categories persist.
- [ ] #4 no half-applied state or stale cast.
<!-- AC:END -->
