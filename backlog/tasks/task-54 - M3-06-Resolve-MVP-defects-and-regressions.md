---
id: TASK-54
title: M3-06 - Resolve MVP defects and regressions
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:11:34Z'
updated_date: '2026-12-12T21:20:15Z'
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
modified_files:
  - README.md
  - assets/levels/level-001.tmx
  - src/abilities.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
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
- [x] #1 No known P0 defect or softlock.
- [x] #2 unresolved issues explicitly block or receive human disposition.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Register the mandatory-exchange bypass as a focused P0 defect task with reproduction steps and acceptance criteria.
2. Adjust only the production Gameplay/Traversal/Collision objects needed to make the swap mandatory and prevent cross-route shots, preserving existing tile art and map chain.
3. Add a production-map regression check for pre-swap blockage, post-swap route access, checkpoint access, retreat and gate line-of-sight.
4. Run formatting, check, Clippy, workspace tests, locked release build and context refresh; re-run the Task-51 scenario matrix.
5. Record evidence and close the defect, Task-51, then Task-54 through the Backlog CLI.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Scope uses the user's prior authorization for minimal object edits to the existing production maps. Repro from Task-51: on level-001 at commit 0087bd6, both characters can reach goal with gates active; Druid can shoot blue gate from (80,296) and Witch can shoot red gate from (400,960).

Resolved the sole reproduced P0 defect as TASK-54.1. The updated level-001 route regression, projectile traversal collision regression, all 142 workspace tests, format/check/Clippy, locked release build, Tiled parsing for levels 001-004, just context, and git diff --check passed. No known P0 defect or softlock remains in the verified scenarios. Human disposition: the changed gate layout has not yet had a fresh hands-on playthrough, so Milestone 3 sign-off must wait for that confirmation.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The reproduced mandatory-exchange bypass is fixed and automated verification passed. Fresh human playtesting of the changed gate layout remains an explicit Milestone 3 sign-off blocker.
<!-- SECTION:FINAL_SUMMARY:END -->
