---
id: TASK-85
title: 'TERRAIN-16: Extend terrain previews and rendering diagnostics'
status: To Do
assignee: []
created_date: '2026-12-12T14:33:51Z'
labels:
  - terrain
  - tiles
  - debug
  - tooling
dependencies: []
priority: medium
ordinal: 84000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Provide practical terrain preview and diagnostic functionality through the existing tiles program and game debug tools. Allow developers to inspect terrain identifiers, transition masks and rendering parameters.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Developers can inspect semantic terrain identifiers.
- [ ] #2 Terrain blend masks or weights can be visualized.
- [ ] #3 Representative terrain combinations can be previewed.
- [ ] #4 Texture scale and transition strength can be evaluated.
- [ ] #5 Plain-color and textured rendering can be compared.
- [ ] #6 No separate preview application is introduced.
- [ ] #7 Release gameplay is not affected by disabled diagnostics.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Extend the existing tiles program with terrain preview functionality where appropriate.
2. Generate previews for representative compatible terrain combinations.
3. Provide a visual terrain identifier diagnostic mode.
4. Provide a blend-weight or transition-mask visualization.
5. Provide a textured versus plain-color comparison mode.
6. Expose relevant texture scale, blend width and noise parameters.
7. Reuse existing debug commands and configuration conventions.
8. Ensure diagnostic functionality is disabled by default in release gameplay.
9. Document how to use the previews and diagnostics.
<!-- SECTION:PLAN:END -->
