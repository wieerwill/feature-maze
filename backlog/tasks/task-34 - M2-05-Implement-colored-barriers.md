---
id: TASK-34
title: M2-05 - Implement colored barriers
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:45Z'
updated_date: '2026-12-12T13:33:46Z'
labels:
  - seed-M2-05
  - priority-P0
  - owner-agent
  - A-02
  - L-08
milestone: m-2
dependencies:
  - TASK-33
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/world/level.rs
  - src/world/lifecycle.rs
  - src/player/mod.rs
  - src/abilities.rs
  - README.md
priority: high
type: task
ordinal: 33000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-05
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-02
Requirement references: A-02, L-08

Implementation steps:
- Spawn runtime barrier state from authored color.
- matching hit destroys exactly one barrier and consumes shot.
- remove rendering and collision together.
- handle simultaneous hits safely.

Requirement context:
- `A-02` (P0/C): Red fireball destroys red barriers; blue destroys blue barriers. Each projectile destroys at most one obstacle and is consumed.
- `L-08` (P0/D): Validate schema, stable IDs, bounds, spawn count, feature references, trigger area and goal capacity; errors identify map and object.

Verification / expected evidence: Matching/mismatch and simultaneous hit tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Correct color opens path.
- [x] #2 wrong color leaves barrier intact.
- [x] #3 no double destruction or stale collider.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add authored barrier geometry and colored runtime barrier entities; include active barriers in player collision.
2. Report barrier targets from swept projectile hits. Matching impacts remove the stable-ID barrier entity and collider; wrong-color impacts consume the shot and leave the barrier. Batch impacts before mutating geometry so simultaneous shots use the same collision snapshot.
3. Test authored color spawning, player blocking, matching and mismatched hits, simultaneous hits, and synchronized render/collider removal.
4. Run formatting, check, clippy, workspace tests, refresh context, then record evidence and finalize.

5. Treat authored barriers as solid when validating spawn geometry and add regression evidence.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added typed barrier geometry keyed by StableObjectId and rendered level-owned barrier entities using their authored red/blue color. Active barriers block player movement and are swept by projectiles. Matching shots consume the projectile and remove the barrier entity plus collider; wrong-color shots consume the projectile and leave both intact. All projectile hits are evaluated against the same geometry snapshot before removals, so simultaneous hits cannot bypass a just-hit collider. Tests cover both matching colors, a wrong-color hit, one projectile hitting only its first barrier, simultaneous hits, no stale entity/collider, authored color spawning, and player movement opening after collider removal. cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (80 passed), just context, and git diff --check passed. README documents how to inspect the test fixture interactively; interactive play was not run.

Reopened after review found safe_player_position rejected overlaps with ordinary solids but not barriers. M2 barrier geometry now blocks movement, so spawn validation must reject the same overlap.

Closed the validation gap found during review: safe_player_position now rejects overlap with authored barriers, and a regression test confirms overlapping spawns fail while clear positions remain valid. Re-ran cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (81 passed), just context, and git diff --check; all passed. Interactive play remains documented but not run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented authored, visible red and blue barriers with player and projectile collision, matching-color destruction and safe simultaneous-hit handling. Active barriers block players and prevent spawn overlap. All 81 workspace tests and required Nix checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
