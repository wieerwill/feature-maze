---
id: TASK-74
title: 'TERRAIN-05: Integrate textured terrain definitions with Tiled'
status: To Do
assignee: []
created_date: '2026-12-12T14:32:06Z'
labels:
  - terrain
  - tiled
  - level-design
dependencies: []
priority: high
ordinal: 73000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Allow human level designers to paint semantic terrain types using the existing Tiled workflow without changing Rust code. Preserve all existing gameplay properties and production maps.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Level designers can select and paint registered terrain types in Tiled.
- [ ] #2 Terrain identifiers survive saving and loading a map.
- [ ] #3 Existing maps remain loadable.
- [ ] #4 Painting a different visual terrain requires no Rust changes.
- [ ] #5 Existing collision and character traversal properties remain unchanged.
- [ ] #6 Human-authored production maps are not overwritten.
- [ ] #7 A technical fixture verifies the terrain metadata contract.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Extend the existing ground tileset with semantic terrain properties.
2. Map Tiled tile identifiers to registered terrain identifiers.
3. Generate reusable tileset definitions through the existing tiles program.
4. Provide compatibility mappings for existing plain-color ground tiles.
5. Integrate terrain metadata extraction into the existing Tiled loader.
6. Preserve existing layers, object classes, collision properties and traversal rules.
7. Create a small technical fixture demonstrating terrain painting and loading.
8. Document the editor workflow.
<!-- SECTION:PLAN:END -->
