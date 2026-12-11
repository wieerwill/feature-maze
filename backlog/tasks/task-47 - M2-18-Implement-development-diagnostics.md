---
id: TASK-47
title: M2-18 - Implement development diagnostics
status: To Do
assignee: []
created_date: '2026-12-11T22:11:18Z'
labels:
  - seed-M2-18
  - priority-P0
  - owner-agent
  - E-12
milestone: m-2
dependencies:
  - TASK-46
  - TASK-37
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 46000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-18
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-09
Requirement references: E-12

Implementation steps:
- Expose mapping/ability test commands, collider overlay and reset via production APIs.
- document bindings.
- compile or gate out cheats in release.

Requirement context:
- `E-12` (P0/D): Development-only debug controls reuse production feature/reset APIs; no release cheats.

Verification / expected evidence: Debug and release smoke checks.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Debug actions use same transaction/reset path.
- [ ] #2 release cannot invoke cheats.
<!-- AC:END -->
