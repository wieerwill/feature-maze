---
id: TASK-3
title: M0-02 - Reconcile and import task ledger
status: To Do
assignee: []
created_date: '2026-12-11T22:09:27Z'
labels:
  - seed-M0-02
  - priority-P0
  - owner-agent
  - E-08
  - E-07
milestone: m-0
dependencies:
  - TASK-2
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M0-02
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M0-01
Requirement references: E-08, E-07

Implementation steps:
- Read installed agent instructions and command help.
- initialize only if absent.
- create milestones and tasks with seed labels, criteria and dependencies.
- reconcile existing tasks without losing history.

Requirement context:
- `E-08` (P0/C): Use Backlog.md CLI for all tracked records; run `backlog agent-instructions` before tracked work; no direct edits under backlog/.
- `E-07` (P0/C): Agent follows AGENTS.md and README.md, small tasks/diffs, preserves AI context and optional tooling.

Verification / expected evidence: Export board and seed-to-ID mapping; inspect ready tasks.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every seed maps to one actual ID.
- [ ] #2 dependencies resolve.
- [ ] #3 no duplicates.
- [ ] #4 completed legacy work retains evidence and is rechecked against expanded criteria.
<!-- AC:END -->
