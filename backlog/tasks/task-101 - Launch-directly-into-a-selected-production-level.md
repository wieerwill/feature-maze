---
id: TASK-101
title: Launch directly into a selected production level
status: Done
assignee:
  - '@codex'
created_date: '2026-12-17T22:18:45Z'
updated_date: '2026-12-18T08:44:22Z'
labels: []
dependencies:
  - TASK-50
modified_files:
  - justfile
  - README.md
  - src/world.rs
  - src/debug.rs
type: feature
ordinal: 103000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Players and map authors need to start a later co-op level without replaying the levels that precede it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An existing production level selected at desktop launch is previewed in the lobby and played after both players are ready.
- [x] #2 An unset or invalid launch path leaves Level 1 selected, and debug fixture recipes still select their fixture.
- [x] #3 The README gives the launch command and a manual check for the selected level.
- [x] #4 A Just command launches a numbered production map without changing the default run or context generation.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Extend the existing launch override to production maps, use the configured path for the lobby preview, and verify default, selected, and invalid paths.

Expose the existing level override through Just by level number, preserve context generation, and check the recipe with valid and unavailable maps.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Use just level NUMBER for the requested shortcut. Translate the number to the existing levels/level-XXX.tmx path and report unavailable levels before invoking Cargo.

Verified just level 3 on a private headless display with simulated shared-keyboard input. The lobby preview loaded level-003.tmx, then both characters spawned at the south entrance with the 150-second countdown running. A Cargo stub verified 1–4 and 003, invalid and missing selections, ordinary run, and both fixture recipes. cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace world::tests (7 passed), and just context passed. cargo test --workspace returned 217 passed and 5 failed (also reproduced with the prior binary). Level 1 contains four traps and four destructible stones. The failing tests assume a single trap or stone, or a different decoration footprint. No production maps or tests were changed for this recipe.

Rechecked on 0cd93c9 after integrating the Level 1 test fixes and per-level music. Formatting, cargo check, strict Clippy, all 224 workspace tests, just context and cargo build passed. Verified the numbered recipe for levels 1–4 and 003, invalid input, default startup and debug fixtures with a Cargo stub. Confirmed just level 3 previews the map and spawns both characters with the timer running on a private display using simulated keyboard input.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Use just level NUMBER to preview and play a production map without completing earlier levels. Default startup and debug fixture recipes are preserved. Verified Level 3 from lobby to play with simulated keyboard input. All 224 workspace tests passed after integration.
<!-- SECTION:FINAL_SUMMARY:END -->
