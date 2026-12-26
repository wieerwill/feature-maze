---
id: TASK-115
title: Reuse shared menu behavior in the start menu
status: Done
assignee:
  - '@codex'
created_date: '2026-12-26T01:12:17Z'
updated_date: '2026-12-26T01:15:19Z'
labels: []
dependencies: []
modified_files:
  - src/input/devices.rs
  - src/input/lobby.rs
  - src/input/menu.rs
  - src/input/run_menu.rs
  - src/ui/pause_menu.rs
  - src/ui/run_menu.rs
  - src/ui/start_menu.rs
  - src/ui/victory.rs
ordinal: 117000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The lobby duplicates parts of the pause and victory menu UI and gamepad join processing. Starting a run has different readiness rules from resuming one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Lobby shares the overlay and confirmation presentation while preserving mode selection and credits.
- [x] #2 Gamepad joins follow one deterministic path and retain distinct lobby and run readiness rules.
- [x] #3 Menu regression tests and workspace checks pass.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Reuse the run menu overlay and confirmation UI. Share fresh join processing and test simultaneous joins and immediate Start. Run repository checks, smoke test the lobby and refresh context.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Passed cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (261 passed), cargo build, just context and git diff --check. Simulated simultaneous South presses plus Start verified both assignments and immediate loading. Native headless keyboard smoke at 1280x720 verified blocked Start, Credits and Back, shared keyboard, Start, pause, resume, restart and return. Ready lobby, pause and returned lobby captures matched TASK-114 byte for byte. Repeat with nix develop -c cargo run and the README menu checks. Physical gamepads and browser runtime unverified.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The lobby now reuses the run menu overlay, confirmation and desktop Quit controls and action styles. All menus share deterministic gamepad joins. Lobby readiness still depends only on assignments, while resume and replay require neutral controls.
<!-- SECTION:FINAL_SUMMARY:END -->
