---
id: TASK-22
title: M1-14 - Resolve static collisions and world bounds
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:14Z'
updated_date: '2026-12-12T09:20:44Z'
labels:
  - seed-M1-14
  - priority-P0
  - owner-agent
  - W-01
  - W-03
  - W-09
milestone: m-1
dependencies:
  - TASK-21
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/player/mod.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
  - README.md
priority: high
type: task
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-14
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-06
Requirement references: W-01, W-03, W-09

Implementation steps:
- Implement simple swept or bounded-step AABB collision against authored solids and map bounds.
- allow sliding and southward backtracking.

Requirement context:
- `W-01` (P0/C): Equal movement speed; players collide with each other and solid obstacles.
- `W-03` (P0/C): Fixed world width, variable level height; left/right boundaries cannot be crossed. Backtracking south is always possible.
- `W-09` (P0/D): Frame-rate-independent movement, simple collision geometry, no tunneling or corner penetration; avoid player collision deadlocks.

Verification / expected evidence: Wall, corner, low-frame-rate and backtracking tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No tunneling at tested maximum speed.
- [x] #2 no diagonal corner penetration.
- [x] #3 walls and bounds block.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Expose active collision geometry (finite centered map bounds and authored Solid rectangles) from each validated definition, and clear it with level lifecycle.
2. Resolve player movement by swept axis-aligned body extents against bounds and solids, retaining tangential sliding and southward movement where clear.
3. Test high-speed walls, diagonal corner contact, bounds, and open backtracking, then run all required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Acceptance evidence: #1 a single 1000-unit movement delta against an authored solid stops at the body boundary, proving no tunneling in the tested case. #2 a large diagonal intent against a solid corner remains non-overlapping and slides along the clear edge using body-sized bounded substeps. #3 the fixture geometry test confirms centered map bounds and authored Solid rectangles; movement tests stop at both horizontal world bounds and a wall while allowing open southward backtracking. Verification passed: cargo fmt --all; cargo check --locked; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace --locked (33 passed); just context; git diff --check. Manual interactive verification was unavailable because this environment has no capturable display; README now documents the fixture procedure. An initial diagonal corner test caught tunneling in unbounded axis resolution; bounded body-sized substeps fixed it and the full sequence passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added collision geometry from each validated level and lifecycle-managed it with the active map. Player movement now uses body-sized bounded AABB steps against authored solids and centered map bounds, preventing tested wall and diagonal-corner tunneling while preserving sliding and open southward travel. Added geometry and movement tests plus README manual steps. Required Nix checks passed (33 tests). Interactive visual verification remains unavailable in this no-display environment.
<!-- SECTION:FINAL_SUMMARY:END -->
