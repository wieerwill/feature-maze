---
id: TASK-33
title: M2-04 - Resolve projectile collisions
status: To Do
assignee: []
created_date: '2026-12-11T22:10:43Z'
labels:
  - seed-M2-04
  - priority-P0
  - owner-agent
  - A-02
  - A-03
  - A-07
milestone: m-2
dependencies:
  - TASK-32
  - TASK-23
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-04
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-02
Requirement references: A-02, A-03, A-07

Implementation steps:
- Sweep projectile against relevant world geometry.
- choose earliest hit deterministically.
- ignore both player bodies.
- stop on ordinary walls.
- separate body masks from projectile rules.

Requirement context:
- `A-02` (P0/C): Red fireball destroys red barriers; blue destroys blue barriers. Each projectile destroys at most one obstacle and is consumed.
- `A-03` (P0/C): Shoot in last movement direction. Projectiles do not hit the other player.
- `A-07` (P0/D): One wrong-color reflection, then despawn on next solid hit; bounded lifetime/range (initial range proposal 12 tiles), ordinary walls stop shots, no refund.

Verification / expected evidence: Swept hit and simultaneous geometry tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 High-speed shot cannot cross solid.
- [ ] #2 partner never blocks or takes damage.
- [ ] #3 deterministic earliest hit.
<!-- AC:END -->
