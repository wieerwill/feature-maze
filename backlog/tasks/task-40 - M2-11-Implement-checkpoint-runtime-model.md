---
id: TASK-40
title: M2-11 - Implement checkpoint runtime model
status: To Do
assignee: []
created_date: '2026-12-11T22:11:00Z'
labels:
  - seed-M2-11
  - priority-P0
  - owner-agent
  - S-01
  - S-02
milestone: m-2
dependencies:
  - TASK-36
  - TASK-14
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 39000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-11
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-05
Requirement references: S-01, S-02

Implementation steps:
- Load multiple authored checkpoints.
- implicit start checkpoint active with three charges.
- track current ID and activation state.
- reserve post-feature snapshot boundary without death implementation.

Requirement context:
- `S-01` (P0/C): Multiple checkpoints per level supported, placed in Tiled. Start position is an implicit checkpoint with three revives.
- `S-02` (P0/D): Start checkpoint does not trigger exchange on initial spawn. Newly activated checkpoint becomes current after applying feature.

Verification / expected evidence: Fixture with two checkpoints and start state assertions.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Start does not exchange.
- [ ] #2 multiple checkpoints distinct.
- [ ] #3 current ID stable and charges initialized.
<!-- AC:END -->
