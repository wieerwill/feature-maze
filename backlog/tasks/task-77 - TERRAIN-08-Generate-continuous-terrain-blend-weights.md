---
id: TASK-77
title: 'TERRAIN-08: Generate continuous terrain blend weights'
status: To Do
assignee: []
created_date: '2026-12-12T14:32:37Z'
labels:
  - terrain
  - rendering
  - blending
dependencies: []
priority: high
ordinal: 76000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Generate continuous visual transition weights from discrete authored terrain regions. Allow neighboring terrain textures to overlap without modifying the underlying gameplay tilemap.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Uniform terrain regions retain full texture weight.
- [ ] #2 Adjacent terrain regions receive continuous transition weights.
- [ ] #3 All blend weights are finite, non-negative and normalized.
- [ ] #4 Blend generation is deterministic.
- [ ] #5 Chunk boundaries do not introduce discontinuities.
- [ ] #6 Original authored terrain identifiers remain unchanged.
- [ ] #7 Blend generation has automated test coverage.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Extract the semantic terrain grid from loaded level data.
2. Detect boundaries between neighboring terrain identifiers.
3. Evaluate neighborhood sampling or local distance-field generation.
4. Implement continuous terrain contribution weights.
5. Support configurable transition widths with an initial default of 0.4 logical tiles.
6. Normalize all contributing weights.
7. Preserve full terrain weight away from transition regions.
8. Include neighboring data across rendering chunk boundaries.
9. Add automated tests for uniform terrain, straight boundaries and isolated patches.
<!-- SECTION:PLAN:END -->
