---
id: TASK-27
title: M1-19 - Enforce joint movement separation
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:26Z'
updated_date: '2026-12-12T09:55:50Z'
labels:
  - seed-M1-19
  - priority-P0
  - owner-agent
  - W-06
  - W-04
  - W-09
milestone: m-1
dependencies:
  - TASK-26
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/player/mod.rs
  - src/camera.rs
priority: high
type: task
ordinal: 26000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-19
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-07
Requirement references: W-06, W-04, W-09

Implementation steps:
- Constrain both collision-resolved movement proposals jointly to visibility limits.
- reject only outward excess.
- recheck collision after constraint.
- update camera from accepted positions.

Requirement context:
- `W-06` (P0/C): At maximum vertical separation, block movement farther apart but allow movement toward each other. Do not drag or teleport either player.
- `W-04` (P0/C): Shared camera scrolls vertically in both directions; both characters remain visible with margin. No horizontal scrolling or split-screen.
- `W-09` (P0/D): Frame-rate-independent movement, simple collision geometry, no tunneling or corner penetration; avoid player collision deadlocks.

Verification / expected evidence: Maximum separation tests including walls and opposite directions.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Simultaneous outward movement never hides either player.
- [x] #2 reunion and backtracking possible.
- [x] #3 no drag or teleport.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reuse camera feasibility constraints in paired movement and, only when a proposed step would make both players unframeable, remove the outward vertical portion of movement while preserving inward and horizontal motion.
2. Re-run static/world collision and player collision resolution after applying the visibility constraint; let the existing camera phase follow the accepted positions.
3. Add tests for simultaneous outward movement, reunion/backtracking, wall interaction, and no teleporting; run the full required Nix verification sequence.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Paired movement now checks camera feasibility on each collision-resolved substep. When needed, a bounded search clips only outward vertical motion to the greatest frameable amount; horizontal/inward motion is retained, and wall, world-bound, and player collision resolution runs again after constraint. Tests cover simultaneous outward travel at the maximum margin-based separation, inward reunion, wall collision after constraint, and bounded displacement. Full Nix verification passed: cargo fmt --all; cargo check --locked; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace --locked (46 passed); just context; git diff --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Joint movement now clips only outward vertical movement when needed to preserve camera feasibility, while retaining horizontal and inward movement. It rechecks static and player collisions after clipping. Tests cover max separation, reunion, wall interaction, and no teleporting; the full required Nix sequence passed with 46 tests.
<!-- SECTION:FINAL_SUMMARY:END -->
