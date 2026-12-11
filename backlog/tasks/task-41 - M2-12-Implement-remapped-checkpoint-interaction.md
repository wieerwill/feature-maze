---
id: TASK-41
title: M2-12 - Implement remapped checkpoint interaction
status: To Do
assignee: []
created_date: '2026-12-11T22:11:03Z'
labels:
  - seed-M2-12
  - priority-P0
  - owner-agent
  - F-07
  - S-02
  - I-05
milestone: m-2
dependencies:
  - TASK-40
  - TASK-38
  - TASK-17
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 40000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-12
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-05
Requirement references: F-07, S-02, I-05

Implementation steps:
- Use semantic Interact and configured range.
- choose nearby eligible checkpoint deterministically.
- enqueue feature.
- set current only after successful transaction.
- prohibit reactivation.

Requirement context:
- `F-07` (P0/C): Checkpoints activate once using remappable interact action, not mere contact; activation is irreversible during forward play.
- `S-02` (P0/D): Start checkpoint does not trigger exchange on initial spawn. Newly activated checkpoint becomes current after applying feature.
- `I-05` (P0/C): Cast and interact are separate semantic actions; their physical button positions may change. Players only execute their own character's actions.

Verification / expected evidence: Interaction range, remap and duplicate tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Walking over does nothing.
- [ ] #2 remapped interact works.
- [ ] #3 simultaneous presses activate once.
- [ ] #4 old checkpoint cannot reactivate.
<!-- AC:END -->
