---
id: TASK-38
title: M2-09 - Order and deduplicate trigger requests
status: To Do
assignee: []
created_date: '2026-12-11T22:10:55Z'
labels:
  - seed-M2-09
  - priority-P0
  - owner-agent
  - F-11
  - F-01
milestone: m-2
dependencies:
  - TASK-37
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 37000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-09
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-03
Requirement references: F-11, F-01

Implementation steps:
- Collect trigger requests before applying.
- deduplicate same stable object ID.
- sort distinct requests deterministically.
- document conflict behavior and commit order.

Requirement context:
- `F-11` (P0/D): Atomic both-player transaction; stable trigger-ID order for simultaneous distinct features; deduplicate same trigger.
- `F-01` (P0/C): Features are predefined by level design, not random. Reproducibility enables puzzle design and testing.

Verification / expected evidence: Reverse input order and compare resulting state/event sequence.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Both players touching same trigger produce one transaction.
- [ ] #2 distinct same-tick requests replay identically.
<!-- AC:END -->
