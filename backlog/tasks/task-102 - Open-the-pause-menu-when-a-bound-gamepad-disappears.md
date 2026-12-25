---
id: TASK-102
title: Open the pause menu when a bound gamepad disappears
status: Done
assignee:
  - '@codex'
created_date: '2026-12-18T23:16:13Z'
updated_date: '2026-12-18T23:47:16Z'
labels:
  - input
dependencies: []
modified_files:
  - README.md
  - flake.nix
  - src/input/devices.rs
  - src/input/lobby.rs
  - src/input/mod.rs
  - src/input/pause.rs
  - src/input/test_support.rs
  - src/ui/pause_menu.rs
  - src/world/lifecycle.rs
type: bug
ordinal: 104000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A disconnected controller can leave play running without the rejoin menu. State-specific readers can miss device loss across loading.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Loss of a joined pad opens the pause menu with the rejoin hint during play or when play starts after a disconnect during loading
- [x] #2 An unassigned pad cannot interrupt play and the other player keeps their binding
- [x] #3 Resume requires rejoining, releasing controls and confirming again
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Exercise device removal and delayed state transitions in the Bevy app, handle loss in the existing gamepad lifecycle, verify the menu and run the project checks.

Verify the Linux native backend and use the pinned nixpkgs libudev implementation that receives standard udev hotplug notifications.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The rendered smoke test passed using simulated Bevy messages. The original Linux shell uses libudev-zero 1.0.5, which requires a separate rebroadcast helper on netlink group 4. gilrs-core 0.6.7 requests the udev monitor.

Regression test before the fix expected Paused and got Playing after a disconnect during loading. In the revised Nix shell cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (225 passed), just context and cargo build passed. Tests cover a spare pad, partner identity, input clearing, frozen virtual time, the rejoin hint, neutral controls and fresh confirmation. A temporary rendered 1280x720 smoke run used simulated Bevy input to join, disconnect, rejoin on the same entity and resume. Verified the game loaded native libudev, monitored netlink group 2 and detected a connected PS3 controller. Physical unplug and reconnect remain unverified.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Linux Nix shell now uses native udev for gamepad notifications. Gamepad removal clears the bound slot in every state, and play pauses while a slot is empty. Regression tests and a rendered simulation passed. Re-enter the Nix shell before hardware testing.
<!-- SECTION:FINAL_SUMMARY:END -->
