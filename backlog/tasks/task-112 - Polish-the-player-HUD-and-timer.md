---
id: TASK-112
title: Polish the player HUD and timer
status: Done
assignee:
  - '@codex'
created_date: '2026-12-20T09:58:45Z'
updated_date: '2026-12-20T10:26:28Z'
labels: []
dependencies:
  - TASK-44
modified_files:
  - README.md
  - src/ui.rs
  - src/ui/hud.rs
  - src/ui/widgets.rs
  - src/ui/start_menu.rs
  - src/world/lifecycle.rs
ordinal: 114000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Make bindings and mana easy to read during feature swaps and match the menus.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Both player panels show character sprites, player numbers, colored abilities, mana bars and mapped controls in a directional cross.
- [x] #2 Countdown and total use menu styling and preserve timing and visibility.
- [x] #3 Automated HUD checks pass and visual checks cover 16:9, 4:3 and ultrawide.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Reuse shared widgets, split HUD out of ui.rs, render live player data and the timer, update tests and inspect native gameplay.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Initial Clippy failure: error: very complex type used. Consider factoring parts into  definitions. Unified control text markers. First native screenshot showed the Witch hidden at spawn. Reduced the panels to 296x124 at 1280x720 and shifted obstructing panels clear of both bodies. Verified cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (239 passed), just context and cargo build. Native cargo run on a virtual display with software Vulkan and shared keyboard confirmed casting, mana regeneration, corner clearance, inversion, pause, resume and restart. Reviewed 1280x720, 1920x1080, 1024x768, 1920x810 and grayscale. Gamepad bindings, swaps and countdown warning tested in ECS. Physical gamepads unverified.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Replaced provisional text with compact menu-style HUD panels and a matching clock. Shared portrait rendering, panel styling, layout and labels with the menus. Verified all 239 tests and native keyboard gameplay across four resolutions. Hardware gamepad checks remain unverified.
<!-- SECTION:FINAL_SUMMARY:END -->
