---
id: TASK-84
title: 'TERRAIN-15: Integrate terrain rendering with level lifecycle'
status: To Do
assignee: []
created_date: '2026-12-12T14:33:45Z'
labels:
  - terrain
  - rendering
  - architecture
  - level-loading
dependencies: []
priority: high
ordinal: 83000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Integrate the textured terrain renderer safely with existing level loading, unloading, restarting and checkpoint restoration systems. Preserve correct rendering order and prevent duplicated terrain entities.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Terrain loads correctly with the active level.
- [ ] #2 Players, projectiles, traps, checkpoints and goals remain visible.
- [ ] #3 Unloading a level removes its terrain rendering entities.
- [ ] #4 Repeated level reloads do not duplicate terrain meshes.
- [ ] #5 Checkpoint restoration does not change static terrain appearance.
- [ ] #6 Existing gameplay systems and tests remain functional.
- [ ] #7 Terrain generation is not unnecessarily repeated during normal gameplay.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Initialize terrain rendering only after required map data becomes available.
2. Integrate terrain readiness into the existing level loading lifecycle.
3. Assign explicit rendering order below gameplay entities and appropriate decorations.
4. Associate generated terrain entities with the active level.
5. Remove terrain entities when unloading or replacing levels.
6. Reuse texture and material handles where appropriate.
7. Ensure level restart does not duplicate terrain meshes.
8. Ensure checkpoint restoration preserves static terrain appearance.
9. Verify compatibility with camera, HUD and gameplay overlays.
<!-- SECTION:PLAN:END -->
