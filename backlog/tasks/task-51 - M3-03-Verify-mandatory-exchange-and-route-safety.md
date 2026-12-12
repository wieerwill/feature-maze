---
id: TASK-51
title: M3-03 - Verify mandatory exchange and route safety
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:11:27Z'
updated_date: '2026-12-12T21:19:37Z'
labels:
  - seed-M3-03
  - priority-P0
  - owner-agent
  - F-13
  - L-02
  - L-03
  - L-05
milestone: m-3
dependencies:
  - TASK-50
documentation:
  - requirements.md
  - README.md
modified_files:
  - assets/levels/level-001.tmx
  - src/abilities.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
priority: high
type: task
ordinal: 50000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M3-03
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M3-02
Requirement references: F-13, L-02, L-03, L-05

Implementation steps:
- Attempt wrong-side entry, cross-corridor shots, bypass without swap, early/late activation, both arrival orders, retreat, mana depletion and camera separation.
- report reproducible defects.

Requirement context:
- `F-13` (P0/C): At least one feature must be necessary to progress, not simply cosmetic or avoidable.
- `L-02` (P0/C): Split routes must place each character on its appropriate side using identity-exclusive terrain; allow return south to switch sides when needed.
- `L-03` (P0/C): Design split puzzles so both characters can occupy separate routes and swap abilities when necessary. No irreversible wrong-side softlock.
- `L-05` (P0/D): Prevent cross-corridor projectile bypass, ensure checkpoint reachable before blocked gates, routes compatible with camera separation, enough space for both colliding bodies.

Verification / expected evidence: Scenario matrix with expected/actual and map revision.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cannot finish without required feature.
- [x] #2 can finish with it.
- [x] #3 no known irreversible wrong-side or camera softlock.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect level-001 route geometry, traversal, barriers, checkpoint, goal and current automated coverage.
2. Exercise the required route-safety scenarios with existing simulation/tests; add only focused checks if a required behavior lacks evidence.
3. Record an expected/actual scenario matrix and map revision, report any reproducible defects, and close through the Backlog CLI.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Started after TASK-50. Production source is assets/levels/level-001.tmx (map revision in commit 0087bd6, with minimal gameplay-object additions); TASK-53 has user-approved human playtest criteria.

Scenario matrix (assets/levels/level-001.tmx at map commit 0087bd6; geometric reachability sampled at 8-unit steps for 32x32 player bodies): (1) Wrong-side traversal: opposite-character centers in WitchOnly/DruidOnly are blocked; existing traversal tests pass. (2) Checkpoint before gates: both starts can reach the checkpoint while both barriers are active. (3) Mandatory exchange without swap: FAIL. With both barriers active and intro_default abilities, Witch and Druid each still have a path to the goal (165 and 197 sampled steps). (4) Cross-corridor shots: FAIL. Druid can reach (80,296) and shoot the blue Witch-route barrier; Witch can reach (400,960) and shoot the red Druid-route barrier; an 8-direction line-of-sight sweep finds no intervening Solid. (5) After swap: each character can reach its matching gate firing position, then reach the goal and retreat to its start when that gate is opened. (6) Both goal arrival orders, one-shot checkpoint behavior, low-mana rejection, projectile collision, and camera constraints are covered by passing workspace tests. AC #1 is not met; AC #2 is met by the routes after the matching gate opens; no irreversible route or camera softlock was found. The bypass defect needs resolution before closing this verification task.

Revalidation after TASK-54.1 on the updated assets/levels/level-001.tmx: (1) opposite-character traversal entry remains blocked; (2) both starts reach the checkpoint with both barriers active; (3) neither player can reach the goal with both gates active; (4) after opening each character-matched gate, both can route to the goal, fit together in the goal, and retreat to their starts; (5) wrong-route projectiles stop at exclusive traversal terrain and cannot open the other route gate. Added regression tests cover map reachability, gate necessity, matching-route reachability/retreat, and wrong-character projectile rejection. Existing workspace tests cover goal arrival order, checkpoint one-shot behavior, mana rejection, projectile collision, and camera constraints. All 142 workspace tests passed. Updated map structure validated with Tiled. The earlier human playtest approval predates these gate object moves; the changed layout has not yet received a fresh manual playthrough.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The route-safety criteria pass on the updated production map with regression coverage; fresh hands-on playtesting of the moved gates remains part of the Milestone 3 human review.
<!-- SECTION:FINAL_SUMMARY:END -->
