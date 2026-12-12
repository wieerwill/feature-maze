---
id: TASK-76
title: 'TERRAIN-07: Implement continuous world-space ground rendering'
status: To Do
assignee: []
created_date: '2026-12-12T14:32:30Z'
labels:
  - terrain
  - rendering
  - bevy
dependencies: []
priority: high
ordinal: 75000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace plain-color ground rendering with continuous seamless textures sampled in world space. Prevent visible square tile boundaries within uniform terrain regions.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Registered textures replace plain-color ground surfaces.
- [ ] #2 Adjacent tiles of identical terrain have no artificial texture seams.
- [ ] #3 Textures remain stationary relative to the world while the camera scrolls.
- [ ] #4 Texture scale is configurable and consistent.
- [ ] #5 Ground rendering does not obscure gameplay entities.
- [ ] #6 No rendering entity is created for each individual texture pixel.
- [ ] #7 Gameplay collision and traversal behavior remain unchanged.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Introduce a dedicated visual terrain rendering system or plugin.
2. Read semantic terrain data from the existing Tiled map representation.
3. Derive texture coordinates from world position rather than individual tile coordinates.
4. Support configurable texture repetition scale with an initial default of six logical tiles per texture repetition.
5. Render ground underneath gameplay entities and decorations.
6. Reuse existing tilemap rendering or use appropriately batched meshes.
7. Retain the plain-color renderer as a diagnostic or compatibility fallback.
8. Verify camera scrolling and map reload behavior.
<!-- SECTION:PLAN:END -->
