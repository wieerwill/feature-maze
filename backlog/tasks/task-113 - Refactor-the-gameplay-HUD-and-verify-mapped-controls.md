---
id: TASK-113
title: Refactor the gameplay HUD and verify mapped controls
status: Done
assignee:
  - '@codex'
created_date: '2026-12-20T15:43:32Z'
updated_date: '2026-12-20T16:04:45Z'
labels: []
dependencies:
  - TASK-112
modified_files:
  - src/ui.rs
  - src/ui/hud.rs
  - src/ui/hud/controls.rs
  - src/world/lifecycle.rs
ordinal: 115000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review the staged HUD polish. Numeric direction indices and nested layout make the control display hard to follow, and the fixture cannot detect stale key positions.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 HUD layout and control updates are easier to follow and retain the current presentation.
- [x] #2 Tests verify key positions after a feature and the displayed controls across devices.
- [x] #3 Run native checks and inspect the HUD in play.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Review staged changes, simplify panel composition and direction mapping, strengthen fixture assertions, then run project checks and a native gameplay smoke test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The isolated fixture first reported “The IoTaskPool has not been initialized yet. Please call IoTaskPool::get_or_init beforehand.” Added TaskPoolPlugin for test isolation. Reproduced “missing HUD text 1:13” before fixing the pause frame. Resolved “error: type `ControlLabel` is private” by registering the controls system in its own module. Verified cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace --quiet (240 passed), the isolated regression, just context and cargo build. Ran cargo run with software Vulkan and a virtual keyboard. Inspected play, casting, mana regeneration, corner clearance, inversion, pause, resume and restart at 1280x720, with resize checks at 1024x768, 1920x810 and 1920x1080. Gamepad bindings and rejoin were simulated. Physical gamepads were unavailable.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Separated control rendering from player status and replaced numeric key positions with cardinal directions. The HUD now reflects the loaded level on an immediate pause and updates bindings during rejoin. Tests check all four positions after reversal and reset.
<!-- SECTION:FINAL_SUMMARY:END -->
