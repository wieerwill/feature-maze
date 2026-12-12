---
id: TASK-40
title: M2-11 - Implement checkpoint runtime model
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:11:00Z'
updated_date: '2026-12-12T14:25:53Z'
labels:
  - seed-M2-11
  - priority-P0
  - owner-agent
  - S-01
  - S-02
milestone: m-2
dependencies:
  - TASK-36
  - TASK-14
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/checkpoint.rs
  - src/main.rs
  - src/world/lifecycle.rs
priority: high
type: task
ordinal: 39000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-11
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-05
Requirement references: S-01, S-02

Implementation steps:
- Load multiple authored checkpoints.
- implicit start checkpoint active with three charges.
- track current ID and activation state.
- reserve post-feature snapshot boundary without death implementation.

Requirement context:
- `S-01` (P0/C): Multiple checkpoints per level supported, placed in Tiled. Start position is an implicit checkpoint with three revives.
- `S-02` (P0/D): Start checkpoint does not trigger exchange on initial spawn. Newly activated checkpoint becomes current after applying feature.

Verification / expected evidence: Fixture with two checkpoints and start state assertions.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Start does not exchange.
- [x] #2 multiple checkpoints distinct.
- [x] #3 current ID stable and charges initialized.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a checkpoint runtime resource with an implicit active Start ID, three initial charges, per-authored-ID activation states, and a pending post-feature snapshot boundary.
2. Populate the runtime and distinct checkpoint entities from every validated LevelDefinition checkpoint during load, without applying a feature at start.
3. Test start initialization, two distinct authored checkpoints, activation state transitions, stable current ID, charges, and the post-feature snapshot boundary.
4. Run required formatting, checks, tests, and context refresh.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added CheckpointRuntime with implicit Start current ID, three charges, stable-ID activation states, and a post-feature snapshot-pending boundary. Level loading resets the runtime from the validated definition; every authored checkpoint also spawns a distinct AuthoredCheckpoint component. The start reset schedules no feature activation. Regression tests cover Start/charge initialization, two distinct authored IDs, current changes only after feature success, snapshot boundary clearing, no reactivation, and lifecycle spawning. Verification: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (102 passed), just context, and git diff --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented the checkpoint runtime model. Each load starts at the implicit Start checkpoint with three charges and records authored checkpoints by stable ID. A checkpoint only becomes current after successful feature application, and that transition raises the post-feature snapshot-pending boundary. Verified with required formatting, check, strict Clippy, 102 workspace tests, context refresh, and diff check.
<!-- SECTION:FINAL_SUMMARY:END -->
