---
id: TASK-12
title: M1-04 - Parse level definitions and presets
status: To Do
assignee: []
created_date: '2026-12-11T22:09:49Z'
labels:
  - seed-M1-04
  - priority-P0
  - owner-agent
  - L-07
  - L-09
  - F-01
  - F-05
milestone: m-1
dependencies:
  - TASK-11
  - TASK-10
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-04
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-02
Requirement references: L-07, L-09, F-01, F-05

Implementation steps:
- Translate TMX data to typed runtime definition.
- load local dependencies and level registry.
- convert coordinates exactly once.
- parse feature references and initial preset.

Requirement context:
- `L-07` (P0/D): Finite orthogonal TMX, local TSX/PNG, fixed width, variable height, grid-aligned rectangles, relative asset paths.
- `L-09` (P0/D): One coordinate conversion boundary from Tiled Y-down to Bevy Y-up; no double conversion.
- `F-01` (P0/C): Features are predefined by level design, not random. Reproducibility enables puzzle design and testing.
- `F-05` (P0/C): Effects persist until replaced in same category or level end. Next level starts with explicit preset for controls and abilities.

Verification / expected evidence: Coordinate and preset parsing tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Known fixture corners and spawn coordinates match rendered map.
- [ ] #2 no absolute paths or duplicate conversion.
<!-- AC:END -->
