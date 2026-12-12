---
id: TASK-54.1
title: M3-06a - Require the checkpoint exchange to reach level-001 goal
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T20:50:39Z'
updated_date: '2026-12-12T21:19:01Z'
labels:
  - seed-M3-06-defect
  - priority-P0
  - F-13
  - L-02
  - L-03
  - L-05
milestone: m-3
dependencies:
  - TASK-51
documentation:
  - requirements.md
modified_files:
  - README.md
  - assets/levels/level-001.tmx
  - src/abilities.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
parent_task_id: TASK-54
priority: high
type: bug
ordinal: 92000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
P0 defect reproduced during TASK-51 on assets/levels/level-001.tmx at map commit 0087bd6. With both barriers active and intro_default abilities, both characters still have routes to the goal. Druid can reach (80,296) and shoot the blue Witch-route barrier; Witch can reach (400,960) and shoot the red Druid-route barrier through clear lines of sight. Minimal production-map object edits must make the checkpoint ability exchange necessary, keep the checkpoint reachable first, and prevent cross-route shots. Preserve tile art, map progression and stable object IDs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With intro_default and both barriers active, neither player can reach the goal without using the checkpoint ability exchange.
- [x] #2 Both players can reach the checkpoint before the gates and, after exchange, each can open the gate on their character-exclusive route and reach the goal.
- [x] #3 Projectiles cannot open a gate from traversal terrain the firing character cannot enter.
- [x] #4 Both characters can retreat to the start after the gates are opened, and level-001 still passes map validation.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect the active collision and traversal graph on level-001 to identify minimal object placements that cut every pre-swap route.
2. Move only the existing barrier/traversal objects or add the smallest required map objects; preserve art, starts, goal and level chain.
3. Add a map-specific regression check for gate necessity, matching gate access, cross-corridor shots, checkpoint access and retreat.
4. Verify the corrected geometry and run required project checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Resolved on assets/levels/level-001.tmx. Added WitchOnly and DruidOnly regions around their respective barriers so the checkpoint exchange is required; wrong-route projectiles now stop at exclusive traversal terrain. Added regression coverage for pre-exchange goal blockage, checkpoint access, post-exchange matching gate access, retreat, both bodies fitting the goal, map validation, and wrong-character projectile rejection. Verification passed: cargo fmt --all; cargo check; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace --locked (142 tests); cargo build --release --no-default-features --locked; tiled --quit on levels 001-004; just context; git diff --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Required checkpoint exchange is enforced on level-001; automated route, projectile, map validation, and workspace verification passed.
<!-- SECTION:FINAL_SUMMARY:END -->
