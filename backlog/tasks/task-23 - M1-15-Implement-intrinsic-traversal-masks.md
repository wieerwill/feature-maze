---
id: TASK-23
title: M1-15 - Implement intrinsic traversal masks
status: To Do
assignee: []
created_date: '2026-12-11T22:10:16Z'
labels:
  - seed-M1-15
  - priority-P0
  - owner-agent
  - W-02
  - L-02
milestone: m-1
dependencies:
  - TASK-22
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 22000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-15
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-06
Requirement references: W-02, L-02

Implementation steps:
- Treat WitchOnly and DruidOnly as identity-based body permissions.
- keep projectile blocking separate.
- ensure forbidden route cannot be entered through corners.

Requirement context:
- `W-02` (P0/C): Witch can traverse chasm areas that Druid cannot; Druid can traverse tunnel areas that Witch cannot. These are intrinsic identity permissions, not swapped spell slots.
- `L-02` (P0/C): Split routes must place each character on its appropriate side using identity-exclusive terrain; allow return south to switch sides when needed.

Verification / expected evidence: Four character/terrain combinations plus corner cases.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Witch crosses chasm only.
- [ ] #2 Druid crosses tunnel only.
- [ ] #3 permissions unaffected by ability change.
<!-- AC:END -->
