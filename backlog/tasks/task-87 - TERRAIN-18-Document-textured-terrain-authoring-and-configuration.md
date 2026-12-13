---
id: TASK-87
title: 'TERRAIN-18: Document textured terrain authoring and configuration'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:34:05Z'
updated_date: '2026-12-13T19:28:29Z'
labels:
  - terrain
  - documentation
  - tiled
  - tooling
dependencies: []
modified_files:
  - README.md
priority: high
ordinal: 86000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Document the complete textured terrain workflow so human level designers can use and extend the system without modifying Rust code or requiring assistance from the implementing agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A human designer can create textured terrain without modifying Rust code.
- [x] #2 Additional source textures can be registered using documented steps.
- [x] #3 Existing maps can be migrated safely.
- [x] #4 Configuration parameters and defaults are documented.
- [x] #5 Asset licensing and attribution requirements are documented.
- [x] #6 Existing project documentation remains consistent.
- [x] #7 All documentation is written in English.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Extract the supported semantic terrain IDs, texture paths, render defaults, blend defaults, woodland profiles, fallbacks, and compatibility limits from code and assets. 2. Rewrite the README terrain authoring section as a step-by-step designer workflow with source registration guidance, a full defaults table, and migration instructions that preserve map gameplay data. 3. Document texture image constraints, generated-file commands, fallback behavior, and asset license/attribution rules. 4. Verify all examples and values against current source, run the documented terrain asset check and relevant automated tests, then review the README for consistency and English.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Documented the designer workflow in README.md: open or migrate a Tiled map, add the existing Terrain Brush tileset when absent, and paint stable terrain IDs on the existing Ground layer without changing gameplay layers. Documented source paths, ten IDs, transition widths, compatible secondaries, woodland profiles, texture and blend defaults, image constraints, generation/check commands, fallbacks, and license requirements. Corrected the stale README statement that WASM was a later build gate; requirements.md remains unchanged because it has no terrain-specific authoring requirements.

Scope boundary confirmed in code: terrain-registry.tsv maps source paths for ten fixed semantic IDs and can be changed to assign a new PNG to an existing ID without editing Rust; a new semantic ID still requires Rust changes. The README states this explicitly. No production maps or code were changed.

Verification on 2026-12-13: cargo test --workspace --locked passed (207 passed, 1 ignored); nix develop .#assets -c just terrain-tiles-check passed repeatability and Tiled painting for all ten IDs (exit code 0; Tiled printed its existing tileset shutdown diagnostic). just context and git diff --check passed. Values in the tables were checked against TerrainTextureRegistry, TerrainBlendNoiseConfig, terrain-registry.tsv, and the Tiled generator.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Expanded the README terrain guide with Tiled authoring and safe migration steps, source texture registration for existing stable IDs, the full texture/transition/woodland mapping, rendering defaults, fallbacks, and license requirements. Corrected the stale WASM status in the README. Existing terrain tests and the deterministic Tiled asset check passed. Adding a new semantic ID still requires Rust changes and is documented as a current implementation limit.
<!-- SECTION:FINAL_SUMMARY:END -->
