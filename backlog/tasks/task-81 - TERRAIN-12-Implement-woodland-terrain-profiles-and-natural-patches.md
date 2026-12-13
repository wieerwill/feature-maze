---
id: TASK-81
title: 'TERRAIN-12: Implement woodland terrain profiles and natural patches'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:33:20Z'
updated_date: '2026-12-13T10:08:17Z'
labels:
  - terrain
  - rendering
  - environment
  - decoration
dependencies: []
modified_files:
  - README.md
  - src/world/terrain_blending.rs
priority: medium
ordinal: 80000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Increase woodland immersion using coherent terrain profiles and deterministic secondary texture patches. Reuse the supplied grass, moss, leaf litter, dirt and lichen textures instead of generating new artwork.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Large forest regions contain coherent natural visual variation.
- [x] #2 Moss and leaf litter appear in irregular patches.
- [x] #3 Decorative patches do not resemble random checkerboard patterns.
- [x] #4 Designer-authored terrain placement remains authoritative.
- [x] #5 Automatic variations can be disabled.
- [x] #6 Not every available texture is forced into every level.
- [x] #7 Decorative variation does not change gameplay behavior.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Define six central woodland profile mappings from authored primary terrain IDs to compatible secondary textures, preserving Tiled terrain cells as the source of primary placement.
2. Extend the terrain noise resource with an automatic-variation switch, patch size, and coverage; use deterministic world-space value noise and the stable level seed.
3. Blend profile secondary textures into rendered weights as coherent patches without changing LevelDefinition, collision, traversal, or assets.
4. Add tests for meadow/forest variation, moss and leaf-litter patches, spatial coherence, profile sparsity, unchanged authored placement, and disabled variation.
5. Document profile mapping and tuning; run formatting, check, strict clippy, focused/workspace tests, release build, terrain check, and refresh context.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added six central profiles selected by authored primary terrain: meadow Grass/Mossy Grass, forest_edge Mossy Grass/Lichen, forest Dark Grass/Leaf Litter, dense_forest Leaf Litter/Dark Grass, forest_path Dirt/Leaf Litter, and wetland Bog/Lichen. Each secondary is checked against the primary terrain registry compatibility list. Secondary patches use deterministic world-space value noise with the stable level seed; patch size, coverage, and an enable switch are on TerrainBlendNoiseConfig. Tiled primary cells and gameplay data are untouched.

Acceptance evidence: (1) default settings produce coherent moss and leaf-litter variation over a 24x24 tile field; (2) both secondary terrains appear as irregular patches; (3) the patch mask has fewer than half the neighboring changes of a checkerboard; (4) production level terrain IDs remain identical after weight generation; (5) disabling variation produces the same field as zero coverage; (6) a grass-only field uses only Grass and its Mossy Grass secondary; (7) production collision geometry is identical before and after variation generation. Tests also verify profile pairs are registered as compatible and patch size changes output.

Verification: cargo fmt --all, cargo check, strict clippy, focused terrain tests 20/20, locked release build, assets-shell terrain check, just context, and git diff --check passed. cargo test --workspace: 178 passed, with one pre-existing unrelated failure in world::lifecycle::tests::entering_complete_resets_the_lifecycle_to_the_first_level (assets/levels/level-004.tmx vs level-004.tmx).,
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added six deterministic woodland profiles selected by authored terrain IDs, using compatible supplied textures for coherent secondary patches. Patch size, coverage, seed, and an enable switch are configurable; visual variation leaves authored terrain and gameplay geometry unchanged. Focused tests (20/20), check, strict clippy, release build, Tiled terrain check, and context refresh passed. Workspace tests had 178 passes and one pre-existing unrelated level-path assertion failure.
<!-- SECTION:FINAL_SUMMARY:END -->
