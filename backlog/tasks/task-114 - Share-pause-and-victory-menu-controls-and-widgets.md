---
id: TASK-114
title: Share pause and victory menu controls and widgets
status: Done
assignee:
  - '@codex'
created_date: '2026-12-26T00:43:20Z'
updated_date: '2026-12-26T00:54:21Z'
labels: []
dependencies: []
modified_files:
  - src/input/mod.rs
  - src/input/pause.rs
  - src/input/run_menu.rs
  - src/input/victory.rs
  - src/ui.rs
  - src/ui/pause_menu.rs
  - src/ui/run_menu.rs
  - src/ui/start_menu.rs
  - src/ui/victory.rs
  - src/ui/widgets.rs
ordinal: 116000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Victory currently imports pause-specific controls and duplicates its navigation and button definitions. Both screens need to remain independently maintainable.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Shared run controls and navigation are independent of pause and victory internals.
- [x] #2 Both menus reuse common actions and readiness feedback while retaining their layouts and specific inputs.
- [x] #3 Regression checks cover readiness, navigation and focused name entry.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Extract shared controller readiness and run navigation from pause. Preserve priority and editor focus.
2. Share overlay, navigation buttons and readiness copy while preserving menu layout and scaling.
3. Test both menus, run the repository checks, smoke test locally and refresh context.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Passed cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (259 passed), cargo build, git diff --check HEAD and just context. Regression tests cover simultaneous lobby/restart, readiness hints, focused text and pointer styles. Native 1280x720 headless keyboard checks on disposable copies verified pause, resume, restart, return, typing rl, one fourth-place save, fresh fifth-place replay and return from victory. To repeat interactively run nix develop -c cargo run and follow the pause and victory checks in README.md. Physical gamepads and browser runtime unverified.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Extracted shared run navigation and control readiness, overlay, actions and hints. Each menu now selects its own button styles while common widgets handle rendering. Native tests and smoke checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
