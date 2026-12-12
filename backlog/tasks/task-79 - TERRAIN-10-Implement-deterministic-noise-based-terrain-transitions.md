---
id: TASK-79
title: 'TERRAIN-10: Implement deterministic noise-based terrain transitions'
status: To Do
assignee: []
created_date: '2026-12-12T14:33:03Z'
labels:
  - terrain
  - rendering
  - noise
  - blending
dependencies: []
priority: high
ordinal: 78000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Make terrain boundaries appear organic through deterministic multi-frequency noise. Create irregular overlaps and natural transitions instead of straight or visibly grid-aligned edges.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Terrain boundaries contain organic irregularities.
- [ ] #2 Transitions exhibit natural overlaps rather than straight rectangular borders.
- [ ] #3 Reloading the same level produces the same visual result.
- [ ] #4 Camera movement does not change terrain noise patterns.
- [ ] #5 Narrow paths remain recognizable.
- [ ] #6 Noise parameters are centrally configurable.
- [ ] #7 Gameplay collision and traversal boundaries remain unchanged.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Implement or reuse deterministic spatial noise.
2. Sample noise using world coordinates and a stable per-level seed.
3. Combine coarse noise for large boundary irregularities with fine noise for small edge details.
4. Distort continuous terrain transition weights using the noise values.
5. Restrict distortion to appropriate transition regions.
6. Expose noise frequencies, strengths and seed through configuration.
7. Limit distortion to preserve narrow paths and gameplay-significant visual boundaries.
8. Verify that noise does not depend on frame time or camera position.
9. Add deterministic generation tests.
<!-- SECTION:PLAN:END -->
