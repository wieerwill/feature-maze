---
id: TASK-51
title: M3-03 - Verify mandatory exchange and route safety
status: To Do
assignee: []
created_date: '2026-12-11T22:11:27Z'
labels:
  - seed-M3-03
  - priority-P0
  - owner-agent
  - F-13
  - L-02
  - L-03
  - L-05
milestone: m-3
dependencies:
  - TASK-50
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 50000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M3-03
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M3-02
Requirement references: F-13, L-02, L-03, L-05

Implementation steps:
- Attempt wrong-side entry, cross-corridor shots, bypass without swap, early/late activation, both arrival orders, retreat, mana depletion and camera separation.
- report reproducible defects.

Requirement context:
- `F-13` (P0/C): At least one feature must be necessary to progress, not simply cosmetic or avoidable.
- `L-02` (P0/C): Split routes must place each character on its appropriate side using identity-exclusive terrain; allow return south to switch sides when needed.
- `L-03` (P0/C): Design split puzzles so both characters can occupy separate routes and swap abilities when necessary. No irreversible wrong-side softlock.
- `L-05` (P0/D): Prevent cross-corridor projectile bypass, ensure checkpoint reachable before blocked gates, routes compatible with camera separation, enough space for both colliding bodies.

Verification / expected evidence: Scenario matrix with expected/actual and map revision.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Cannot finish without required feature.
- [ ] #2 can finish with it.
- [ ] #3 no known irreversible wrong-side or camera softlock.
<!-- AC:END -->
