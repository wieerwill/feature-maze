---
id: TASK-82
title: 'TERRAIN-13: Reduce visible ground texture repetition'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:33:29Z'
updated_date: '2026-12-13T10:42:46Z'
labels:
  - terrain
  - rendering
  - noise
  - visual-quality
dependencies: []
modified_files:
  - README.md
  - assets/shaders/terrain_blend.wesl
  - src/world/terrain_blending.rs
  - src/world/lifecycle.rs
priority: medium
ordinal: 81000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Reduce recognizable repetition patterns in large textured terrain regions while preserving seamless world-space sampling and the visual characteristics of the supplied textures.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Large terrain regions do not exhibit an obvious square repetition grid.
- [x] #2 Texture variation remains stable while the camera moves.
- [x] #3 Source texture characteristics remain recognizable.
- [x] #4 Variation strength is configurable.
- [x] #5 Gameplay-significant objects remain clearly readable.
- [x] #6 The implementation avoids unnecessary advanced texture synthesis.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add low-frequency brightness noise to the terrain blend shader, sampled from its world-space UVs, with a default six-percent amplitude.
2. Add configurable brightness frequency and strength to TerrainBlendNoiseConfig and pass the existing stable per-level seed into the material uniform.
3. Keep modulation confined to blended ground terrain so source textures, map data, collisions, and gameplay objects remain unchanged.
4. Add focused tests for defaults, material uniform configuration, and deterministic bounded brightness samples.
5. Run the required format, check, clippy, focused and workspace tests, release build, and terrain asset check; inspect runtime shader loading and assess the production map output.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented seeded, smooth world-space brightness modulation on the blended ground material. Defaults are 1/6 cycle per tile and 0.06 strength; the material uses the stable per-level seed. Source textures, Tiled maps, collision data, and gameplay object rendering are unchanged.

Verification passed: cargo fmt --all; cargo check; strict workspace clippy; focused terrain blending tests (22/22); cargo test --workspace (182/182); locked release build; just terrain-tiles-check; just context; git diff --check. Naga 30 WGSL parsing and validation also passed. The temporary source-texture preview used the actual clover grass PNG and the matching world-space sampling/noise equations; mean RGB difference at a six-tile repeat offset increased from 0.000 to 1.320/255 while source detail remained recognizable. Preview: /private/tmp/terrain-ground-preview.png.

Limitations: the native app launch could not be visually captured because this host has no display (`screencapture`: `could not create image from display`), so native GPU rendering and performance were not verified. The assets check passed with the existing nonfatal Tiled exit warning: `TilesetManager: There are still 2 tilesets loaded at exit!`. An initial focused test command used `--lib` and returned `error: no library targets found in package `bevy-nix-template``; rerunning with `cargo test terrain_blending::tests` passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added configurable, deterministic brightness variation to the blended ground shader. The default field is stable in map space, varies at the six-tile repeat scale, and changes brightness by at most six percent. Source textures and gameplay rendering remain unchanged.

Formatting, check, strict clippy, 22 focused terrain tests, all 182 workspace tests, release build, terrain asset check, context refresh, diff check, and Naga shader validation passed. A CPU preview using the supplied grass texture showed non-identical repeated samples with recognizable source detail. Native GPU output and performance remain unverified because this host has no display.
<!-- SECTION:FINAL_SUMMARY:END -->
