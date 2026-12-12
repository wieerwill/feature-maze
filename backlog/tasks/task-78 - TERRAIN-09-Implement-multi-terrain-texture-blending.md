---
id: TASK-78
title: 'TERRAIN-09: Implement multi-terrain texture blending'
status: To Do
assignee: []
created_date: '2026-12-12T14:32:53Z'
labels:
  - terrain
  - rendering
  - shader
  - blending
dependencies: []
priority: high
ordinal: 77000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Combine neighboring ground textures using continuous terrain weights and world-space sampling. Remove hard rectangular borders between different terrain types.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Grass-to-dirt transitions contain no hard tile-aligned borders.
- [ ] #2 Grass-to-moss transitions appear continuous.
- [ ] #3 Blending produces no black, transparent or uninitialized gaps.
- [ ] #4 Texture colors remain consistent with the source assets.
- [ ] #5 Rendering works with the actual pinned Bevy version.
- [ ] #6 Shader compilation succeeds on tested rendering backends.
- [ ] #7 Unsupported rendering capabilities have documented fallback behavior.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Evaluate the existing rendering architecture against the pinned Bevy Material2d API.
2. Implement terrain blending using a compatible custom material or an equivalent existing rendering mechanism.
3. Sample contributing textures using consistent world-space coordinates.
4. Combine normalized terrain contributions in linear color space.
5. Support overlapping contributions without opaque layer stacking.
6. Respect texture binding and sampler limits of supported GPU backends.
7. Implement a compatible fallback if the preferred rendering path is unsupported.
8. Verify grass-to-dirt, grass-to-moss and moss-to-dark-grass transitions.
<!-- SECTION:PLAN:END -->
