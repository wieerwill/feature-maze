---
id: TASK-54
title: M3-06 - Resolve MVP defects and regressions
status: To Do
assignee: []
created_date: '2026-12-11T22:11:34Z'
labels:
  - seed-M3-06
  - priority-P0
  - owner-agent
  - G-04
  - G-05
  - E-09
  - E-10
milestone: m-3
dependencies:
  - TASK-53
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 53000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M3-06
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M3-03
Requirement references: G-04, G-05, E-09, E-10

Implementation steps:
- Create separate CLI defect tasks for each reproducible P0 issue.
- fix scoped causes.
- rerun affected tests and full critical path.
- no optional scope expansion.

Requirement context:
- `G-04` (P0/C): MVP contains one complete manually authored level, two players, movement, collision, camera, abilities, mana, feature triggers, checkpoint activation, HUD and goal.
- `G-05` (P0/C): No enemies, countdown, final graphics or full death/restore required for MVP. Do not let optional work delay core testing.
- `E-09` (P0/C): After Rust edits run `cargo fmt --all`, `cargo check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` in order. Quote exact failures.
- `E-10` (P0/D): Add unit/regression tests, run `cargo test`, locked release build `cargo build --release --no-default-features --locked`, refresh `just context`.

Verification / expected evidence: Defect IDs, before/after reproduction and test logs.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No known P0 defect or softlock.
- [ ] #2 unresolved issues explicitly block or receive human disposition.
<!-- AC:END -->
