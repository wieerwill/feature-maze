---
id: TASK-39
title: M2-10 - Implement visible one-shot traps
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:58Z'
updated_date: '2026-12-12T14:18:42Z'
labels:
  - seed-M2-10
  - priority-P0
  - owner-agent
  - F-06
  - F-01
milestone: m-2
dependencies:
  - TASK-38
  - TASK-22
documentation:
  - requirements.md
  - README.md
modified_files:
  - README.md
  - src/features.rs
  - src/player/mod.rs
  - src/world/lifecycle.rs
priority: high
type: task
ordinal: 38000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-10
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-04
Requirement references: F-06, F-01

Implementation steps:
- Spawn visible nonzero trigger area.
- detect entry along movement path.
- enqueue feature for either player.
- mark consumed only on successful activation.

Requirement context:
- `F-06` (P0/C): Visible traps activate once when either player enters. Simultaneous entry must not activate twice.
- `F-01` (P0/C): Features are predefined by level design, not random. Reproducibility enables puzzle design and testing.

Verification / expected evidence: Crossing, re-entry and arrival order tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Either player triggers once.
- [x] #2 simultaneous crossing deduplicated.
- [x] #3 re-entry does nothing.
- [x] #4 no tunneling through trigger.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Record each player's resolved movement segment and spawn authored traps as visible, nonzero one-shot trigger entities.
2. Sweep each player body across trap bounds after movement and enqueue one stable trigger request when either player enters.
3. Mark a trap consumed only after a matching FeatureApplied message confirms commit.
4. Test either player, simultaneous contact, fast crossing, re-entry, and failed activation; document a manual fixture check and run required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Authored Trap objects now spawn as visible purple sprites sized to their validated bounds and carry one-shot state. Player movement records resolved start/end segments; trap detection sweeps each player body across the trigger rectangle, enqueues once if either enters, and consumes only after a matching FeatureApplied notification. Regression tests cover either player crossing, simultaneous contact, high-speed crossing, re-entry, unsuccessful activation, movement segment capture, and visible nonzero sprite dimensions. Manual fixture steps are in README. Verification: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (97 passed), just context, and git diff --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented visible authored one-shot traps with swept player-body entry detection and successful-commit consumption. Either player can activate a trap; simultaneous contact produces one transaction, high-speed crossing is detected, and consumed traps ignore re-entry. Added fixture walkthrough and verified with required formatting, check, strict Clippy, 97 workspace tests, context refresh, and diff check.
<!-- SECTION:FINAL_SUMMARY:END -->
