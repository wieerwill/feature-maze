---
id: TASK-81
title: 'TERRAIN-12: Implement woodland terrain profiles and natural patches'
status: To Do
assignee: []
created_date: '2026-12-12T14:33:20Z'
labels:
  - terrain
  - rendering
  - environment
  - decoration
dependencies: []
priority: medium
ordinal: 80000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Increase woodland immersion using coherent terrain profiles and deterministic secondary texture patches. Reuse the supplied grass, moss, leaf litter, dirt and lichen textures instead of generating new artwork.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Large forest regions contain coherent natural visual variation.
- [ ] #2 Moss and leaf litter appear in irregular patches.
- [ ] #3 Decorative patches do not resemble random checkerboard patterns.
- [ ] #4 Designer-authored terrain placement remains authoritative.
- [ ] #5 Automatic variations can be disabled.
- [ ] #6 Not every available texture is forced into every level.
- [ ] #7 Decorative variation does not change gameplay behavior.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Define meadow, forest_edge, forest, dense_forest, forest_path and wetland profiles.
2. Associate each profile with a primary terrain and compatible secondary textures.
3. Use clover ground for open meadows.
4. Use mossy meadow grass for forest transitions.
5. Use shadowed grass and brown leaf litter for dense forest regions.
6. Use loamy garden earth for paths and exposed soil.
7. Use lichen and moss as optional damp woodland patches.
8. Generate coherent secondary patches using deterministic spatial noise.
9. Support configurable patch size and coverage.
10. Allow designers to disable automatic variation.
<!-- SECTION:PLAN:END -->
