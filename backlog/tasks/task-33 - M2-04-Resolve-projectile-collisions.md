---
id: TASK-33
title: M2-04 - Resolve projectile collisions
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:43Z'
updated_date: '2026-12-12T13:14:31Z'
labels:
  - seed-M2-04
  - priority-P0
  - owner-agent
  - A-02
  - A-03
  - A-07
milestone: m-2
dependencies:
  - TASK-32
  - TASK-23
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/abilities.rs
  - README.md
priority: high
type: task
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-04
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-02
Requirement references: A-02, A-03, A-07

Implementation steps:
- Sweep projectile against relevant world geometry.
- choose earliest hit deterministically.
- ignore both player bodies.
- stop on ordinary walls.
- separate body masks from projectile rules.

Requirement context:
- `A-02` (P0/C): Red fireball destroys red barriers; blue destroys blue barriers. Each projectile destroys at most one obstacle and is consumed.
- `A-03` (P0/C): Shoot in last movement direction. Projectiles do not hit the other player.
- `A-07` (P0/D): One wrong-color reflection, then despawn on next solid hit; bounded lifetime/range (initial range proposal 12 tiles), ordinary walls stop shots, no refund.

Verification / expected evidence: Swept hit and simultaneous geometry tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 High-speed shot cannot cross solid.
- [x] #2 partner never blocks or takes damage.
- [x] #3 deterministic earliest hit.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a deterministic swept-point versus expanded solid-rectangle helper, including contact fraction and normal.
2. Integrate the sweep into virtual-time projectile advancement; consume projectiles at solid contact and keep player bodies out of the collision query.
3. Add focused tests for high-speed blocking, earliest contact and stable ties, and confirm players do not participate.
4. Run formatting, check, clippy, workspace tests, refresh context, then record evidence and finalize the task.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added a swept AABB test for 12-unit projectiles against authored solids and map bounds. The sweep consumes the projectile at earliest contact; equal-time hits resolve by geometry order. Player entities are excluded from the projectile query. Evidence: high-speed wall contact stops at the expanded wall edge, equal-time geometry selects index 0, a partner in the path does not stop or change, and map bounds stop shots. cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (76 passed), just context, and git diff --check passed. README contains the manual wall and partner checks; interactive play was not run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented deterministic swept projectile collision against authored solid rectangles and level bounds. Projectiles stop and despawn at first contact; player entities are excluded. Verified with swept-impact, stable-tie, bounds, and partner-path tests; all 76 workspace tests and required Nix checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
