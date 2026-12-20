---
id: TASK-109
title: Clarify sound effect playback and cleanup
status: Done
assignee:
  - '@codex'
created_date: '2026-12-19T23:12:45Z'
updated_date: '2026-12-20T06:35:57Z'
labels: []
dependencies:
  - TASK-107
  - TASK-108
modified_files:
  - src/abilities.rs
  - src/audio/effects.rs
  - src/ui/start_menu.rs
ordinal: 111000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Make the staged audio changes easier to review and protect the menu click from regressions.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Playback explicitly scopes ordinary sounds to play while preserving menu and goal cues.
- [x] #2 Barrier feedback remains deduplicated and the credits retain their content and layout.
- [x] #3 Focused tests cover all eight assets, routing and cleanup, and workspace checks pass.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Split playback by outcome, share one-shot construction, simplify barrier handling and credits, and verify with tests and a native smoke run.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Passed cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (240 passed), both Git diff whitespace checks, just context and cargo build. The initial menu test saw NoEntities until the test flushed deferred observer commands. Headless Sway and ALSA capture confirmed six menu clicks, all seven gameplay clips on a disposable fixture, and silence during pause followed by resumed playback in cargo run on Level 1. Inspected both credit columns at 1280x720. Physical controllers and subjective loudness were not tested.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Separated effect systems and made playback scope explicit. Reused barrier hit colors and extracted credits columns. Routing, deduplication and cleanup tests and native playback checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
