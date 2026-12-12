---
id: TASK-24
title: M1-16 - Resolve player-player collisions
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:19Z'
updated_date: '2026-12-12T09:31:14Z'
labels:
  - seed-M1-16
  - priority-P0
  - owner-agent
  - W-01
  - W-09
milestone: m-1
dependencies:
  - TASK-23
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/player/mod.rs
  - README.md
priority: high
type: task
ordinal: 23000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-16
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-06
Requirement references: W-01, W-09

Implementation steps:
- Resolve simultaneous movement proposals deterministically.
- prevent overlap, allow separation and sliding.
- avoid ECS iteration order advantage.

Requirement context:
- `W-01` (P0/C): Equal movement speed; players collide with each other and solid obstacles.
- `W-09` (P0/D): Frame-rate-independent movement, simple collision geometry, no tunneling or corner penetration; avoid player collision deadlocks.

Verification / expected evidence: Symmetric collision tests with reversed iteration order.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Head-on contact blocks both.
- [x] #2 retreat possible.
- [x] #3 no persistent overlap or narrow-passage deadlock.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Snapshot both players by stable PlayerId and form their gameplay-time movement proposals.
2. Advance both proposals in bounded steps against static geometry, clipping both at first AABB contact without ECS iteration-order dependence.
3. Test symmetric head-on blocking, retreat/separation, repeat updates without overlap, and reversed proposal order; then run all required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Acceptance evidence: #1 head-on proposals at body contact leave both players at the same non-overlapping positions. #2 a retreating player separates from a stationary partner; movement into contact does not deadlock retreat. #3 ten repeated opposing updates preserve the contact gap without overlap, and reversing proposal order returns identical player-specific positions. The ECS system sorts snapshots by stable PlayerId before joint resolution. Verification passed: cargo fmt --all; cargo check --locked; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace --locked (37 passed); just context; git diff --check. Manual interactive verification was unavailable because this environment has no capturable display; README now documents the two-keyboard collision procedure.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Movement now resolves both stable player proposals jointly in deterministic PlayerId order and clips them at first body contact while preserving independent static collision handling. Tests cover head-on blocking, retreat, repeated contact without overlap, and reversed proposal order. Required Nix checks passed (37 tests); manual display verification remains unavailable in this environment.
<!-- SECTION:FINAL_SUMMARY:END -->
