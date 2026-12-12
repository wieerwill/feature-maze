---
id: TASK-54.2
title: Ensure matching fireballs remove production barriers
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T22:04:26Z'
updated_date: '2026-12-12T22:14:56Z'
labels: []
milestone: m-3
dependencies:
  - TASK-54.1
documentation:
  - requirements.md
modified_files:
  - src/abilities.rs
parent_task_id: TASK-54
priority: high
type: bug
ordinal: 93000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
During manual play on level-001, the player reports that matching red and blue fireballs do not remove the colored barrier or its collision, blocking progress. Preserve TASK-54.1 route rules: after the checkpoint ability exchange, Witch opens the blue gate and Druid opens the red gate from their own character-only routes; projectiles from routes a character cannot enter must not open a gate.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After the checkpoint exchange, Witch matching blue hit removes the blue barrier entity and collision geometry on level-001.
- [x] #2 After the checkpoint exchange, Druid matching red hit removes the red barrier entity and collision geometry on level-001.
- [x] #3 Wrong-color shots and shots from routes the firing character cannot enter leave the barrier and collision intact.
- [x] #4 Regression coverage exercises the authored level-001 barrier and traversal geometry.
- [x] #5 Required project verification passes or unrelated failures are recorded with exact evidence.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a regression using level-001 authored barrier and traversal geometry after ability exchange. 2. Reproduce the reported failure and fix the smallest shared collision or despawn cause while preserving wrong-route protection. 3. Verify matching gates disappear visually and from CollisionGeometry, and invalid shots do not remove them. 4. Run formatting, check, Clippy, workspace tests, locked release build, context refresh, and diff checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Initial runtime investigation: existing synthetic barrier tests passed, including wrong-route protection. Added a production-level regression that loads level-001, fires the matching post-exchange colors from each character route, and checks barrier entities and CollisionGeometry; it passes. The reported failure is not reproduced in the ability resolver at these authored routes, so no runtime logic has been changed yet.

Manual follow-up confirmed that matching blue and red shots hit without bouncing, remove both barriers, and leave both intended routes passable after the checkpoint exchange. The production-map regression exercises both authored barriers and confirms their BarrierState entities and CollisionGeometry entries are removed. Existing wrong-color and wrong-route protection tests pass. No runtime logic change was needed. Full workspace tests reported 143 passed and one unrelated pre-existing failure: world::lifecycle::tests::entering_complete_resets_the_lifecycle_to_the_first_level at src/world/lifecycle.rs:567 expected level-004.tmx but received assets/levels/level-004.tmx.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Verified the matching-shot barrier behavior on the authored level-001 geometry and added production-map regression coverage for removal of both barrier entities and collision entries. Human gameplay confirmed both gates are passable after the checkpoint exchange. Existing wrong-color and wrong-route protections remain covered. Formatting, cargo check, Clippy, locked release build, context refresh, and diff checks passed. The full workspace suite had 143 passes and one unrelated pre-existing lifecycle path assertion failure (expected level-004.tmx, got assets/levels/level-004.tmx). No runtime change was needed.
<!-- SECTION:FINAL_SUMMARY:END -->
