---
id: TASK-31
title: M2-02 - Implement mana and cooldown
status: To Do
assignee: []
created_date: '2026-12-11T22:10:38Z'
labels:
  - seed-M2-02
  - priority-P0
  - owner-agent
  - A-04
  - A-05
  - A-08
milestone: m-2
dependencies:
  - TASK-30
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 30000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-02
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-01
Requirement references: A-04, A-05, A-08

Implementation steps:
- Track independent pools, full start, 10-point cost, 3 points per gameplay second, 100 cap, 0.5s cooldown.
- validate before spending.
- no cost for interact.

Requirement context:
- `A-04` (P0/C): Separate mana pools, maximum 100%; each successful shot costs 10 percentage points, regeneration 3 points per second; cannot cast below 10.
- `A-05` (P0/C): Cast cooldown 0.5 seconds, adjustable later.
- `A-08` (P0/D): Mana starts full, regeneration and cooldown use gameplay time; pause freezes them, slow motion scales them. Swap does not reset or exchange mana/cooldown. No auto-fire; interaction costs no mana.

Verification / expected evidence: Boundary and delta tests, independent pools.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Reject below 10 or during cooldown without spending.
- [ ] #2 exact threshold works.
- [ ] #3 pause freezes.
- [ ] #4 swap cannot reset pools.
<!-- AC:END -->
