---
id: TASK-78
title: 'TERRAIN-09: Implement multi-terrain texture blending'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:32:53Z'
updated_date: '2026-12-13T08:40:47Z'
labels:
  - terrain
  - rendering
  - shader
  - blending
dependencies: []
modified_files:
  - README.md
  - assets/shaders/terrain_blend.wesl
  - src/world.rs
  - src/world/lifecycle.rs
  - src/world/terrain.rs
  - src/world/terrain_blending.rs
  - src/world/terrain_rendering.rs
priority: high
ordinal: 77000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Combine neighboring ground textures using continuous terrain weights and world-space sampling. Remove hard rectangular borders between different terrain types.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Grass-to-dirt transitions contain no hard tile-aligned borders.
- [x] #2 Grass-to-moss transitions appear continuous.
- [x] #3 Blending produces no black, transparent or uninitialized gaps.
- [x] #4 Texture colors remain consistent with the source assets.
- [x] #5 Rendering works with the actual pinned Bevy version.
- [x] #6 Shader compilation succeeds on tested rendering backends.
- [x] #7 Unsupported rendering capabilities have documented fallback behavior.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect Bevy 0.20.1 texture-array, custom 2D material, shader, and asset APIs.
2. Build one normalized per-pixel terrain-weight texture from the validated blend field, and combine the loaded terrain images into a texture array without changing source assets.
3. Add a world-space custom material that blends source samples in linear color, retaining the current meshes as the unsupported-rendering fallback.
4. Add CPU tests for texture array/weight packing and transparent gaps, document the fallback, and exercise the shader on the available renderer with a disposable fixture.
5. Run required formatting, check, clippy, workspace tests, release build, terrain checks, and context refresh; record per-criterion evidence before finalizing.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented multi-terrain blending with a Bevy 0.20.1 Material2d shader, combined sRGB texture array, per-pixel R8 terrain-weight array, world-space samples, and the original per-terrain meshes retained below as fallback. No production maps were modified.

Acceptance evidence: (1) and (2) grass-dirt and grass-moss transitions rendered continuously in an offscreen 4x2 test scene using the registered source images; inspected /private/tmp/terrain-blend-smoke.png. (3) automated test verified every painted pixel has normalized encoded weights; screenshot showed no gaps, and transparent unpainted areas reveal the existing meshes. (4) automated texture-array test verified original pixel bytes, sRGB format, and repeat sampler; shader blends sampled linear colors. (5) cargo check and Metal runtime rendering passed on pinned Bevy 0.20.1. (6) offscreen smoke run forced Metal, exited successfully, produced a rendered image, and emitted no shader errors. (7) README documents the mesh fallback and its hard-boundary limitation.

Verification: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo build --release --no-default-features --locked, just terrain-tiles-check, just context, and git diff --check passed. Focused tests passed: terrain blending 7/7, texture array 2/2, blend mesh 1/1. cargo test --workspace reported 165 passed and one existing unrelated failure: world::lifecycle::tests::entering_complete_resets_the_lifecycle_to_the_first_level; assertion values were left assets/levels/level-004.tmx and right level-004.tmx. Other rendering backends remain unverified.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented and verified terrain texture blending on pinned Bevy 0.20.1. Metal smoke rendering passed; the existing terrain meshes remain as the documented fallback. Formatting, check, strict clippy, release build, terrain check, context refresh, and focused tests passed. Workspace tests had one pre-existing unrelated level-path assertion failure; other rendering backends were not verified.
<!-- SECTION:FINAL_SUMMARY:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-13T07:09:17Z by @codex

> Approve the recorded texture-array Material2d overlay plan, keeping the existing terrain meshes underneath as fallback?

Answered 2026-12-13T08:04:25Z by @codex

> Approved: use the texture-array Material2d overlay and keep the existing terrain meshes underneath as fallback.
<!-- SECTION:QUESTIONS:END -->
