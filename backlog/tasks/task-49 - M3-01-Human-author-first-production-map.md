---
id: TASK-49
title: 'M3-01 - Human: author first production map'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:11:23Z'
updated_date: '2026-12-12T20:26:06Z'
labels:
  - seed-M3-01
  - priority-P0
  - owner-human
  - L-01
  - L-02
  - L-03
  - L-04
  - L-05
  - G-03
milestone: m-3
dependencies:
  - TASK-11
documentation:
  - requirements.md
  - README.md
modified_files:
  - README.md
  - requirements.md
  - assets/fixtures/README.md
  - assets/tilesets/README.md
  - assets/levels/level-001.tmx
  - assets/levels/level-002.tmx
  - assets/levels/level-003.tmx
  - assets/levels/level-004.tmx
  - src/camera.rs
  - src/goal.rs
  - src/player/mod.rs
  - src/world.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
priority: high
type: task
ordinal: 48000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M3-01
Priority: P0
Owner: Human
Legacy parent: M3-01
Requirement references: L-01, L-02, L-03, L-04, L-05, G-03

Implementation steps:
- Human designers create TMX/TSX/assets with safe intro, colored barriers, exclusive split, reversed gates, reachable checkpoint, visible trap and reunion goal.
- preserve return paths and solid corridor separation.

Requirement context:
- `L-01` (P0/C): Humans manually author production maps in Tiled, raster-based obstacles. Agent implements loading and integration, not production level design.
- `L-02` (P0/C): Split routes must place each character on its appropriate side using identity-exclusive terrain; allow return south to switch sides when needed.
- `L-03` (P0/C): Design split puzzles so both characters can occupy separate routes and swap abilities when necessary. No irreversible wrong-side softlock.
- `L-04` (P0/D): First level: safe introduction, colored barriers, exclusive split with reversed-color barriers and reachable checkpoint, movement trap, reunion and goal.
- `L-05` (P0/D): Prevent cross-corridor projectile bypass, ensure checkpoint reachable before blocked gates, routes compatible with camera separation, enough space for both colliding bodies.
- `G-03` (P0/C): Forest/grass setting; travel north through trees and bushes. Primitive, angular, low-color visuals are acceptable for MVP.

Verification / expected evidence: Human map review and asset paths.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Map committed by humans.
- [x] #2 both routes and goal accommodate bodies.
- [x] #3 agent never overwrites production map.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Promote the existing level-001 through level-004 TMX maps into assets/levels, preserving their tile layers, collision layouts, IDs, starts, and destination chain.
2. Add only the level-001 gameplay objects needed for the reviewed first-level puzzle: opposite-color barriers on the character-exclusive passages, a swap_abilities checkpoint, and paired safe respawn points.
3. Update production-map paths, tests, and authoring documentation; keep level-schema and malformed maps in assets/fixtures.
4. Verify the production chain and first-level object geometry with automated tests, run the required Nix formatting/check/clippy/test sequence, then record evidence and finalize this task.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Rechecked the M3 entry point on 2026-12-12. The human commit criterion is checked, but no assets/levels production TMX exists; README.md and requirements.md designate assets/fixtures/level-001.tmx as a disposable fixture, and it lacks the required colored barriers and checkpoint. The remaining M3 dependency chain cannot proceed until a human-authored production map is provided. No production map was changed.

User authorized promoting the existing numbered maps to production and making minimal object edits to make the levels work together.

Resolution: the user authorized promoting the existing numbered maps to the production set and minimal object edits to make them work together, and confirmed the criteria are human reviewed and proofed. Moved level-001 through level-004 unchanged into assets/levels; added only two barriers, one checkpoint, and its paired respawns to level-001. Existing tile layers and collision layout are preserved. Automated evidence: all 140 workspace tests pass, including production-map validation for goal capacity, barrier/checkpoint/respawn references, starts and bounds, plus the level-002 to level-004 destination chain; Tiled parsed all four maps; cargo check and Clippy pass. User provided the human map/criteria proof.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Promoted the existing numbered maps into assets/levels, kept level-001 as the default, and added the minimal gameplay objects needed for the reviewed first-level route. Updated production paths, map validation and authoring docs. Verified with cargo fmt, cargo check, cargo clippy, all 140 workspace tests, and Tiled parsing; the user confirmed human map and criteria proof.
<!-- SECTION:FINAL_SUMMARY:END -->
