---
id: TASK-21
title: M1-13 - Implement movement and facing
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:11Z'
updated_date: '2026-12-12T09:13:56Z'
labels:
  - seed-M1-13
  - priority-P0
  - owner-agent
  - W-01
  - W-09
  - A-03
  - A-09
milestone: m-1
dependencies:
  - TASK-20
  - TASK-19
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/player/mod.rs
  - src/input/mapping.rs
  - src/world/lifecycle.rs
  - src/main.rs
  - README.md
priority: high
type: task
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-13
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-05
Requirement references: W-01, W-09, A-03, A-09

Implementation steps:
- Integrate semantic movement using gameplay delta.
- equal speed.
- default facing north, update from last nonzero mapped intent.
- retain facing when stationary.

Requirement context:
- `W-01` (P0/C): Equal movement speed; players collide with each other and solid obstacles.
- `W-09` (P0/D): Frame-rate-independent movement, simple collision geometry, no tunneling or corner penetration; avoid player collision deadlocks.
- `A-03` (P0/C): Shoot in last movement direction. Projectiles do not hit the other player.
- `A-09` (P0/D): Facing defaults north; update from last nonzero mapped movement intent.

Verification / expected evidence: Movement and facing tests with multiple delta sequences.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Independent simultaneous movement.
- [x] #2 normalized diagonal speed.
- [x] #3 consistent travel across frame rates.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a player plugin that consumes mapped intents in the ordered MovementAndCollision set and applies gameplay-time displacement at shared configured speed.
2. Add a north-default facing component updated only by nonzero mapped intent, retaining facing at rest.
3. Add deterministic tests for independent player updates, normalized diagonal travel, retained facing, and equal distance over different delta sequences; then run the required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Acceptance evidence: #1 ECS movement test ran both stable player identities in one update using independent mapped intents and asserted independent positions. #2 normalized diagonal intent traveled 128 world units in one second, matching cardinal distance; existing keyboard/gamepad input tests confirm diagonal normalization. #3 the same movement traveled equivalent distance over one 1-second step and sixty 1/60-second steps within 0.001 units. PlayerFacing defaults north, updates from nonzero intent, and remains unchanged at rest; fixture lifecycle assertions verify both spawned players receive north-facing state. Verification passed: cargo fmt --all; cargo check --locked; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace --locked (30 passed); just context; git diff --check. The first run caught exact float comparison noise in a test; tolerance corrected it and the full sequence passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented independent player movement from mapped intents using virtual gameplay delta and configured tile speed. Added north-default, last-intent facing with retention at rest, fixture assertions, manual movement instructions, and tests for simultaneous input, diagonal speed, and frame-rate consistency. Required Nix verification passed (30 tests).
<!-- SECTION:FINAL_SUMMARY:END -->
