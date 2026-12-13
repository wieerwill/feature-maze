---
id: TASK-73
title: 'TERRAIN-04: Integrate ground textures into existing tiles program'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:31:58Z'
updated_date: '2026-12-13T00:55:49Z'
labels:
  - terrain
  - tiles
  - tooling
dependencies: []
modified_files:
  - README.md
  - assets/tiles/README.md
  - assets/tiles/terrain-registry.tsv
  - assets/tilesets/README.md
  - assets/tilesets/terrain/terrain-bog.tsx
  - assets/tilesets/terrain/terrain-dark_grass.tsx
  - assets/tilesets/terrain/terrain-dirt.tsx
  - assets/tilesets/terrain/terrain-grass.tsx
  - assets/tilesets/terrain/terrain-leaf_litter.tsx
  - assets/tilesets/terrain/terrain-lichen.tsx
  - assets/tilesets/terrain/terrain-mixed_ground.tsx
  - assets/tilesets/terrain/terrain-mossy_grass.tsx
  - assets/tilesets/terrain/terrain-mud.tsx
  - assets/tilesets/terrain/terrain-water.tsx
  - assets/tilesets/terrain/previews/bog.png
  - assets/tilesets/terrain/previews/dark_grass.png
  - assets/tilesets/terrain/previews/dirt.png
  - assets/tilesets/terrain/previews/grass.png
  - assets/tilesets/terrain/previews/leaf_litter.png
  - assets/tilesets/terrain/previews/lichen.png
  - assets/tilesets/terrain/previews/mixed_ground.png
  - assets/tilesets/terrain/previews/mossy_grass.png
  - assets/tilesets/terrain/previews/mud.png
  - assets/tilesets/terrain/previews/water.png
  - justfile
  - src/world/terrain.rs
priority: high
ordinal: 72000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Extend the existing tile-processing program to support the supplied seamless ground textures. Generate editor-compatible assets and metadata while preserving the original high-resolution textures for runtime rendering.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The existing tiles program recognizes the supplied ground textures.
- [x] #2 Ground textures are available through the existing tile-generation workflow.
- [x] #3 Generated assets and metadata are compatible with Tiled.
- [x] #4 Repeated generation with identical inputs produces equivalent outputs.
- [x] #5 Existing tile identifiers and commands remain compatible.
- [x] #6 Original high-resolution textures are preserved.
- [x] #7 No additional tile-processing executable or parallel asset pipeline is introduced.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a shared, stable terrain-id to source-path manifest used by the typed TerrainTextureRegistry and the existing just command interface.
2. Extend just with a deterministic terrain-tiles recipe that validates each original 1024x1024 PNG and emits Tiled 1.12.2 TSX atlases using the existing 32x32 logical tile grid; do not resample or modify sources.
3. Add a check recipe that regenerates to equivalent metadata and opens every TSX through Tiled, plus Rust coverage for manifest-to-registry consistency.
4. Document how to regenerate and use these atlases, and explicitly preserve existing Sokoban IDs and all production maps.
5. Run the required Nix assets and Rust verification sequence, inspect the generated atlas at 32px cells, refresh context, verify each acceptance criterion, and record limitations before closing.

6. Generate deterministic 256x256 inventory previews with the existing ImageMagick tool; keep them separate from Tiled/runtime source images.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Completed 2026-12-13. Added assets/tiles/terrain-registry.tsv as the shared stable ID-to-image mapping consumed by TerrainTextureRegistry and the existing just command interface. The terrain-tiles recipe validates the source PNG grids and generates ten Tiled 1.12.2 TSX atlases at 32x32 cells plus ten 256x256 inventory previews; original 1024x1024 PNGs remain direct TSX image sources. AC 1 and 3: Tiled --quit loaded all generated TSX files. AC 2: documented nix develop .#assets -c just terrain-tiles command is available. AC 4: terrain-tiles-check generated twice and diff -ru found equivalent outputs. AC 5: existing just targets remain listed; Sokoban TSX/PNG and all production levels have no diff. AC 6: source validation passed for all ten original 1024x1024 PNGs and none were modified. AC 7: no standalone executable, dependency, or second image-conversion pipeline was added; generation extends the existing just interface. Visual review checked 32px source cells and generated previews; terrain retains its painterly style distinct from Sokoban and generated tilesets are not used by production maps. First generator attempt reported error: unknown start of token '<' at justfile:48:1 due to an unindented heredoc; indentation was corrected and the generation check then passed. Verification passed: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo build --release --no-default-features --locked, just context, terrain-tiles-check, and validate-terrain-assets.sh. Full cargo test --workspace --locked had 151 passes and one unrelated existing failure at src/world/lifecycle.rs:567:9: left assets/levels/level-004.tmx, right level-004.tmx. Lifecycle code was unchanged.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Integrated the ten supplied terrain images into the Tiled authoring workflow through shared registry metadata and deterministic just recipes. Generated Tiled TSX atlases and preview thumbnails while preserving source PNGs and production maps. Tiled compatibility, repeatability, Rust formatting/check/Clippy, locked release build, context refresh, and image validation passed. The full workspace suite retains one unrelated lifecycle path assertion failure, recorded with its exact mismatch.
<!-- SECTION:FINAL_SUMMARY:END -->
