---
id: TASK-97
title: Replace provisional lobby with Feature Maze start menu
status: Done
assignee:
  - '@codex'
created_date: '2026-12-16T20:52:31Z'
updated_date: '2026-12-16T21:07:42Z'
labels: []
dependencies: []
ordinal: 99000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User-approved title and setup portion of TASK-60 (U-05). Game over remains separate.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Single-screen map-backed setup shows both players and all modes
- [x] #2 Enhanced input and mouse support start, credits and desktop quit
- [x] #3 Verify lifecycle, readiness and disconnection behavior
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Replace lobby text with state-scoped Bevy UI, combine semantic actions, test and document.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
cargo fmt --all, cargo check, strict Clippy and just context passed. cargo test --workspace with local unoptimized dependency builds passed 211 tests including all seven menu tests. Five level-001 assertions also failed on unmodified HEAD (208 passed, 5 failed). Virtual X display verified Credits click, Escape, shared keyboard selection, Start, gameplay cleanup at 720p and layout at 1080p, 1024x768 and 1920x810. Gamepad input and disconnect tested with simulations only. Browser build unverified.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Replaced the lobby text with the Feature Maze start menu, shared semantic commands and credits. Preserved player binding rules. TASK-60 retains game-over scope.
<!-- SECTION:FINAL_SUMMARY:END -->
