---
id: TASK-26
title: M1-18 - Implement camera feasibility math
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:23Z'
updated_date: '2026-12-12T10:12:10Z'
labels:
  - seed-M1-18
  - priority-P0
  - owner-agent
  - W-04
  - W-05
  - W-08
milestone: m-1
dependencies:
  - TASK-25
  - TASK-24
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/camera.rs
  - README.md
priority: high
type: task
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-18
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-07
Requirement references: W-04, W-05, W-08

Implementation steps:
- Compute midpoint plus proposed 10% north bias.
- intersect feasible intervals for body extents/margins and level bounds.
- document edge padding policy.

Requirement context:
- `W-04` (P0/C): Shared camera scrolls vertically in both directions; both characters remain visible with margin. No horizontal scrolling or split-screen.
- `W-05` (P0/C): Camera follows midpoint with northward bias: when side by side, players appear slightly below screen center to reveal upcoming terrain.
- `W-08` (P0/D): Constant zoom, fixed horizontal center, letterbox non-16:9 displays; initial north bias 10% of viewport height. Resolve both movement proposals jointly, then clamp camera to feasible visibility interval and level bounds.

Verification / expected evidence: Pure tests for equal Y, separated players, short maps and edges.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Both bodies visible.
- [x] #2 north bias away from bounds.
- [x] #3 camera clamps at ends.
- [x] #4 no invalid interval silently accepted.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a pure camera-feasibility function that computes midpoint plus 10% north bias, intersects both body visibility intervals with level camera bounds, relaxes margins at map edges, and returns an explicit error for impossible constraints.
2. Add a camera follow system using the two spawned players, their body extents, level bounds, and centralized viewport/margin tuning.
3. Test equal-height and separated players, short maps, edge margin relaxation, fixed x/zoom, and impossible intervals; run the full required Nix verification sequence.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented camera_center_y with midpoint plus 10% viewport-height north bias, player body visibility intervals, level camera bounds, boundary margin relaxation, centered short-level behavior, input validation, and explicit impossible-interval errors. Added the gameplay camera-follow system and documented the edge-padding policy in README.md. Verification passed: cargo fmt --all; cargo check --locked; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace --locked (44 passed); just context; git diff --check.

Follow-up from TASK-27: margin relaxation now applies only when level camera bounds block the requested margin. It no longer hides excessive player separation by relaxing margins in the map interior. Verified with the TASK-27 full Nix sequence (46 tests passed).

Runtime startup fix: follow_camera now excludes GameCamera entities from its player Transform query with Without<GameCamera>, resolving Bevy error B0001 observed in the user-provided cargo run log. Added an ECS regression test that initializes and runs the follow system alongside player entities. Required Nix checks pass with 52 tests; cargo run stays active without the panic.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added shared camera following with 10% north bias, intersection of both body visibility intervals, map-bound clamping, margin relaxation at level edges, and centered short-map framing. Invalid inputs and impossible player intervals return explicit errors, which the camera system reports once. README.md documents edge behavior. Full required Nix checks passed with 44 tests; no known follow-up within this task.
<!-- SECTION:FINAL_SUMMARY:END -->
