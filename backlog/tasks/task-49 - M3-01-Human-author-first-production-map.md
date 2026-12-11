---
id: TASK-49
title: 'M3-01 - Human: author first production map'
status: To Do
assignee: []
created_date: '2026-12-11T22:11:23Z'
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
- [ ] #1 Map committed by humans.
- [ ] #2 both routes and goal accommodate bodies.
- [ ] #3 agent never overwrites production map.
<!-- AC:END -->
