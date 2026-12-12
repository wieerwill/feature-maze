---
id: TASK-48.2
title: Preserve fullscreen startup while removing Tiled property warnings
status: Done
assignee: []
created_date: '2026-12-12T17:00:47Z'
updated_date: '2026-12-12T17:48:11Z'
labels: []
dependencies: []
modified_files:
  - Cargo.toml
  - Cargo.lock
  - README.md
  - src/camera.rs
  - src/main.rs
parent_task_id: TASK-48
priority: medium
type: bug
ordinal: 89000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The current-monitor startup path is the known-good fullscreen behavior on macOS, although Bevy logs a monitor-selection warning during window creation. Attempts to remove that warning caused windowed startup or macOS alert sounds. Keep the working launch behavior and remove only the redundant reflected parser that warns on primitive Tiled properties; gameplay parsing remains authoritative.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Game starts in borderless fullscreen using the user-confirmed Current-monitor path; the existing Bevy monitor warning is accepted for now
- [x] #2 Tiled preview loads the default map without primitive user-property deserialization warnings
- [x] #3 All existing Tiled map and object metadata remains parsed by gameplay code
- [x] #4 The default level remains a 16:9 fullscreen game view
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Keep borderless fullscreen with MonitorSelection::Current at initial window creation, preserving the user-confirmed macOS behavior and accepting its current warning.
2. Disable bevy_ecs_tiled reflected user_properties parsing; retain all primitive metadata in the game-owned level loader.
3. Run formatting, check, clippy, workspace tests, and diff checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Removed the optional bevy_ecs_tiled user_properties feature; primitive map and object metadata remains parsed by the game-owned LevelDefinition loader. Changed startup borderless fullscreen from MonitorSelection::Current to Primary and added a unit test. Updated dependency documentation.

Verification passed in nix develop: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (134 passed), cargo tree -e features -i bevy_ecs_tiled (only png and render enabled), just context, and git diff --check. Runtime cargo run stayed active without the reported startup warnings; Ctrl-C used to stop the manual run emitted a bevy_winit Destroyed-event warning during shutdown.

The repository has pre-existing staged M1/M2 changes, so no task-specific commit was made to avoid including unrelated work.

The user reported that the Primary selection at native window creation starts windowed on macOS and coincides with a macOS alert/bevy_winit Destroyed warning. The current window-mode unit test only checked the requested config, so defer applying fullscreen until after window creation and verify that transition.

Follow-up regression fix: create the native window with its default windowed mode, then request BorderlessFullscreen(Primary) in Startup after the primary window entity exists. This lets Winit apply fullscreen after native monitor/window context is available. cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, and cargo test --workspace (134 passed) passed. A cargo run session remains open for manual fullscreen/alert verification; do not close this task until the user confirms the real macOS behavior.

The user verified that the deferred Startup transition stayed windowed and requested fullscreen from launch. Reverted to initial fullscreen configuration and changed monitor selection to Index(0), which avoids the Current-only creation warning and permits Winit’s current-display fallback while the monitor list is not yet populated. The direct-fullscreen build is running now for human verification. cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (134 passed), and just context passed.

User explicitly requested restoring the pre-camera-change startup path after testing the alternatives: MonitorSelection::Primary, monitor index 0, WindowCreated, and initial focus all stayed windowed on macOS. The original Current mode restores fullscreen and produces no alert sound; its monitor-selection warning is accepted. Final verification after restoration passed: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (133 passed), just context, and git diff --check. Task remains In Progress because the existing index contains unrelated staged M1/M2 changes, so no unrelated commit was created.

Human review: the user explicitly accepted this subtask as done and reviewed, including the known Current-monitor warning tradeoff to preserve fullscreen startup.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Removed bevy_ecs_tiled reflected user_properties parsing so primitive Tiled metadata no longer generates deserialization warnings; the game-owned level parser retains all map behavior. Restored MonitorSelection::Current after the user tested and rejected alternative fullscreen modes; its monitor warning is accepted to preserve working fullscreen without macOS alert sounds. Formatting, check, clippy, workspace tests (133 passed), just context, and diff checks passed. User reviewed and accepted.
<!-- SECTION:FINAL_SUMMARY:END -->
