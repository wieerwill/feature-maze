---
id: TASK-25
title: M1-17 - Configure scalable fullscreen viewport
status: To Do
assignee: []
created_date: '2026-12-11T22:10:21Z'
labels:
  - seed-M1-17
  - priority-P0
  - owner-agent
  - W-07
  - W-08
milestone: m-1
dependencies:
  - TASK-20
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 24000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-17
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-07
Requirement references: W-07, W-08

Implementation steps:
- Create one orthographic fixed-width 16:9 logical view.
- native fullscreen, resize and letterbox other ratios.
- preserve aspect and HUD anchor space.

Requirement context:
- `W-07` (P0/C): Fullscreen, scalable 16:9 viewport; use entire 16:9 display.
- `W-08` (P0/D): Constant zoom, fixed horizontal center, letterbox non-16:9 displays; initial north bias 10% of viewport height. Resolve both movement proposals jointly, then clamp camera to feasible visibility interval and level bounds.

Verification / expected evidence: Manual resize/fullscreen checks at multiple resolutions.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 16:9 fills screen.
- [ ] #2 non-16:9 not distorted.
- [ ] #3 no horizontal scrolling or zoom changes.
<!-- AC:END -->
