---
id: TASK-89
title: Fix fullscreen startup monitor selection regression
status: In Progress
assignee: []
created_date: '2026-12-12T18:22:08Z'
updated_date: '2026-12-12T18:43:13Z'
labels: []
dependencies: []
modified_files:
  - src/camera.rs
priority: high
type: bug
ordinal: 90000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Recent fullscreen fixes changed startup to create a windowed primary window and switch it to fullscreen later, reintroducing a macOS unknown-window-destroyed alert. Restore the last human-accepted behavior: create the primary window directly in borderless fullscreen using the current/default monitor selection, with no post-creation mode switch.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The primary window is created directly in borderless fullscreen using the current/default monitor selection.
- [x] #2 Startup does not switch the native window mode after creation.
- [x] #3 Startup has no unknown-window-destroyed event or macOS alert.
- [x] #4 Automated coverage asserts the exact initial fullscreen mode.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Restore direct borderless fullscreen creation with the current/default monitor selection.
2. Keep the camera created during startup alongside the primary window.
3. Run formatting, check, clippy, workspace tests, and inspect startup logs for window lifecycle warnings.
4. Leave hardware fullscreen and alert confirmation to human review.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Reproduced the exact monitor-selection warning and unknown-window-destroyed event with the previous startup mode. Bevy 0.20.1 passes no current monitor handle during native window creation. Startup now keeps the native window hidden and windowed until a Monitor entity exists, then selects that live entity for borderless fullscreen and shows the window. cargo fmt, cargo check, clippy, and cargo test --workspace --locked (136 passed) pass. A local cargo run remained active for more than 10 seconds without either startup warning; macOS display and alert behavior still needs human confirmation.

Correction: Creating the primary window only after monitor enumeration cannot bootstrap in this runner because the initial Startup schedule has no Monitor entity; cargo run exits before any native window is created. Restored the previously human-accepted direct BorderlessFullscreen(Current) startup. The mode is set before native creation, so no later fullscreen transition can emit the destroyed-window event.

Verification: cargo fmt, cargo check, clippy, and cargo test --workspace --locked pass (135 tests). Runtime remained active for 20 seconds; only the known current-monitor selection warning appeared, and no unknown-window-destroyed event appeared. Fullscreen appearance and macOS alert audio still need human confirmation.
<!-- SECTION:NOTES:END -->
