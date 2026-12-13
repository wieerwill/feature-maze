---
id: TASK-72
title: 'TERRAIN-03: Implement semantic terrain texture registry'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:31:51Z'
updated_date: '2026-12-13T00:13:46Z'
labels:
  - terrain
  - assets
  - configuration
dependencies: []
modified_files:
  - src/world/terrain.rs
  - src/world.rs
  - assets/tiles/README.md
priority: high
ordinal: 71000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Introduce a centralized data-driven registry mapping semantic terrain identifiers to existing ground textures and configurable rendering properties. Keep visual terrain independent of gameplay collision and traversal rules.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 All supplied textures can be registered using stable semantic identifiers.
- [x] #2 Texture paths are centralized and not duplicated across gameplay systems.
- [x] #3 Terrain rendering parameters are configurable.
- [x] #4 Unknown terrain identifiers and missing textures produce actionable diagnostics.
- [x] #5 A deterministic fallback terrain is available.
- [x] #6 Adding a visual terrain does not require changes to collision or movement systems.
- [x] #7 Registry validation is covered by automated tests.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add visual TerrainId and TerrainTextureRegistry in src/world/terrain.rs, separate from model::TerrainKind, with one entry for each supplied texture.
2. Define centralized asset paths and per-entry repeat scale, brightness, transition width, and compatible secondary terrain identifiers as configurable typed Resource data.
3. Set grass as the stable fallback and provide resolution/validation diagnostics for unknown identifiers and missing files; register the config and startup validation with WorldPlugin without changing gameplay systems.
4. Add unit tests for all IDs and paths, configurable values, invalid registry data, unknown-ID fallback, and missing-texture fallback.
5. Document registry customization and verification in assets/tiles/README.md.
6. Run the required Rust checks, tests, release build, and context refresh; verify every criterion and commit only Task 72 files.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Completed 2026-12-13. Added src/world/terrain.rs with visual TerrainId values separate from model::TerrainKind and a Bevy Resource registry mapping all ten stable IDs to the supplied assets/tiles PNGs. Each entry stores repetition scale, brightness, transition width, and compatible secondary terrains. Grass is the deterministic fallback. Unknown IDs report the valid ID list; missing paths report the exact path and fallback. WorldPlugin installs startup registry validation, which logs actionable warnings. No collision, movement, Tiled map, or source image files were changed.

Verification: cargo fmt --all, cargo check, Clippy, locked release build, and just context passed. Focused terrain tests passed: 7 passed, 0 failed. Full workspace tests: 151 passed, 1 unrelated failure at src/world/lifecycle.rs:567; it expected level-004.tmx but received assets/levels/level-004.tmx, and that file was unchanged by this task. The first focused invocation with cargo test --lib failed because this package has no library target (exact error: error: no library targets found in package bevy-nix-template); the corrected cargo test world::terrain::tests command passed. The README documents a manual startup smoke check; no visual terrain rendering or manual production-map change is part of this registry task.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added a typed visual terrain registry for all ten supplied textures, configurable appearance parameters, startup validation, actionable unknown/missing asset diagnostics, and deterministic grass fallback. Seven focused tests pass. Formatting, check, Clippy, locked release build, and context refresh pass. The full workspace suite retains one unrelated lifecycle path assertion failure; the exact mismatch is recorded in task notes. No gameplay collision, movement, production maps, or source images were changed.
<!-- SECTION:FINAL_SUMMARY:END -->
