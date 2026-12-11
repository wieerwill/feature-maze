---
id: TASK-20
title: M1-12 - Spawn and render two characters
status: To Do
assignee: []
created_date: '2026-12-11T22:10:09Z'
labels:
  - seed-M1-12
  - priority-P0
  - owner-agent
  - I-01
  - G-03
  - W-01
milestone: m-1
dependencies:
  - TASK-14
  - TASK-9
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-12
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-05
Requirement references: I-01, G-03, W-01

Implementation steps:
- Spawn Witch/Druid from markers.
- use distinct primitive shapes/labels independent of spell color.
- attach body and level ownership.

Requirement context:
- `I-01` (P0/C): Exactly two local players: Witch and Druid. Character identity remains stable in the world. Controller-to-character binding never swaps.
- `G-03` (P0/C): Forest/grass setting; travel north through trees and bushes. Primitive, angular, low-color visuals are acceptable for MVP.
- `W-01` (P0/C): Equal movement speed; players collide with each other and solid obstacles.

Verification / expected evidence: Fixture screenshot and entity assertions.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Exactly two characters.
- [ ] #2 stable IDs.
- [ ] #3 spawn positions match authored markers.
<!-- AC:END -->
