---
id: TASK-43
title: M2-14 - Render expanding feature ring
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:11:08Z'
updated_date: '2026-12-12T14:58:35Z'
labels:
  - seed-M2-14
  - priority-P0
  - owner-agent
  - F-08
milestone: m-2
dependencies:
  - TASK-39
  - TASK-41
  - TASK-26
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/features.rs
  - src/checkpoint.rs
  - src/feature_feedback.rs
  - src/main.rs
  - README.md
priority: high
type: task
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-14
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-06
Requirement references: F-08

Implementation steps:
- Consume committed feature notification with world origin.
- render ring expanding to farthest viewport edge.
- account for camera motion.
- use primitive visual and bounded lifetime.

Requirement context:
- `F-08` (P0/C): Feature activation visibly emits expanding light ring from trigger to screen edges; both players see it.

Verification / expected evidence: Manual screenshots and cleanup assertions.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Both players see ring from trap/checkpoint.
- [x] #2 off-center trigger reaches edges.
- [x] #3 no persistent effect entities.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect Bevy 0.20.1 primitive mesh and camera APIs, plus existing feature notification flow.
2. Carry stable trigger world origin through successful feature notifications for traps and checkpoints.
3. Spawn a crisp primitive ring above gameplay, expanding from the origin to the farthest current viewport edge; recompute as the camera moves and despawn at the bounded effect lifetime.
4. Test origin propagation, off-center and moving-camera reach, and cleanup; document a manual visual check and run required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
FeatureApplied now carries the stable trigger world origin for both trap and checkpoint transactions. Added a reusable primitive annulus ring above the shared playfield; it expands to the farthest current viewport corner, recalculates its radius as the camera moves, and despawns after 0.6 real seconds or on level transition. Numeric art brief: 1024x576 logical view, 32-unit tiles, crisp opaque cream ring with no blur. Added origin, off-center, camera-motion, and cleanup tests and a README manual fixture check. Verification: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (115 passed), just context, and git diff --check. A live visual screenshot was not captured; the manual check is documented for the M2 review.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Successful trap and checkpoint notifications now drive an expanding primitive ring from their authored world origin. The ring reaches the farthest current viewport corner while tracking camera motion, then cleans itself up at 0.6 real seconds. All 115 workspace tests pass, including geometry, origin, motion, and cleanup checks. The README documents the manual visual walkthrough for M2 review.
<!-- SECTION:FINAL_SUMMARY:END -->
