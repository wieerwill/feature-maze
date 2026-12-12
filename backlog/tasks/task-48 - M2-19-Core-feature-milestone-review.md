---
id: TASK-48
title: M2-19 - Core feature milestone review
status: Done
assignee: []
created_date: '2026-12-11T22:11:20Z'
updated_date: '2026-12-12T17:48:17Z'
labels:
  - seed-M2-19
  - priority-P0
  - owner-agent
  - G-04
  - F-13
  - A-04
  - F-08
  - F-09
milestone: m-2
dependencies:
  - TASK-42
  - TASK-43
  - TASK-44
  - TASK-46
  - TASK-47
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/world/lifecycle.rs
priority: high
type: task
ordinal: 47000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-19
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-09
Requirement references: G-04, F-13, A-04, F-08, F-09

Implementation steps:
- Run disposable fixture through cast, barriers, trap, checkpoint, combined swap, HUD, goal and reset.
- verify no stale input or timing regression.

Requirement context:
- `G-04` (P0/C): MVP contains one complete manually authored level, two players, movement, collision, camera, abilities, mana, feature triggers, checkpoint activation, HUD and goal.
- `F-13` (P0/C): At least one feature must be necessary to progress, not simply cosmetic or avoidable.
- `A-04` (P0/C): Separate mana pools, maximum 100%; each successful shot costs 10 percentage points, regeneration 3 points per second; cannot cast below 10.
- `F-08` (P0/C): Feature activation visibly emits expanding light ring from trigger to screen edges; both players see it.
- `F-09` (P0/C): Slow-motion movement during exchange, not a full stop.

Verification / expected evidence: Fixture run evidence and automated regression results.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.

## M3 - Human-authored first level and MVP validation

**Exit gate:** M3-07. Human-authored level completed without debug; mandatory swap and P0 evidence reviewed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 M2 gate demonstrates complete feature loop.
- [x] #2 failures recorded before production integration.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Audit closed M2 implementation tasks, automated regressions, README fixture instructions, and release gating.
2. Run the disposable level-schema fixture end-to-end for casting, barriers, trap, checkpoint, combined feature effects, HUD, simultaneous goal, and repeated reset; record observed failures before production-level work.
3. Close the gate only after the fixture review and human acceptance are recorded.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Automated evidence collected: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (131 passed), cargo build --release --no-default-features --locked, just context, and git diff --check. Task tests cover casting and mana, barrier hits/reflection, ordered atomic feature transactions, trap/checkpoint activation, slow motion, feedback ring geometry/cleanup, HUD mapping, simultaneous goal completion, and repeated reset state restoration. README documents disposable level-schema fixture walkthroughs and development diagnostics.

Pending gate evidence: the interactive fixture walkthrough and visual/human review were not run in this environment. No unresolved automated failures remain; the first reset test run had two test setup/expectation failures that were corrected before the final passing suite. Acceptance criteria remain unchecked until the fixture run is reviewed.

Ran the fixture-focused lifecycle subset in the Nix shell: cargo test --workspace world::lifecycle::tests (5 passed, 0 failed). This confirms fixture validation, spawn/reset entity cleanup, and loading failure handling; it does not replace the required rendered gameplay walkthrough or human review.

Added a headless end-to-end regression using the validated disposable level-schema fixture and production feature, checkpoint, slow-motion, ability, goal, HUD, debug, and lifecycle systems. It verifies simultaneous trap and checkpoint effects, swapped slots and movement, stale cast clearing and neutral gating, slow motion and reset timing, HUD ability/mana/movement text, wrong-color reflection and matching barrier removal, simultaneous goal completion, and two R-key resets restoring fixture state without duplicates. Final verification passed: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (132 passed), just context, and git diff --check. Initial test compilation and a Clippy argument-count issue were corrected before this passing run. Interactive visual review of the rendered ring and shared view remains pending; acceptance criteria remain unchecked.

Human review: the user explicitly accepted TASK-48 and both subtasks as done and reviewed. M2 gate is closed; Milestone 3 is the next phase after upstream integration.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The M2 core-feature gate was reviewed and accepted by the user after automated full-loop fixture coverage and the default-level trap walkthrough were added. All acceptance criteria are checked. The known startup monitor warning tradeoff is recorded in TASK-48.2. Milestone 3 follows upstream integration.
<!-- SECTION:FINAL_SUMMARY:END -->
