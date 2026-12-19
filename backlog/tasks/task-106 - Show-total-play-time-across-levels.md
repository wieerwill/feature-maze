---
id: TASK-106
title: Show total play time across levels
status: Done
assignee:
  - '@codex'
created_date: '2026-12-19T18:30:41Z'
updated_date: '2026-12-19T18:35:34Z'
labels: []
dependencies: []
modified_files:
  - src/level_timer.rs
  - src/goal.rs
  - src/ui.rs
  - src/input/menu.rs
  - src/input/pause.rs
  - src/input/test_support.rs
  - README.md
type: feature
ordinal: 108000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Players want to compare whole-game completion times manually. The level countdown loses elapsed time on every reload.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Total real play time includes retries and all levels, excluding pauses, loading and menus.
- [x] #2 The HUD displays TOTAL alongside TIME where applicable and the final screen shows the frozen total.
- [x] #3 Full restart and return to lobby clear the total. Tests and README cover the behavior.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Accumulate real gameplay duration alongside the level countdown. Reset only for new runs. Display TOTAL on the HUD and completion screen. Cover timing and restarts with headless tests, document controls, run native checks and inspect the game.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (233 passed), just context and cargo build passed in Nix. Headless tests cover lobby reset, pause, retries, level changes, restart, formatting and completion. In a virtual display, Level 1 held TIME 0:57 and TOTAL 0:03 during pause, then resumed. The initial display process exited 143 before expiry. A disposable two-level fixture confirmed TOTAL 0:06 after a five-second timeout, TOTAL 0:08 on the untimed level and completion screen, and TOTAL 0:00 after R. No production maps changed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Players can compare final run times on the completion screen. TOTAL counts active real time across levels and retries. Native checks and virtual keyboard play tests passed.
<!-- SECTION:FINAL_SUMMARY:END -->
