---
id: TASK-18
title: M1-10 - Implement absolute input mappings
status: To Do
assignee: []
created_date: '2026-12-11T22:10:04Z'
labels:
  - seed-M1-10
  - priority-P0
  - owner-agent
  - F-04
  - F-10
  - I-05
milestone: m-1
dependencies:
  - TASK-16
  - TASK-17
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-10
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-04
Requirement references: F-04, F-10, I-05

Implementation steps:
- Implement identity, X/Y inversion, 90/180/270 rotations and cast/interact permutation.
- use explicit coordinate convention.
- replace rather than compose mappings.

Requirement context:
- `F-04` (P0/C): Movement mappings are absolute relative to standard controls, not accumulated. Standard controls can be restored.
- `F-10` (P0/D): Initial transformations: identity, invert X/Y, rotations 90/180/270; cast/interact exchange; current ability-slot exchange.
- `I-05` (P0/C): Cast and interact are separate semantic actions; their physical button positions may change. Players only execute their own character's actions.

Verification / expected evidence: Exhaustive transform and button permutation tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 All cardinal and diagonal transforms correct.
- [ ] #2 repeated same rotation unchanged.
- [ ] #3 identity restores standard controls.
<!-- AC:END -->
