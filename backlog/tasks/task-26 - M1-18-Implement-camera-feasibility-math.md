---
id: TASK-26
title: M1-18 - Implement camera feasibility math
status: To Do
assignee: []
created_date: '2026-12-11T22:10:23Z'
labels:
  - seed-M1-18
  - priority-P0
  - owner-agent
  - W-04
  - W-05
  - W-08
milestone: m-1
dependencies:
  - TASK-25
  - TASK-24
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-18
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-07
Requirement references: W-04, W-05, W-08

Implementation steps:
- Compute midpoint plus proposed 10% north bias.
- intersect feasible intervals for body extents/margins and level bounds.
- document edge padding policy.

Requirement context:
- `W-04` (P0/C): Shared camera scrolls vertically in both directions; both characters remain visible with margin. No horizontal scrolling or split-screen.
- `W-05` (P0/C): Camera follows midpoint with northward bias: when side by side, players appear slightly below screen center to reveal upcoming terrain.
- `W-08` (P0/D): Constant zoom, fixed horizontal center, letterbox non-16:9 displays; initial north bias 10% of viewport height. Resolve both movement proposals jointly, then clamp camera to feasible visibility interval and level bounds.

Verification / expected evidence: Pure tests for equal Y, separated players, short maps and edges.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Both bodies visible.
- [ ] #2 north bias away from bounds.
- [ ] #3 camera clamps at ends.
- [ ] #4 no invalid interval silently accepted.
<!-- AC:END -->
