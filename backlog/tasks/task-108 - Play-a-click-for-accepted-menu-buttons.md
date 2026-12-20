---
id: TASK-108
title: Play a click for accepted menu buttons
status: Done
assignee:
  - '@codex'
created_date: '2026-12-19T22:48:32Z'
updated_date: '2026-12-19T22:52:42Z'
labels: []
dependencies: []
modified_files:
  - src/input/menu.rs
  - src/input/lobby.rs
  - src/input/mod.rs
  - src/input/pause.rs
  - src/audio/effects.rs
  - src/ui/start_menu.rs
  - assets/audio/sfx/menu_click.ogg
  - assets/audio/sfx/CREDITS.md
  - README.md
type: feature
ordinal: 110000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Give players audible confirmation on the start, credits and pause menus.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Accepted menu buttons and their shortcuts produce a single click while disabled actions stay silent.
- [x] #2 The local sound has source credits, tests and a manual check.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Signal accepted menu actions to the audio plugin, preload a short CC0 click, verify dispatch and native playback.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified Freesound 677861 CC0. Passed cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (236 passed), cargo build, just context and git diff --check. Native virtual audio capture on a music-free Level 1 copy recorded six distinct clicks for Credits by mouse, Back, mode, Start, Resume and Return to Lobby. Disabled start and blocked or held keys did not add clicks. Verified credits at 720p. Physical gamepad and subjective loudness untested. Immediate application exit can cut off Quit feedback.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Play a short local click for accepted lobby, credits and pause actions through the audio plugin. Added CC0 credits, regression coverage and README checks.
<!-- SECTION:FINAL_SUMMARY:END -->
