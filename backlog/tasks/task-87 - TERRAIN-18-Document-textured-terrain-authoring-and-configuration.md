---
id: TASK-87
title: 'TERRAIN-18: Document textured terrain authoring and configuration'
status: To Do
assignee: []
created_date: '2026-12-12T14:34:05Z'
labels:
  - terrain
  - documentation
  - tiled
  - tooling
dependencies: []
priority: high
ordinal: 86000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Document the complete textured terrain workflow so human level designers can use and extend the system without modifying Rust code or requiring assistance from the implementing agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A human designer can create textured terrain without modifying Rust code.
- [ ] #2 Additional source textures can be registered using documented steps.
- [ ] #3 Existing maps can be migrated safely.
- [ ] #4 Configuration parameters and defaults are documented.
- [ ] #5 Asset licensing and attribution requirements are documented.
- [ ] #6 Existing project documentation remains consistent.
- [ ] #7 All documentation is written in English.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Document all supported semantic terrain identifiers.
2. Document the mapping between terrain identifiers and source textures.
3. Document how to register additional ground textures.
4. Document the existing tiles program commands for terrain asset generation.
5. Document the Tiled terrain painting and authoring workflow.
6. Document supported terrain combinations and woodland profiles.
7. Explain texture repetition scale, blend width, noise parameters and decorative patch coverage.
8. Document compatibility with existing plain-color maps.
9. Document missing-texture and unsupported-renderer fallback behavior.
10. Document asset licensing and attribution requirements.
11. Update relevant README.md and requirements.md sections without removing existing project knowledge.
<!-- SECTION:PLAN:END -->
