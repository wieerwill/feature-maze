---
id: TASK-116
title: Consolidate menu modules
status: Done
assignee:
  - '@codex'
created_date: '2026-12-26T01:22:51Z'
updated_date: '2026-12-26T01:25:41Z'
labels: []
dependencies: []
modified_files:
  - src/input/menu.rs
  - src/input/mod.rs
  - src/input/run_menu.rs
  - src/input/pause.rs
  - src/input/victory.rs
  - src/ui.rs
  - src/ui/menu.rs
  - src/ui/run_menu.rs
  - src/ui/start_menu.rs
  - src/ui/pause_menu.rs
  - src/ui/victory.rs
ordinal: 118000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The lobby now shares menu helpers with pause and victory. One menu module per layer makes those helpers easier to find.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Input commands, run controls, navigation and tests live in src/input/menu.rs and register once.
- [x] #2 All UI menu consumers reference src/ui/menu.rs and menu behavior remains unchanged.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Merge the input plugin registrations and tests, rename the UI module and update imports, then run repository and native menu checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Passed cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (261 passed), cargo build, just context and git diff --check. Native smoke rerun passed after the first command exited 143. At 1280x720, blocked Start, Credits, joined lobby, pause, resume and returned lobby matched TASK-115 byte for byte. Restart differed only in the clock region. Repeat with nix develop -c cargo run and the README menu checks. Physical gamepads and browser runtime unverified.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged shared input, run navigation and tests under input/menu.rs with one plugin registration. Renamed shared UI helpers to ui/menu.rs and updated all callers. No run_menu references remain in src.
<!-- SECTION:FINAL_SUMMARY:END -->
