---
id: TASK-105
title: Give pause priority and simplify shared menu input
status: Done
assignee:
  - '@codex'
created_date: '2026-12-19T17:43:48Z'
updated_date: '2026-12-19T17:51:21Z'
labels: []
dependencies:
  - TASK-102
  - TASK-103
  - TASK-104
modified_files:
  - README.md
  - src/abilities.rs
  - src/debug.rs
  - src/input/lobby.rs
  - src/input/mapping.rs
  - src/input/menu.rs
  - src/input/pause.rs
  - src/state.rs
  - src/world/lifecycle.rs
ordinal: 107000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gameplay can overwrite a pause request before the state transition. Duplicated menu and device handling also make release rules harder to maintain.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Pause and device loss suppress gameplay, restart and debug reset on the request frame.
- [x] #2 Shared menu and input handling preserve assignments, release gates, restart and lobby behavior.
- [x] #3 Headless tests cover competing transitions and input recovery.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Gate the ordered gameplay sets and conflicting shortcuts. Share input clearing, join logic and menu command reading. Separate pause recovery from commands and verify with workspace and smoke tests.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace --quiet (232 passed), just context, both git diff whitespace checks and cargo build. Tests cover a pause at the goal and expiry with F6, device loss with R, every gameplay phase, held movement and rejoin. The CLI initially reported EROFS: read-only file system, mkdir '/home/user/git/feature-maze/.git/backlog.md/locks/create' and succeeded with access to the lock.

Ran just level 3 and cargo run in an isolated Sway display. Verified paused 2:28, restart at Level 1 with 1:00, resume, return by click, fresh start and exit. Panel stayed centered and timer stayed frozen through 1280x720, 1024x768, 1920x810 and 1920x1080. Gamepad events were simulated. Physical unplug and rejoin remain unverified.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Gated all gameplay phases and conflicting shortcuts on pending pause. Shared menu commands, device assignment, restart and input clearing preserve release and recovery behavior. Workspace checks and native keyboard and mouse runs passed.
<!-- SECTION:FINAL_SUMMARY:END -->
