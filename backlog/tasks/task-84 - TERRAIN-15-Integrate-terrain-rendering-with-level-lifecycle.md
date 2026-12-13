---
id: TASK-84
title: 'TERRAIN-15: Integrate terrain rendering with level lifecycle'
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T14:33:45Z'
updated_date: '2026-12-13T11:25:02Z'
labels:
  - terrain
  - rendering
  - architecture
  - level-loading
dependencies: []
modified_files:
  - src/world/lifecycle.rs
priority: high
ordinal: 83000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Integrate the textured terrain renderer safely with existing level loading, unloading, restarting and checkpoint restoration systems. Preserve correct rendering order and prevent duplicated terrain entities.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Terrain loads correctly with the active level.
- [x] #2 Players, projectiles, traps, checkpoints and goals remain visible.
- [x] #3 Unloading a level removes its terrain rendering entities.
- [x] #4 Repeated level reloads do not duplicate terrain meshes.
- [ ] #5 Checkpoint restoration does not change static terrain appearance.
- [x] #6 Existing gameplay systems and tests remain functional.
- [x] #7 Terrain generation is not unnecessarily repeated during normal gameplay.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Verify terrain entities are spawned only after level assets and terrain texture resources are ready.
2. Add lifecycle regression tests for level-owned terrain cleanup on unload and one-shot generation after readiness.
3. Assert render Z-order keeps terrain below Decoration and gameplay; confirm checkpoint activation leaves the static blend field unchanged.
4. Run formatting, checks, clippy, focused and workspace tests, build, and the Tiled terrain asset check; record unsupported restore behavior as a limitation because snapshot restoration is not implemented.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Existing finish_level_load waits for recursive Tiled dependencies and terrain texture-array resolution before building and spawning the field, per-terrain meshes, and blend overlay. It tags generated entities LevelOwned and sets Ready before transitioning to Playing. Existing Z ordering puts terrain at -399, blend overlay at -398, Decoration below gameplay at -300, and gameplay entities above those layers.

Added lifecycle tests for terrain-mesh removal and blend-field clearing on unload, repeated reset counts without duplicate Mesh2d entities, and byte-identical blend output across checkpoint feature activation. The latter verifies the available activation path only; checkpoint snapshot restoration is explicitly post-MVP in requirements.md and has no implementation to exercise. AC 5 remains open until its scope is resolved.

Verification passed: cargo fmt --all; cargo check; cargo clippy --workspace --all-targets --all-features -- -D warnings; focused lifecycle tests (12/12); cargo test --workspace (187/187); cargo build --release --no-default-features --locked; nix develop .#assets -c just terrain-tiles-check; just context; git diff --check. The Tiled asset check emitted the known nonfatal shutdown notice that two tilesets remained loaded. No native GPU frame capture was available, so visual acceptance was verified from render components, Z order, and existing tests rather than a captured game frame.

An initial cargo test --lib invocation failed with exact error: error: no library targets found in package `bevy-nix-template`; rerunning without --lib passed. A first compile also required importing RunSystemOnce; the import was added and the focused suite then passed.

Human decision: defer acceptance criterion 5 to the later checkpoint-restoration scope; checkpoint snapshot restoration is post-MVP. Criterion 5 remains unchecked and must be revisited when that system is implemented.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Integrated terrain rendering verification with the current level lifecycle. Automated coverage confirms LevelOwned terrain mesh and overlay cleanup on unload, no duplicate terrain render entities across repeated resets, and an unchanged terrain blend field during checkpoint feature activation. All required checks passed. AC 5 is explicitly deferred by human decision because checkpoint snapshot restoration is post-MVP and absent.
<!-- SECTION:FINAL_SUMMARY:END -->
