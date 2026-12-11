---
id: TASK-29
title: M1-21 - Movement milestone review
status: To Do
assignee: []
created_date: '2026-12-11T22:10:33Z'
labels:
  - seed-M1-21
  - priority-P0
  - owner-agent
  - I-01
  - I-03
  - W-01
  - W-02
  - W-03
  - W-04
  - W-05
  - W-06
  - W-07
milestone: m-1
dependencies:
  - TASK-27
  - TASK-28
  - TASK-14
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 28000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-21
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-08
Requirement references: I-01, I-03, W-01, W-02, W-03, W-04, W-05, W-06, W-07

Implementation steps:
- Run fixture with two players through solids, exclusive paths, camera extremes and pause.
- record hardware gaps and handoff status.

Requirement context:
- `I-01` (P0/C): Exactly two local players: Witch and Druid. Character identity remains stable in the world. Controller-to-character binding never swaps.
- `I-03` (P0/C): Supported configurations only: two gamepads, one gamepad plus keyboard, or two players on one keyboard. No network multiplayer.
- `W-01` (P0/C): Equal movement speed; players collide with each other and solid obstacles.
- `W-02` (P0/C): Witch can traverse chasm areas that Druid cannot; Druid can traverse tunnel areas that Witch cannot. These are intrinsic identity permissions, not swapped spell slots.
- `W-03` (P0/C): Fixed world width, variable level height; left/right boundaries cannot be crossed. Backtracking south is always possible.
- `W-04` (P0/C): Shared camera scrolls vertically in both directions; both characters remain visible with margin. No horizontal scrolling or split-screen.
- `W-05` (P0/C): Camera follows midpoint with northward bias: when side by side, players appear slightly below screen center to reveal upcoming terrain.
- `W-06` (P0/C): At maximum vertical separation, block movement farther apart but allow movement toward each other. Do not drag or teleport either player.
- `W-07` (P0/C): Fullscreen, scalable 16:9 viewport; use entire 16:9 display.

Verification / expected evidence: Video or test notes, automated results, human review.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.

## M2 - Core feature gameplay

**Exit gate:** M2-19. Complete feature loop on disposable fixture with mana, projectiles, swaps, traps, checkpoints, HUD and goal.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 M1 gate passed on fixture.
- [ ] #2 all movement invariants verified or explicit blocker.
- [ ] #3 no combat required.
<!-- AC:END -->
