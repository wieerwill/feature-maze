---
id: TASK-3
title: M0-02 - Reconcile and import task ledger
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:27Z'
updated_date: '2026-12-11T22:29:23Z'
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
modified_files:
  - backlog/tasks/task-3 - M0-02-Reconcile-and-import-task-ledger.md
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
- [x] #1 Every seed maps to one actual ID.
- [x] #2 dependencies resolve.
- [x] #3 no duplicates.
- [x] #4 completed legacy work retains evidence and is rechecked against expanded criteria.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect the imported ledger through its JSON task and milestone views.
2. Verify all 68 seed mappings, acceptance criteria, milestone assignments, uniqueness, dependency resolution, and current ready tasks.
3. Record the pre-import empty ledger and verification results, then check each acceptance criterion and finalize.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Ledger import verification (2026-12-11):
- Before import, the CLI task list and milestone list were both empty; no completed legacy work or verification evidence existed to migrate.
- Current JSON inventory contains 68 tasks and exactly one unique seed label for every expected seed M0-01 through M5-05. Actual IDs are visible in task titles and seed labels.
- All 68 tasks have acceptance criteria; every dependency points to an existing task ID. Milestone counts match M0=7, M1=21, M2=19, M3=7, M4=9, M5=5.
- Every task was read back from the CLI before its seed section was removed. No individual task sections remain in root backlog.md; the requirement/migration indices remain.
- After M0-01 completed and while M0-02 is In Progress, the CLI reports TASK-4 (M0-03) as ready.
- Ledger verification used CLI JSON assertions; no source-code tests apply to this task.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Imported the 68-task plan and six milestones through the CLI. Verified each seed maps to one task, all dependencies resolve, milestone counts match the plan, and no pre-existing completed history needed migration. Individual seed sections were removed after task read-back.
<!-- SECTION:FINAL_SUMMARY:END -->
