---
id: TASK-79
title: 'TERRAIN-10: Implement deterministic noise-based terrain transitions'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:33:03Z'
updated_date: '2026-12-13T08:57:33Z'
labels:
  - terrain
  - rendering
  - noise
  - blending
dependencies: []
modified_files:
  - README.md
  - src/world/lifecycle.rs
  - src/world/terrain_blending.rs
priority: high
ordinal: 78000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Make terrain boundaries appear organic through deterministic multi-frequency noise. Create irregular overlaps and natural transitions instead of straight or visibly grid-aligned edges.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Terrain boundaries contain organic irregularities.
- [x] #2 Transitions exhibit natural overlaps rather than straight rectangular borders.
- [x] #3 Reloading the same level produces the same visual result.
- [x] #4 Camera movement does not change terrain noise patterns.
- [x] #5 Narrow paths remain recognizable.
- [x] #6 Noise parameters are centrally configurable.
- [x] #7 Gameplay collision and traversal boundaries remain unchanged.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a central TerrainBlendNoiseConfig resource for coarse/fine frequencies, strengths, and a base seed; derive each map seed from this and its stable level ID.
2. Implement deterministic 2D value noise and use world-space boundary samples to perturb only existing transition bands.
3. Keep perturbation bounded within each band and leave terrain IDs, collision geometry, and traversal data unchanged.
4. Add tests for irregular boundaries, repeated sampling and level reload determinism, world-coordinate stability, and a one-tile path retaining a full-weight center.
5. Document configuration and manual verification, then run formatting, check, strict clippy, workspace tests, release build, terrain check, and refresh context.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented configurable deterministic terrain-edge noise. TerrainBlendNoiseConfig exposes coarse/fine frequencies, strengths, and a base seed; the seed is combined with the stable level ID. 2D value noise samples fixed world-space transition boundaries and perturbs only the existing bands, with displacement capped inside each band. Tiled terrain IDs and gameplay collision/traversal remain unchanged.

Acceptance evidence: (1)-(2) the boundary test checks 32 world-space samples along one seam and confirms the terrain weight varies by more than 0.02; (3) regenerating a level produces the same weight image, while another level ID changes its seed pattern; (4) sampling other world positions between repeated samples at one fixed position leaves that result identical, and CPU generation has no camera input; (5) a one-tile-wide path keeps full terrain weight along its center; (6) noise fields are public on the central resource and their units are documented in README; (7) the fixture collision geometry is equal before and after blend-field construction, and authored terrain IDs remain unchanged.

Verification: cargo fmt --all, cargo check, strict clippy, focused terrain tests 10/10, release build, assets-shell terrain check, just context, and git diff --check passed. cargo test --workspace: 168 passed, with one pre-existing unrelated failure in world::lifecycle::tests::entering_complete_resets_the_lifecycle_to_the_first_level (assets/levels/level-004.tmx vs level-004.tmx).,
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added deterministic coarse and fine world-space noise to the terrain blend field. A central config exposes frequencies, strengths, and a base seed combined with the level ID; distortion is bounded to existing transition bands, preserving narrow path centers and gameplay geometry. Formatting, check, strict clippy, focused tests (10/10), release build, terrain check, and context refresh passed. Workspace tests had 168 passes and one pre-existing unrelated level-path assertion failure.
<!-- SECTION:FINAL_SUMMARY:END -->
