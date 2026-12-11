---
id: TASK-19
title: M1-11 - Implement release and neutral gating
status: To Do
assignee: []
created_date: '2026-12-11T22:10:07Z'
labels:
  - seed-M1-11
  - priority-P0
  - owner-agent
  - I-09
  - I-10
milestone: m-1
dependencies:
  - TASK-18
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 18000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-11
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-04
Requirement references: I-09, I-10

Implementation steps:
- Track mapping revision and held physical controls.
- clear pending intents on revision change.
- gate both devices until relevant release/neutral.
- require fresh action edge.

Requirement context:
- `I-09` (P0/C): Movement and actions held during a feature change must be released before reinterpretation; analog controls must return to neutral.
- `I-10` (P0/D): Conservatively gate all gameplay controls on both devices at exchange; clear stale intents and require fresh action edges.

Verification / expected evidence: Tests for simultaneous held movement/actions and repeated changes.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Held stick, D-pad, key and button cannot act under new mapping.
- [ ] #2 fresh input works.
- [ ] #3 no stale edge crosses revision.
<!-- AC:END -->
