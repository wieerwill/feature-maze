---
id: TASK-96
title: Replace raw gamepad/keyboard input with bevy_enhanced_input
status: In Progress
assignee: []
created_date: '2026-12-14T10:18:46Z'
updated_date: '2026-12-14T10:18:51Z'
labels:
  - input
dependencies: []
modified_files:
  - Cargo.toml
  - Cargo.lock
  - README.md
  - src/input/devices.rs
  - src/input/menu.rs
  - src/input/test_support.rs
  - src/input/actions.rs
  - src/input/movement.rs
  - src/input/mapping.rs
  - src/input/lobby.rs
  - src/input/pause.rs
  - src/input/mod.rs
  - src/world/lifecycle.rs
priority: high
type: enhancement
ordinal: 98000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gamepad support did not work in the hand-written input code, which polled Bevy ButtonInput and Gamepad directly in several places (movement, cast, release gate, lobby, pause). The code was replaced with bevy_enhanced_input 0.27.2 (the release for Bevy 0.20) so one library owns device reading, deadzones and press edges, and keyboard and controller share the same semantic pipeline. Controller identity must stay stable, and feature-driven remaps and release gating must behave the same on every device. Development hotkeys in src/debug.rs (F1-F5, R) are intentionally left on raw keyboard input.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Player movement and cast for WASD+F, arrows+K and gamepad (left stick, D-pad, South) are read through bevy_enhanced_input; no raw key or gamepad reads remain outside src/debug.rs
- [x] #2 Gamepad join in the lobby is traced to the exact gamepad via per-gamepad join contexts and a disconnect still pauses the game
- [x] #3 Lobby mode, start, resume, pause and quit work from keyboard and gamepad (1-3 or D-pad, Space or Start, Escape or Start, Escape or Select)
- [x] #4 Feature movement remaps and release gating apply identically to keyboard and gamepad players, including dropped stale cast edges
- [x] #5 cargo fmt, cargo check and cargo clippy -D warnings pass and cargo test --workspace shows no new failures versus the baseline
- [x] #6 README documents the bindings and bevy_enhanced_input usage and just context is refreshed
- [ ] #7 Verified on a physical Xbox controller and at least one other controller
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add bevy_enhanced_input 0.27.2 and disable mouse sources.
2. Replace device sampling with player contexts (MoveAxes, MoveDpad, CastButton) rebuilt on lobby binding changes.
3. Add per-gamepad join contexts for lobby join and pause rejoin.
4. Add a menu context for lobby mode, start/resume, pause and quit with keyboard and gamepad bindings.
5. Derive the release gate and neutral checks from action state.
6. Replace raw-input unit tests with simulated gamepad and keyboard tests; update README.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented in src/input/devices.rs, menu.rs and test_support.rs; actions.rs, movement.rs, mapping.rs, lobby.rs and pause.rs now read actions instead of devices. Stick magnitude above the deadzone is now rescaled by the library DeadZone modifier (half deflection gives about 0.375) instead of passed through. Re-selecting the active lobby mode is now a no-op so a D-pad press cannot un-join a gamepad. Disconnect detection still uses GamepadConnectionEvent because the library has no connection event. The 5 failing tests (level-001 map data: abilities, level, lifecycle) fail identically on the untouched tree and are unrelated. Known gap: no end-to-end test for disconnect then South rejoin through the join contexts (only LobbyAssignments rejoin is unit tested). Gamepad Start/Select names follow Bevy standard layout and are untested on hardware.
<!-- SECTION:NOTES:END -->
