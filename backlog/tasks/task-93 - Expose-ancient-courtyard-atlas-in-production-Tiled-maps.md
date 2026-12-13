---
id: TASK-93
title: Expose ancient courtyard atlas in production Tiled maps
status: Done
assignee: []
created_date: '2026-12-13T12:57:42Z'
updated_date: '2026-12-13T13:07:25Z'
labels:
  - tiled
  - tileset
  - art
dependencies: []
references:
  - requirements.md#L-10
modified_files:
  - README.md
  - assets/ancient-courtyard-001.png
  - assets/tilesets/ancient-courtyard-001.tsx
  - assets/tilesets/README.md
  - assets/levels/level-001.tmx
  - assets/levels/level-002.tmx
  - assets/levels/level-003.tmx
  - assets/levels/level-004.tmx
  - justfile
  - src/world.rs
priority: medium
type: feature
ordinal: 96000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Level authors need a hard-edged courtyard wall atlas alongside the path and environment tiles when editing the existing production levels. The supplied ancient-courtyard-001.png should be available as a regular atlas for direct tile painting, separate from blended ground terrain so its edges stay sharp.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A standalone Tiled TSX exposes ancient-courtyard-001.png as a 32x32 atlas with correct relative paths and tile dimensions.
- [x] #2 Every existing production level references the atlas using non-overlapping global tile IDs, without changing authored tile placements.
- [x] #3 The atlas stays a regular hard-edged visual tileset and does not join the blended Ground Terrain Wang set; authoring docs explain its intended use on Decoration and that Collision objects still define blocking.
- [x] #4 A repository verification command checks the production map references, TSX, and source image resolve consistently.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Keep ancient-courtyard-001.png in its current project asset location and add a standalone image-atlas TSX with 32x32 cells. 2. Add the TSX to production levels 001-004 after existing ranges: firstgid 115 on level-001 and 105 on levels 002-004. 3. Document that it is a regular hard-edged Decoration tileset, separate from Wang terrain blending, with Collision objects still controlling passage. 4. Add a just verification recipe that checks the expected references and atlas dimensions and opens the tileset and all production maps with Tiled. 5. Run map, asset, Rust, and formatting checks; confirm no tile layer data changed.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added a standalone 32x32, 1024-cell TSX atlas referencing the supplied 1024x1024 PNG. Added it to levels 001-004 at firstgid 115 for level-001 and 105 for levels 002-004; existing tile-layer data is unchanged. Documented Decoration use and separate Collision behavior. Verification passed: just courtyard-tiles-check in the Nix assets shell; cargo fmt --all; cargo check; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace (202 passed); just context; git diff --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Registered the supplied courtyard atlas as a separate 32x32 Tiled tileset and added it to all production maps without repaving existing cells. It remains separate from blended ground terrain; documentation explains Decoration and Collision use. Tiled asset validation and all 202 workspace tests passed, as did formatting, check, Clippy, context refresh, and diff check.
<!-- SECTION:FINAL_SUMMARY:END -->
