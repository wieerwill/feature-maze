---
id: TASK-104
title: Use R for game restart and return to the lobby from pause
status: Done
assignee:
  - '@codex'
created_date: '2026-12-19T16:55:11Z'
updated_date: '2026-12-19T17:14:13Z'
labels: []
dependencies:
  - TASK-103
modified_files:
  - README.md
  - src/abilities.rs
  - src/camera.rs
  - src/debug.rs
  - src/feature_feedback.rs
  - src/input/menu.rs
  - src/input/pause.rs
  - src/state.rs
  - src/ui/pause_menu.rs
  - src/ui/widgets.rs
  - src/world/lifecycle.rs
ordinal: 106000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Players want a consistent restart shortcut and a way to change the setup without quitting.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 R restarts at Level 1 with a fresh timer without conflicting with the debug level reset.
- [x] #2 Return to Lobby is available from pause by mouse, keyboard or gamepad even after a disconnect.
- [x] #3 The lobby shows a clean Level 1 preview and can start a fresh run with the selected controls.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Update menu bindings and move the debug shortcut. Add a paused-to-lobby transition with level cleanup and camera reset. Test shortcuts and the rendered round trip.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Passed cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (229 passed), just context, cargo build and git diff --check. Rendered headless desktop run with Level 3 override and two keyboards. F6 kept Level 3, R from pause loaded Level 1 at 1:00. Click and L both returned to a clean lobby with both slots ready. Space started a fresh Level 1 and R during play reset the clock. Tests cover R after completion, a missing gamepad and simulated East and West. Physical gamepads untested. No blockers.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
R now starts a new run at Level 1. F6 preserves the development level reload. The pause menu can end a run and return to setup with connected players, even if a slot is vacant. Verified by workspace tests and rendered keyboard and pointer checks.
<!-- SECTION:FINAL_SUMMARY:END -->
