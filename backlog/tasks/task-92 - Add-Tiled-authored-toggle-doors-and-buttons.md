---
id: TASK-92
title: Add Tiled-authored toggle doors and buttons
status: Done
assignee: []
created_date: '2026-12-13T12:06:26Z'
updated_date: '2026-12-13T12:47:20Z'
labels:
  - gameplay
  - tiled
  - core
dependencies: []
references:
  - requirements.md#L-11
modified_files:
  - README.md
  - justfile
  - requirements.md
  - src/abilities.rs
  - src/checkpoint.rs
  - src/debug.rs
  - src/doors.rs
  - src/main.rs
  - src/player/mod.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
  - assets/fixtures/doors.tmx
  - assets/tilesets/door-controls.tsx
  - assets/tilesets/doors/door-red-closed.png
  - assets/tilesets/doors/door-blue-closed.png
  - assets/tilesets/doors/button-unpressed.png
  - assets/tilesets/doors/button-pressed.png
  - assets/tilesets/source/door-controls-generated.png
priority: high
type: feature
ordinal: 95000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Puzzle levels currently have no reusable way to gate routes behind player interaction. Authors need to place colored doors and linked buttons in Tiled so a press opens or closes the door without per-level Rust edits.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Gameplay Door objects accept red or blue color and start closed; Gameplay Button objects name a Door in the same map by its stable Tiled object ID, and invalid or missing references fail validation with map and object context.
- [x] #2 Either player can press a linked button within the configured interaction range to toggle its door; simultaneous presses cannot cancel each other through a double toggle, and repeated separate presses toggle repeatedly.
- [x] #3 A closed door is visibly colored and blocks player movement; an open door and its collision are both removed from view and passage, and its linked buttons visibly switch pressed state with the door.
- [x] #4 Doors, buttons, and their relationships load from Tiled data without per-level Rust edits; multiple buttons may target one door and stay visually synchronized.
- [x] #5 Tests cover Tiled schema and reference validation, deterministic interaction and toggle behavior, collision changes, and button visual states; a disposable fixture demonstrates editing and play behavior without changing production maps.
- [x] #6 Tiled authoring documentation and a terminal preview command explain how to add the objects and manually verify both states.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add confirmed L-11 to requirements.md and extend the README Tiled contract.
2. Add Door and Button Tiled parsing, grid/bounds/reference validation, and closed-door collision geometry.
3. Route each Interact edge to its nearest available checkpoint or button; deduplicate same-door presses per update and synchronize linked button art.
4. Add four simple 32px state sprites and an image-collection TSX; spawn visible door/button sprites from validated map objects.
5. Add a disposable door fixture and just preview command; test schema, interactions, collision, visuals, then run the repository verification workflow.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented Tiled Door and Button objects with same-map stable-ID references, red/blue closed sprites, pressed/unpressed button sprites, open/closed runtime collision and visibility, nearest-range interaction, and per-update toggle deduplication. Added disposable assets/fixtures/doors.tmx and README plus just door-preview authoring instructions. Verification passed: cargo fmt --all; cargo check; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace (197 passed); cargo build --release --no-default-features --locked; just context; git diff --check. Automated runtime and schema tests cover fixture load and state changes; Tiled GUI and interactive gameplay preview were not manually launched.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented map-authored toggle doors and buttons, validated stable Tiled links, and added four clear 32px state sprites plus a disposable fixture and authoring/preview instructions. Verification passed: formatting, check, Clippy, 197 workspace tests, release build, context refresh, and diff check. Tiled GUI and interactive gameplay preview were not manually launched; use nix develop -c just door-preview to inspect them.
<!-- SECTION:FINAL_SUMMARY:END -->
