---
id: TASK-83
title: 'TERRAIN-14: Implement natural water and shoreline transitions'
status: To Do
assignee: []
created_date: '2026-12-12T14:33:38Z'
labels:
  - terrain
  - rendering
  - water
  - environment
dependencies: []
priority: medium
ordinal: 82000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Create convincing visual transitions between shallow water, bog mud, mossy bog surfaces and surrounding woodland vegetation. Keep visual shoreline effects independent of gameplay traversal boundaries.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Water boundaries appear organic rather than rectangular.
- [ ] #2 Mud and vegetation blend naturally into shoreline regions.
- [ ] #3 Water remains visually distinguishable from ordinary ground.
- [ ] #4 Shoreline blend parameters are configurable.
- [ ] #5 Existing collision and traversal rules remain unchanged.
- [ ] #6 No unrelated water animation or fluid simulation is introduced.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Register supported water-to-mud, water-to-bog and bog-to-grass transitions.
2. Use clear-shallow-water-001.png for shallow water surfaces.
3. Use bog-mud-001.png for exposed wet shoreline areas.
4. Use mossy-bog-mat-001.png for vegetated wetland transitions.
5. Configure shoreline-specific blend widths.
6. Introduce irregular vegetation overlap near water edges.
7. Preserve recognizable water surfaces and authored water boundaries.
8. Verify character-specific traversal rules remain unchanged.
9. Create a technical shoreline fixture without modifying production maps.
<!-- SECTION:PLAN:END -->
