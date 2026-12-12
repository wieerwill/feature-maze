---
id: TASK-72
title: 'TERRAIN-03: Implement semantic terrain texture registry'
status: To Do
assignee: []
created_date: '2026-12-12T14:31:51Z'
labels:
  - terrain
  - assets
  - configuration
dependencies: []
priority: high
ordinal: 71000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Introduce a centralized data-driven registry mapping semantic terrain identifiers to existing ground textures and configurable rendering properties. Keep visual terrain independent of gameplay collision and traversal rules.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 All supplied textures can be registered using stable semantic identifiers.
- [ ] #2 Texture paths are centralized and not duplicated across gameplay systems.
- [ ] #3 Terrain rendering parameters are configurable.
- [ ] #4 Unknown terrain identifiers and missing textures produce actionable diagnostics.
- [ ] #5 A deterministic fallback terrain is available.
- [ ] #6 Adding a visual terrain does not require changes to collision or movement systems.
- [ ] #7 Registry validation is covered by automated tests.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Define stable terrain identifiers: grass, mossy_grass, dark_grass, mud, water, dirt, bog, leaf_litter, lichen and mixed_ground.
2. Map each identifier to its corresponding PNG in assets/tiles/.
3. Support configurable texture repetition scale, brightness, transition width and compatible secondary textures.
4. Reuse the existing project configuration format.
5. Define grass as the default terrain.
6. Implement missing-texture fallback behavior and actionable diagnostics.
7. Validate registry entries and add automated tests.
<!-- SECTION:PLAN:END -->
