---
id: TASK-35
title: M2-06 - Implement bounded wrong-color reflection
status: To Do
assignee: []
created_date: '2026-12-11T22:10:48Z'
labels:
  - seed-M2-06
  - priority-P0
  - owner-agent
  - A-06
  - A-07
milestone: m-2
dependencies:
  - TASK-34
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 34000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-06
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-02
Requirement references: A-06, A-07

Implementation steps:
- Record Q28 ambiguity.
- provisionally use explicit bounce wording, one reflection then despawn on next solid hit.
- offset from contact to avoid repeated overlap.
- no refund.

Requirement context:
- `A-06` (P0/O): Q28 contains conflicting choice A (disappear) and explicit wording 'bounce'. Prior design provisionally prioritizes bounce; confirm before final balancing.
- `A-07` (P0/D): One wrong-color reflection, then despawn on next solid hit; bounded lifetime/range (initial range proposal 12 tiles), ordinary walls stop shots, no refund.

Verification / expected evidence: Reflection angle/contact tests and decision record.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Wrong-color shot reflects once.
- [ ] #2 lifetime remains bounded.
- [ ] #3 no repeated collision loop.
- [ ] #4 unresolved approval visible.
<!-- AC:END -->
