---
id: TASK-70
title: 'TERRAIN-01: Audit existing tile pipeline'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:31:28Z'
updated_date: '2026-12-12T21:48:26Z'
labels:
  - terrain
  - tiles
  - architecture
dependencies: []
modified_files:
  - assets/tilesets/README.md
priority: high
ordinal: 69000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Inspect the existing tiles program, Tiled integration and ground rendering architecture before introducing textured terrain. Reuse the existing asset pipeline and avoid redundant implementations.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Existing tile-processing workflow is documented.
- [x] #2 Current ground rendering and Tiled integration points are identified.
- [x] #3 Logical tile size and coordinate conventions are documented.
- [x] #4 Existing functionality is reused wherever appropriate.
- [x] #5 No redundant tile-processing application or CLI wrapper is introduced.
- [x] #6 Implementation decisions and technical blockers are recorded.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect the Tiled plugin setup, active-level loading, ground layer parsing, asset metadata, and current map references.
2. Record the existing editor commands, file formats, logical tile/map sizes, rendering path, and coordinate conversion boundary in assets/tilesets/README.md.
3. State that no repository-owned tile processor/generator or CLI wrapper exists, and avoid introducing one; record whether assets/tiles is wired into the current pipeline.
4. Run existing map/Tiled checks and review each acceptance criterion before finalizing.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Audit result: the existing tile pipeline uses Tiled 1.12.2, local TMX/TSX/PNG assets, the Bevy `TiledPlugin` and its tilemap renderer. `Ground` and `Decoration` are visual tile layers; gameplay collision/traversal is parsed from separate object layers by `LevelDefinition::from_tiled_map`. Tiled is launched with `nix develop -c tiled` or `tiled` in the active shell. There is no repository-owned tile processing program, image converter, tileset generator, or tile-specific `just` recipe. No second CLI or parser was introduced. `assets/tilesets/README.md` now records the current path, formats, dimensions, coordinate conversion, rendering and lifecycle integration, missing generator step, and decision to extend the existing pipeline. The PNGs under `assets/tiles/` are not referenced by existing TSX or production maps; their licensing review remains with TASK-71.

Verification: `cargo fmt --all`, `cargo check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo build --release --no-default-features --locked`, `tiled --quit` on production maps 001-004, `just context`, and both diff checks passed. Focused `cargo test --workspace --locked world::tests` passed (4 tests), covering the default level, relative TSX/PNG resolution, visual/gameplay layers, and preview cleanup. Full `cargo test --workspace --locked` ran 143 tests: 142 passed and one unrelated lifecycle path assertion failed at `src/world/lifecycle.rs:567:9`: `assertion left == right failed; left: "assets/levels/level-004.tmx"; right: "level-004.tmx"`. Lifecycle code was not changed under this task. No new automated test was added because this task changes documentation only; existing Tiled integration tests provide the relevant behavior coverage.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Documented the existing Tiled/TSX/PNG tile pipeline and code integration without adding a redundant processor or CLI. The six acceptance criteria are verified. Formatting, check, Clippy, release build, Tiled parsing, context refresh, diff checks, and 4 focused map tests passed. Full workspace tests had 142 passes and one unrelated lifecycle path assertion failure, recorded in notes.
<!-- SECTION:FINAL_SUMMARY:END -->
