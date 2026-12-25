---
id: TASK-103
title: Restart the game from the pause menu
status: Done
assignee:
  - '@codex'
created_date: '2026-12-19T16:38:21Z'
updated_date: '2026-12-19T16:50:46Z'
labels: []
dependencies: []
modified_files:
  - README.md
  - src/input/menu.rs
  - src/input/pause.rs
  - src/input/test_support.rs
  - src/ui/pause_menu.rs
  - src/ui/widgets.rs
ordinal: 105000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Players need to start a fresh run without quitting or rejoining after reaching a later level.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Restart Game works by click, keyboard and gamepad from pause after players are ready.
- [x] #2 Restart loads Level 1 with its full countdown and keeps player assignments, including after a direct start on another level.
- [x] #3 Existing Resume and development level reset behavior stay intact.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Add a pause command and matching button. Use the existing first-level selection and loading transition to refresh the timer. Cover input and verify a Level 3 to Level 1 restart.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Passed cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (226 passed), just context and cargo build. Rendered headless desktop check at 1280x720 with shared keyboard and Level 3 override. R kept Level 3. Clicking Restart Game at 2:28 loaded Level 1 at 1:00 with both players. Space resumed the countdown and N restarted it at 1:00 again. Early virtual input attempts failed with X Error of failed request:  BadWindow (invalid Window parameter). Retried successfully with a virtual keyboard and pointer on an isolated display. Gamepad West covered by simulated input only. No outstanding blockers.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added Restart Game to pause so the same players can start over at Level 1 with a fresh countdown. Reused the normal loading path, documented the shortcuts, and verified the desktop flow and input tests.
<!-- SECTION:FINAL_SUMMARY:END -->
