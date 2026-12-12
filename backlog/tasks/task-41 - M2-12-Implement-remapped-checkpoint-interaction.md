---
id: TASK-41
title: M2-12 - Implement remapped checkpoint interaction
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:11:03Z'
updated_date: '2026-12-12T14:39:08Z'
labels:
  - seed-M2-12
  - priority-P0
  - owner-agent
  - F-07
  - S-02
  - I-05
milestone: m-2
dependencies:
  - TASK-40
  - TASK-38
  - TASK-17
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/checkpoint.rs
  - src/features.rs
  - src/main.rs
  - src/world/lifecycle.rs
  - assets/fixtures/level-schema.tmx
  - README.md
priority: high
type: task
ordinal: 40000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-12
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-05
Requirement references: F-07, S-02, I-05

Implementation steps:
- Use semantic Interact and configured range.
- choose nearby eligible checkpoint deterministically.
- enqueue feature.
- set current only after successful transaction.
- prohibit reactivation.

Requirement context:
- `F-07` (P0/C): Checkpoints activate once using remappable interact action, not mere contact; activation is irreversible during forward play.
- `S-02` (P0/D): Start checkpoint does not trigger exchange on initial spawn. Newly activated checkpoint becomes current after applying feature.
- `I-05` (P0/C): Cast and interact are separate semantic actions; their physical button positions may change. Players only execute their own character's actions.

Verification / expected evidence: Interaction range, remap and duplicate tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Walking over does nothing.
- [x] #2 remapped interact works.
- [x] #3 simultaneous presses activate once.
- [x] #4 old checkpoint cannot reactivate.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Consume only mapped semantic Interact edges; select the nearest available authored checkpoint within configured range, breaking distance ties by stable ID.
2. Mark selected checkpoints pending and enqueue their feature requests; after feature application, promote only successful IDs to current/activated and cancel failed pending activations.
3. Extend the disposable schema fixture to two authored checkpoints and paired respawns; test walking, remapped interaction, range, simultaneous requests, success, and no reactivation.
4. Add a fixture manual walkthrough and run the required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented nearest in-range checkpoint selection from mapped Interact edges. Feature application now finalizes pending activations only after successful FeatureApplied notifications; failed transactions return checkpoints to Available. Added the second schema-fixture checkpoint with paired respawns, regression tests for range, remapping, stable tie ordering, simultaneous presses, failure retry, and irreversible activation, plus the README fixture walkthrough. Verification: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (109 passed), just context, and git diff --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Checkpoint interaction uses semantic, remappable Interact; selects the nearest available checkpoint in range with stable-ID tie breaking; and advances current checkpoint only when its feature transaction succeeds. The expanded fixture and seven focused behavior tests pass as part of the 109-test workspace suite. Manual fixture steps are documented in README.md.
<!-- SECTION:FINAL_SUMMARY:END -->
