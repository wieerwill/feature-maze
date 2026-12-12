---
id: TASK-32
title: M2-03 - Spawn and advance projectiles
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:40Z'
updated_date: '2026-12-12T13:05:00Z'
labels:
  - seed-M2-03
  - priority-P0
  - owner-agent
  - A-03
  - A-07
  - A-09
milestone: m-2
dependencies:
  - TASK-31
  - TASK-21
documentation:
  - requirements.md
  - README.md
modified_files:
  - README.md
  - src/abilities.rs
  - src/input/actions.rs
  - src/model.rs
priority: high
type: task
ordinal: 31000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-03
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-01
Requirement references: A-03, A-07, A-09

Implementation steps:
- Consume fresh Cast intent only after validation.
- spawn typed projectile in last facing.
- use configurable speed/range and gameplay lifetime.
- clear on level exit.

Requirement context:
- `A-03` (P0/C): Shoot in last movement direction. Projectiles do not hit the other player.
- `A-07` (P0/D): One wrong-color reflection, then despawn on next solid hit; bounded lifetime/range (initial range proposal 12 tiles), ordinary walls stop shots, no refund.
- `A-09` (P0/D): Facing defaults north; update from last nonzero mapped movement intent.

Verification / expected evidence: Direction, lifetime and cast integration tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cast before moving goes north.
- [x] #2 remapped facing correct.
- [x] #3 bounded lifetime.
- [x] #4 no auto-fire.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add cast-only action draining so the ability phase consumes fresh Cast edges while preserving Interact edges.
2. Resolve each cast against the bound player’s active slot, resources, facing, and transform; spawn a typed projectile only after validation.
3. Advance projectiles on virtual gameplay time with configurable speed, range, and lifetime, then test facing, one-shot input, resource preservation, and both bounds.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented cast-edge consumption that leaves Interact edges pending. Cast resolution selects the same player’s active slot, facing, and AbilityResources; rejected casts do not spend or spawn. Spawned red/blue Projectile components carry owner and ability, use the stored mapped facing (north default), and advance by Time<Virtual> with configurable speed, range, and lifetime. Movement clamps travel to both remaining bounds; projectiles are cleared on GameState::Complete. README documents controls and manual checks. Verification: cargo fmt --all, cargo check --locked, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace --locked (72 passed), and just context all passed. Automated coverage verifies north/default and non-default facing, Cast/Interact separation, one projectile per fresh edge, mana validation, range/lifetime cleanup, and level-exit cleanup. A live manual playthrough was not performed; collision handling remains for TASK-33/34.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented typed projectile spawning from fresh Cast edges with the player’s active slot, mana/cooldown validation, and last mapped facing. Projectiles move on virtual gameplay time and despawn at configurable range or lifetime limits; level completion clears active projectiles. Interact edges remain available to feature handling and do not cast. All four criteria and the level-exit cleanup are covered by tests. Required Nix checks passed with 72 tests. Player/barrier collisions are deferred to the next M2 task; no live manual playthrough was performed.
<!-- SECTION:FINAL_SUMMARY:END -->
