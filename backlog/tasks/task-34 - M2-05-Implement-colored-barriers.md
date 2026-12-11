---
id: TASK-34
title: M2-05 - Implement colored barriers
status: To Do
assignee: []
created_date: '2026-12-11T22:10:45Z'
labels:
  - seed-M2-05
  - priority-P0
  - owner-agent
  - A-02
  - L-08
milestone: m-2
dependencies:
  - TASK-33
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 33000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-05
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-02
Requirement references: A-02, L-08

Implementation steps:
- Spawn runtime barrier state from authored color.
- matching hit destroys exactly one barrier and consumes shot.
- remove rendering and collision together.
- handle simultaneous hits safely.

Requirement context:
- `A-02` (P0/C): Red fireball destroys red barriers; blue destroys blue barriers. Each projectile destroys at most one obstacle and is consumed.
- `L-08` (P0/D): Validate schema, stable IDs, bounds, spawn count, feature references, trigger area and goal capacity; errors identify map and object.

Verification / expected evidence: Matching/mismatch and simultaneous hit tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Correct color opens path.
- [ ] #2 wrong color leaves barrier intact.
- [ ] #3 no double destruction or stale collider.
<!-- AC:END -->
